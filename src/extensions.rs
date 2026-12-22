//! Phase 6a extensions: booking, subscriptions, gift cards.
//!
//! Package decisions (checked 2026-12-21):
//! - Facade `cashier` subscriptions need a pre-created provider price id
//!   plus a saved payment method / provider customer; this store's
//!   checkout is a hosted payment session with no saved payment method,
//!   and offline methods (bank/COD) must keep working. Subscriptions
//!   are therefore store-managed recurring orders driven by the
//!   framework scheduler, with the payment-method code stored as the
//!   payment-on-file abstraction. Card renewals cannot be charged
//!   off-session yet, so they go past-due with dunning email instead of
//!   silently succeeding — the cashier gap to close is ad-hoc recurring
//!   prices / saved payment methods at checkout.
//! - Facade `codes` is QR codes and 1D barcodes, not redeemable-code
//!   generation, so gift-card codes use framework `str::random`.
//! - Framework built-ins carry the rest: scheduler (reminders,
//!   renewals, scheduled gift delivery), mail, validation.

use laravel::model::{create, update};
use laravel::time::{Dates, Timestamp, ToSpan, civil};

use crate::models::{
    Booking, BookingBlackout, BookingSchedule, CartItem, GiftCard, GiftCardTransaction, Order, OrderItem, Product,
    Subscription, SubscriptionPlan,
};

// ------------------------------------------------------------------ time

pub fn today() -> civil::Date {
    laravel::time::today()
}

pub fn parse_date(value: &str) -> Option<civil::Date> {
    value.trim().parse::<civil::Date>().ok()
}

pub fn date_string(date: civil::Date) -> String {
    date.format("%Y-%m-%d")
}

/// Monday=1 .. Sunday=7, matching booking_schedules.weekday.
pub fn weekday_of(date: civil::Date) -> i64 {
    date.format("%u").parse().unwrap_or(1)
}

fn parse_time(value: &str) -> Option<i64> {
    let (hour, minute) = value.trim().split_once(':')?;
    let hour: i64 = hour.parse().ok()?;
    let minute: i64 = minute.parse().ok()?;
    if (0..24).contains(&hour) && (0..60).contains(&minute) {
        Some(hour * 60 + minute)
    } else {
        None
    }
}

fn format_time(minutes: i64) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

pub fn add_interval(from: Timestamp, unit: &str, count: i64) -> Timestamp {
    let count = count.max(1);
    let zoned = from.in_tz("UTC").unwrap_or_else(|_| laravel::now());
    let next = match unit {
        "day" => zoned.plus(count.days()),
        "week" => zoned.plus(count.weeks()),
        "year" => zoned.plus(count.years()),
        _ => zoned.plus(count.months()),
    };
    next.timestamp()
}

// ---------------------------------------------------------------- booking

#[derive(Clone, Debug)]
pub struct Slot {
    pub date: String,
    pub start_time: String,
    pub end_time: String,
    pub capacity: i64,
    pub booked: i64,
}

impl Slot {
    pub fn remaining(&self) -> i64 {
        (self.capacity - self.booked).max(0)
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "date": self.date,
            "start_time": self.start_time,
            "end_time": self.end_time,
            "capacity": self.capacity,
            "booked": self.booked,
            "remaining": self.remaining(),
        })
    }
}

/// Seats already held (reserved or confirmed) for one slot.
pub async fn booked_seats(product_id: i64, date: &str, start_time: &str) -> i64 {
    Booking::query()
        .filter(
            Booking::product_id.eq(product_id)
                & Booking::slot_date.eq(date.to_string())
                & Booking::start_time.eq(start_time.to_string()),
        )
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|booking| matches!(booking.status.as_str(), "reserved" | "confirmed"))
        .map(|booking| booking.quantity)
        .sum()
}

/// Concrete slots for the next `days` days from the weekly templates,
/// minus blackout dates, with live remaining capacity.
pub async fn upcoming_slots(product_id: i64, days: i64) -> Vec<Slot> {
    let schedules = BookingSchedule::query()
        .filter(BookingSchedule::product_id.eq(product_id) & BookingSchedule::is_active.eq(true))
        .order_by(BookingSchedule::weekday.asc())
        .order_by(BookingSchedule::start_time.asc())
        .get()
        .await
        .unwrap_or_default();
    if schedules.is_empty() {
        return Vec::new();
    }
    let blackouts: Vec<String> = BookingBlackout::query()
        .filter(BookingBlackout::product_id.eq(product_id))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|blackout| blackout.date)
        .collect();

    let mut slots = Vec::new();
    for offset in 0..days.max(1) {
        let date = today().plus(offset.days());
        let date_str = date_string(date);
        if blackouts.contains(&date_str) {
            continue;
        }
        let weekday = weekday_of(date);
        for schedule in schedules.iter().filter(|schedule| schedule.weekday == weekday) {
            let (Some(start), Some(end)) = (parse_time(&schedule.start_time), parse_time(&schedule.end_time)) else {
                continue;
            };
            let duration = schedule.slot_duration_minutes.max(5);
            let mut cursor = start;
            while cursor + duration <= end {
                let start_time = format_time(cursor);
                // Today's slots that already started are not bookable.
                let already_started = offset == 0 && {
                    let now = laravel::now();
                    cursor <= now.hour() as i64 * 60 + now.minute() as i64
                };
                if !already_started {
                    let booked = booked_seats(product_id, &date_str, &start_time).await;
                    slots.push(Slot {
                        date: date_str.clone(),
                        start_time,
                        end_time: format_time(cursor + duration),
                        capacity: schedule.capacity.max(1),
                        booked,
                    });
                }
                cursor += duration;
            }
        }
    }
    slots
}

/// The slot a cart line asks for, if it exists and still has room for
/// `quantity` seats. Returns remaining capacity.
pub async fn slot_remaining(product_id: i64, date: &str, start_time: &str) -> Option<i64> {
    upcoming_slots(product_id, 60)
        .await
        .into_iter()
        .find(|slot| slot.date == date && slot.start_time == start_time)
        .map(|slot| slot.remaining())
}

/// Reserve seats for every booking line on a freshly placed order.
/// Capacity is re-checked here (checkout time), so two carts racing for
/// the last seat cannot both confirm: the loser gets `false` and the
/// caller rolls the order back, exactly like stock reservation.
pub async fn reserve_bookings_for_order(
    order: &Order,
    lines: &[(CartItem, Product, OrderItem)],
) -> laravel::Result<bool> {
    for (item, product, order_item) in lines {
        if product.product_type != "booking" {
            continue;
        }
        let (Some(date), Some(start_time)) = (&item.booking_date, &item.booking_start_time) else {
            return Ok(false);
        };
        let Some(slot) = upcoming_slots(product.id, 60)
            .await
            .into_iter()
            .find(|slot| &slot.date == date && &slot.start_time == start_time)
        else {
            return Ok(false);
        };
        if slot.remaining() < item.quantity {
            // Roll back seats this order already took.
            cancel_bookings_for_order(order.id).await?;
            return Ok(false);
        }
        let _ = create!(Booking {
            order_id: Some(order.id),
            order_item_id: Some(order_item.id),
            product_id: product.id,
            user_id: order.user_id,
            customer_name: order.customer_name.clone(),
            customer_email: order.customer_email.clone(),
            slot_date: date.clone(),
            start_time: start_time.clone(),
            end_time: slot.end_time.clone(),
            quantity: item.quantity,
            status: "reserved".to_string(),
            reminder_sent_at: None::<Timestamp>,
        })
        .await?;
    }
    Ok(true)
}

pub async fn confirm_bookings_for_order(order_id: i64) -> laravel::Result<()> {
    Booking::query()
        .filter(Booking::order_id.eq(Some(order_id)) & Booking::status.eq("reserved".to_string()))
        .update()
        .status("confirmed".to_string())
        .await?;
    Ok(())
}

pub async fn cancel_bookings_for_order(order_id: i64) -> laravel::Result<()> {
    for mut booking in Booking::query()
        .filter(Booking::order_id.eq(Some(order_id)))
        .get()
        .await?
    {
        if matches!(booking.status.as_str(), "reserved" | "confirmed") {
            update!(booking {
                status: "cancelled".to_string()
            })
            .await?;
        }
    }
    Ok(())
}

/// Reminder emails for confirmed/reserved bookings happening tomorrow.
/// Scheduler-driven; each booking is reminded once.
pub async fn send_booking_reminders() -> laravel::Result<usize> {
    let tomorrow = date_string(today().plus(1.days()));
    let bookings = Booking::query()
        .filter(Booking::slot_date.eq(tomorrow))
        .get()
        .await?
        .into_iter()
        .filter(|booking| {
            matches!(booking.status.as_str(), "reserved" | "confirmed") && booking.reminder_sent_at.is_none()
        })
        .collect::<Vec<_>>();
    let mut sent = 0;
    for mut booking in bookings {
        let product_name = Product::find(booking.product_id)
            .await?
            .map(|product| product.name)
            .unwrap_or_else(|| "your booking".to_string());
        let result = crate::mail::send_extension_email(
            &booking.customer_email,
            &booking.customer_name,
            &format!("Reminder: {product_name} tomorrow"),
            "Your booking is tomorrow",
            &format!("We look forward to seeing you for {product_name}."),
            &format!(
                "{} at {}–{} ({} seat{})",
                booking.slot_date,
                booking.start_time,
                booking.end_time,
                booking.quantity,
                if booking.quantity == 1 { "" } else { "s" }
            ),
            "/account/wallet?tab=bookings",
        )
        .await;
        if result.is_ok() {
            update!(booking {
                reminder_sent_at: Some(laravel::now().timestamp())
            })
            .await?;
            sent += 1;
        }
    }
    Ok(sent)
}

// ------------------------------------------------------------- gift cards

pub fn generate_gift_card_code() -> String {
    let raw = laravel::str::random(16).to_uppercase();
    let clean: String = raw.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let clean = format!("{clean:0<16}").chars().take(16).collect::<String>();
    format!(
        "GIFT-{}-{}-{}-{}",
        &clean[0..4],
        &clean[4..8],
        &clean[8..12],
        &clean[12..16]
    )
}

pub struct NewGiftCard {
    pub amount_cents: i64,
    pub currency: String,
    pub purchaser_user_id: Option<i64>,
    pub recipient_email: Option<String>,
    pub recipient_name: Option<String>,
    pub message: Option<String>,
    pub deliver_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub order_id: Option<i64>,
    pub order_item_id: Option<i64>,
    pub created_by_admin: bool,
    pub code: Option<String>,
}

pub async fn issue_gift_card(input: NewGiftCard) -> laravel::Result<GiftCard> {
    let code = match input.code {
        Some(code) => code.trim().to_uppercase(),
        None => loop {
            let candidate = generate_gift_card_code();
            let exists = GiftCard::query()
                .filter(GiftCard::code.eq(candidate.clone()))
                .exists()
                .await?;
            if !exists {
                break candidate;
            }
        },
    };
    let card = create!(GiftCard {
        code,
        initial_amount_cents: input.amount_cents,
        balance_cents: input.amount_cents,
        currency: input.currency,
        status: "active".to_string(),
        purchaser_user_id: input.purchaser_user_id,
        recipient_email: input.recipient_email,
        recipient_name: input.recipient_name,
        message: input.message,
        deliver_at: input.deliver_at,
        delivered_at: None::<Timestamp>,
        expires_at: input.expires_at,
        order_id: input.order_id,
        order_item_id: input.order_item_id,
        created_by_admin: input.created_by_admin,
    })
    .await?;
    record_gift_transaction(&card, input.order_id, "issue", input.amount_cents, None).await?;
    Ok(card)
}

async fn record_gift_transaction(
    card: &GiftCard,
    order_id: Option<i64>,
    kind: &str,
    amount_cents: i64,
    note: Option<String>,
) -> laravel::Result<()> {
    let _ = create!(GiftCardTransaction {
        gift_card_id: card.id,
        order_id,
        kind: kind.to_string(),
        amount_cents,
        balance_after_cents: card.balance_cents,
        note,
    })
    .await?;
    Ok(())
}

pub async fn find_gift_card(code: &str) -> Option<GiftCard> {
    GiftCard::query()
        .filter(GiftCard::code.eq(code.trim().to_uppercase()))
        .first()
        .await
        .ok()
        .flatten()
}

/// Debit a gift card for an order, atomically: the conditional update
/// only lands while the balance still covers the amount, so concurrent
/// checkouts cannot over-redeem. Returns the amount actually redeemed.
pub async fn redeem_gift_card(code: &str, order_id: i64, wanted_cents: i64) -> laravel::Result<i64> {
    let Some(card) = find_gift_card(code).await else {
        return Ok(0);
    };
    if !card.is_redeemable() || wanted_cents <= 0 {
        return Ok(0);
    }
    let amount = wanted_cents.min(card.balance_cents);
    let affected = GiftCard::query()
        .filter(
            GiftCard::id.eq(card.id) & GiftCard::status.eq("active".to_string()) & GiftCard::balance_cents.ge(amount),
        )
        .decrement(GiftCard::balance_cents, amount)
        .await?;
    if affected != 1 {
        return Ok(0);
    }
    let mut card = GiftCard::find(card.id).await?.unwrap_or(card);
    if card.balance_cents <= 0 {
        update!(card {
            status: "depleted".to_string()
        })
        .await?;
        card.status = "depleted".to_string();
    }
    record_gift_transaction(&card, Some(order_id), "redeem", -amount, None).await?;
    Ok(amount)
}

/// Give a redemption back (checkout failure / order cancellation).
pub async fn restore_gift_card_for_order(order: &Order) -> laravel::Result<()> {
    if order.gift_card_cents <= 0 {
        return Ok(());
    }
    let Some(code) = &order.gift_card_code else {
        return Ok(());
    };
    let already = GiftCardTransaction::query()
        .filter(GiftCardTransaction::order_id.eq(Some(order.id)))
        .get()
        .await?
        .into_iter()
        .any(|row| row.kind == "refund");
    if already {
        return Ok(());
    }
    let Some(mut card) = find_gift_card(code).await else {
        return Ok(());
    };
    if card.status == "void" {
        return Ok(());
    }
    GiftCard::query()
        .filter(GiftCard::id.eq(card.id))
        .increment(GiftCard::balance_cents, order.gift_card_cents)
        .await?;
    card = GiftCard::find(card.id).await?.unwrap_or(card);
    if card.status == "depleted" && card.balance_cents > 0 {
        update!(card {
            status: "active".to_string()
        })
        .await?;
        card.status = "active".to_string();
    }
    record_gift_transaction(
        &card,
        Some(order.id),
        "refund",
        order.gift_card_cents,
        Some("Order cancelled".to_string()),
    )
    .await?;
    Ok(())
}

/// Issue gift cards bought on a paid order (idempotent per order item),
/// then deliver any that are due.
pub async fn issue_gift_cards_for_order(order: &Order) -> laravel::Result<usize> {
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await?;
    let mut issued = 0;
    for item in items {
        let Some(product_id) = item.product_id else {
            continue;
        };
        let Some(product) = Product::find(product_id).await? else {
            continue;
        };
        if product.product_type != "gift_card" {
            continue;
        }
        let existing = GiftCard::query()
            .filter(GiftCard::order_item_id.eq(Some(item.id)))
            .exists()
            .await?;
        if existing {
            continue;
        }
        // Purchase details were snapshotted onto the cart line; the
        // order item name carries recipient when present (see checkout).
        let (recipient_email, recipient_name, message, deliver_at) = parse_gift_snapshot(&item);
        for _ in 0..item.quantity.max(1) {
            issue_gift_card(NewGiftCard {
                amount_cents: item.unit_price_cents,
                currency: order.currency.clone(),
                purchaser_user_id: order.user_id,
                recipient_email: recipient_email.clone().or_else(|| Some(order.customer_email.clone())),
                recipient_name: recipient_name.clone(),
                message: message.clone(),
                deliver_at,
                expires_at: Some(add_interval(laravel::now().timestamp(), "year", 1)),
                order_id: Some(order.id),
                order_item_id: Some(item.id),
                created_by_admin: false,
                code: None,
            })
            .await?;
            issued += 1;
        }
    }
    if issued > 0 {
        deliver_due_gift_cards().await?;
    }
    Ok(issued)
}

/// Gift purchase details travel in the order item variant_name slot as
/// JSON (set at checkout), keeping the snapshot with the order.
fn parse_gift_snapshot(item: &OrderItem) -> (Option<String>, Option<String>, Option<String>, Option<Timestamp>) {
    let Some(raw) = &item.variant_name else {
        return (None, None, None, None);
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) else {
        return (None, None, None, None);
    };
    let text = |key: &str| {
        value
            .get(key)
            .and_then(|value| value.as_str())
            .map(str::to_string)
            .filter(|value| !value.trim().is_empty())
    };
    let deliver_at = text("deliver_date").and_then(|date| {
        parse_date(&date).map(|date| {
            date.at(9, 0, 0, 0)
                .in_tz("UTC")
                .map(|zoned| zoned.timestamp())
                .unwrap_or_else(|_| laravel::now().timestamp())
        })
    });
    (
        text("recipient_email"),
        text("recipient_name"),
        text("message"),
        deliver_at,
    )
}

/// Email every due, undelivered gift card to its recipient.
pub async fn deliver_due_gift_cards() -> laravel::Result<usize> {
    let now = laravel::now().timestamp();
    let cards = GiftCard::query()
        .filter(GiftCard::status.eq("active".to_string()))
        .get()
        .await?
        .into_iter()
        .filter(|card| {
            card.delivered_at.is_none()
                && card.recipient_email.is_some()
                && card.deliver_at.as_ref().is_none_or(|deliver| *deliver <= now)
        })
        .collect::<Vec<_>>();
    let mut delivered = 0;
    for mut card in cards {
        let email = card.recipient_email.clone().unwrap_or_default();
        let name = card.recipient_name.clone().unwrap_or_else(|| "there".to_string());
        let message = card
            .message
            .clone()
            .unwrap_or_else(|| "Someone sent you a Rupirate gift card.".to_string());
        let result = crate::mail::send_extension_email(
            &email,
            &name,
            "You received a Rupirate gift card",
            "A gift card for you",
            &message,
            &format!(
                "Code {} — balance {} {:.2}",
                card.code,
                card.currency,
                card.balance_cents as f64 / 100.0
            ),
            "/account/wallet?tab=gift-cards",
        )
        .await;
        if result.is_ok() {
            update!(card {
                delivered_at: Some(laravel::now().timestamp())
            })
            .await?;
            delivered += 1;
        }
    }
    Ok(delivered)
}

/// Admin balance adjustment / void, with ledger rows.
pub async fn adjust_gift_card(card: &mut GiftCard, delta_cents: i64, note: Option<String>) -> laravel::Result<()> {
    let next = (card.balance_cents + delta_cents).max(0);
    let applied = next - card.balance_cents;
    let status = if next <= 0 && card.status == "active" {
        "depleted".to_string()
    } else if next > 0 && card.status == "depleted" {
        "active".to_string()
    } else {
        card.status.clone()
    };
    update!(card {
        balance_cents: next,
        status: status.clone()
    })
    .await?;
    card.balance_cents = next;
    card.status = status;
    record_gift_transaction(card, None, "adjust", applied, note).await
}

pub async fn void_gift_card(card: &mut GiftCard) -> laravel::Result<()> {
    let removed = card.balance_cents;
    update!(card {
        balance_cents: 0_i64,
        status: "void".to_string()
    })
    .await?;
    card.balance_cents = 0;
    card.status = "void".to_string();
    record_gift_transaction(card, None, "void", -removed, None).await
}

// ---------------------------------------------------------- subscriptions

pub async fn plan_for_product(product_id: i64, plan_id: i64) -> Option<SubscriptionPlan> {
    SubscriptionPlan::query()
        .filter(
            SubscriptionPlan::id.eq(plan_id)
                & SubscriptionPlan::product_id.eq(product_id)
                & SubscriptionPlan::is_active.eq(true),
        )
        .first()
        .await
        .ok()
        .flatten()
}

/// Create subscriptions for subscription lines on a placed order.
/// Idempotent per initial order + plan + product.
pub async fn create_subscriptions_for_order(
    order: &Order,
    lines: &[(CartItem, Product, OrderItem)],
    unit_prices: &[i64],
) -> laravel::Result<usize> {
    let Some(user_id) = order.user_id else {
        return Ok(0);
    };
    let mut created = 0;
    for (index, (item, product, _order_item)) in lines.iter().enumerate() {
        let Some(plan_id) = item.subscription_plan_id else {
            continue;
        };
        let Some(plan) = plan_for_product(product.id, plan_id).await else {
            continue;
        };
        let existing = Subscription::query()
            .filter(
                Subscription::initial_order_id.eq(Some(order.id))
                    & Subscription::plan_id.eq(plan.id)
                    & Subscription::product_id.eq(product.id),
            )
            .exists()
            .await?;
        if existing {
            continue;
        }
        let now = laravel::now().timestamp();
        let trial_ends_at = (plan.trial_days > 0).then(|| add_interval(now, "day", plan.trial_days));
        let next_billing_at = match trial_ends_at {
            Some(trial_end) => trial_end,
            None => add_interval(now, &plan.interval_unit, plan.interval_count),
        };
        let _ = create!(Subscription {
            user_id,
            product_id: product.id,
            plan_id: plan.id,
            variant_id: item.variant_id,
            quantity: item.quantity,
            status: if plan.trial_days > 0 {
                "trialing".to_string()
            } else {
                "active".to_string()
            },
            unit_price_cents: plan.discounted_price(unit_prices[index]),
            currency: order.currency.clone(),
            payment_method_code: order.payment_method_code.clone(),
            customer_name: order.customer_name.clone(),
            customer_email: order.customer_email.clone(),
            shipping_address: order.shipping_address.clone(),
            current_period_start: Some(now),
            current_period_end: Some(next_billing_at),
            next_billing_at: Some(next_billing_at),
            trial_ends_at,
            cancelled_at: None::<Timestamp>,
            skip_next: false,
            failed_attempts: 0_i64,
            initial_order_id: Some(order.id),
            last_order_id: Some(order.id),
        })
        .await?;
        created += 1;
    }
    Ok(created)
}

fn is_card_method(code: Option<&str>) -> bool {
    matches!(code, Some("stripe") | Some("paddle"))
}

/// Renew every due subscription: skip, create the renewal order +
/// invoice, or dunning-fail card subscriptions (no saved payment
/// method to charge off-session — see module docs). Scheduler-driven
/// and directly testable.
pub async fn process_due_subscriptions() -> laravel::Result<usize> {
    let now = laravel::now().timestamp();
    let due = Subscription::query()
        .get()
        .await?
        .into_iter()
        .filter(|subscription| {
            matches!(subscription.status.as_str(), "active" | "trialing" | "past_due")
                && subscription.next_billing_at.as_ref().is_some_and(|next| *next <= now)
        })
        .collect::<Vec<_>>();
    let mut processed = 0;
    for subscription in due {
        renew_subscription(subscription).await?;
        processed += 1;
    }
    Ok(processed)
}

async fn renew_subscription(mut subscription: Subscription) -> laravel::Result<()> {
    let Some(plan) = SubscriptionPlan::find(subscription.plan_id).await? else {
        return Ok(());
    };
    let Some(product) = Product::find(subscription.product_id).await? else {
        return Ok(());
    };
    let now = laravel::now().timestamp();
    let next_billing = add_interval(now, &plan.interval_unit, plan.interval_count);

    if subscription.skip_next {
        update!(subscription {
            skip_next: false,
            status: "active".to_string(),
            current_period_start: Some(now),
            current_period_end: Some(next_billing),
            next_billing_at: Some(next_billing),
        })
        .await?;
        return Ok(());
    }

    let total = subscription.unit_price_cents * subscription.quantity.max(1);
    let order = create!(Order {
        number: format!(
            "RS-SUB-{}-{}",
            subscription.id,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_micros()
        ),
        user_id: Some(subscription.user_id),
        customer_name: subscription.customer_name.clone(),
        customer_email: subscription.customer_email.clone(),
        status: "pending".to_string(),
        payment_status: "unpaid".to_string(),
        currency: subscription.currency.clone(),
        subtotal_cents: total,
        shipping_cents: 0_i64,
        total_cents: total,
        shipping_address: subscription.shipping_address.clone(),
        stripe_checkout_session_id: None::<String>,
        stripe_payment_intent_id: None::<String>,
        coupon_code: None::<String>,
        discount_cents: 0_i64,
        rule_discount_cents: 0_i64,
        tax_cents: 0_i64,
        tax_inclusive: false,
        display_currency: Some(subscription.currency.clone()),
        exchange_rate: Some("1".to_string()),
        display_subtotal_cents: Some(total),
        display_tax_cents: Some(0_i64),
        display_total_cents: Some(total),
        channel_id: None::<i64>,
        locale_code: None::<String>,
        shipping_method_code: None::<String>,
        shipping_method_title: None::<String>,
        payment_method_code: subscription.payment_method_code.clone(),
        payment_method_title: Some("Subscription renewal".to_string()),
        customer_group_id: None::<i64>,
        customer_group_code: None::<String>,
        gift_card_cents: 0_i64,
        gift_card_code: None::<String>,
        paid_at: None::<Timestamp>,
        stock_released: false,
        confirmation_sent_at: None::<Timestamp>,
        notes: Some(format!("Subscription #{} renewal ({})", subscription.id, plan.name)),
    })
    .await?;
    let _ = create!(OrderItem {
        order_id: order.id,
        product_id: Some(product.id),
        product_name: product.name.clone(),
        variant_id: subscription.variant_id,
        variant_name: Some(plan.name.clone()),
        sku: product.sku.clone(),
        quantity: subscription.quantity.max(1),
        unit_price_cents: subscription.unit_price_cents,
        original_unit_price_cents: None::<i64>,
        line_total_cents: total,
        tax_cents: 0_i64,
        tax_rate_basis_points: None::<i64>,
    })
    .await?;
    // Reserve stock for physical renewals; a shortfall still leaves the
    // order for admin follow-up rather than dropping the renewal.
    if product.needs_shipping() {
        let _ = crate::inventory::reserve_with_ttl(
            order.id,
            None,
            crate::inventory::Pool::product(product.id),
            subscription.quantity.max(1),
            None,
            product.allows_backorders(),
            crate::inventory::reservation_ttl_hours(true).await,
        )
        .await;
    }
    let invoice = crate::sales::ensure_invoice(&order).await?;
    let _ = crate::sales::record_history(
        order.id,
        None,
        "system",
        Some(order.status.clone()),
        Some(order.payment_status.clone()),
        Some(format!(
            "Subscription renewal order created; invoice {} issued.",
            invoice.number
        )),
        true,
    )
    .await;

    if is_card_method(subscription.payment_method_code.as_deref()) {
        // No saved payment method to charge: dunning path.
        let attempts = subscription.failed_attempts + 1;
        let cancelled = attempts >= 3;
        let retry_at = add_interval(now, "day", 3);
        update!(subscription {
            status: if cancelled {
                "cancelled".to_string()
            } else {
                "past_due".to_string()
            },
            failed_attempts: attempts,
            last_order_id: Some(order.id),
            next_billing_at: Some(retry_at),
            cancelled_at: cancelled.then_some(now),
        })
        .await?;
        let _ = crate::mail::send_extension_email(
            &subscription.customer_email,
            &subscription.customer_name,
            "We could not renew your subscription",
            "Payment needed for your renewal",
            &format!(
                "Your {} subscription renewal order {} is awaiting payment. Please pay it from your account so we can keep it going.",
                product.name, order.number
            ),
            &format!("Invoice {} — {} {:.2}", invoice.number, subscription.currency, total as f64 / 100.0),
            &format!("/account/orders/{}", order.id),
        )
        .await;
        return Ok(());
    }

    // Offline methods: renewal order awaits payment confirmation in
    // admin (same as a normal bank/COD order); period advances.
    update!(subscription {
        status: "active".to_string(),
        failed_attempts: 0_i64,
        last_order_id: Some(order.id),
        current_period_start: Some(now),
        current_period_end: Some(next_billing),
        next_billing_at: Some(next_billing),
        trial_ends_at: None::<Timestamp>,
    })
    .await?;
    let _ = crate::mail::send_extension_email(
        &subscription.customer_email,
        &subscription.customer_name,
        &format!("Your {} subscription renewed", product.name),
        "Subscription renewal",
        &format!(
            "A renewal order {} was created for your {} subscription.",
            order.number, product.name
        ),
        &format!(
            "Invoice {} — {} {:.2}",
            invoice.number,
            subscription.currency,
            total as f64 / 100.0
        ),
        &format!("/account/orders/{}", order.id),
    )
    .await;
    Ok(())
}
