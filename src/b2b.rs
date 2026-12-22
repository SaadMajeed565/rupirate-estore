//! Phase 6b extensions: loyalty/rewards + B2B (company accounts,
//! approval workflow, quotes, tier pricing, credit terms).
//!
//! Package decisions (checked 2026-12-21):
//! - The rupirate facade (0.5.1) has no `wallet` feature — the feature
//!   list was read in full; nothing owns points/credit balances. The
//!   points ledger is store domain, like gift cards in Phase 6a.
//! - Facade `tenancy` is multi-tenancy with per-tenant databases and
//!   request scoping; a company account here is a buyer organisation
//!   inside one store (members, credit limit, approval threshold), so
//!   adopting tenancy would split the catalog per company. Rejected.
//! - Facade `permission` already carries admin roles; company roles
//!   (buyer/approver/admin) are scoped to one company, and global
//!   permission roles would leak across companies, so membership rows
//!   carry the role. Settings stay on `StoreSetting`
//!   (rupirate-settings), email/scheduler are framework built-ins.
//!
//! Stacking order at checkout (documented, fixed): group price ->
//! tier price -> catalog rules -> cart rules -> coupon -> loyalty
//! points -> gift card (gift card is a payment tender, applied last).

use laravel::model::{create, update};
use laravel::time::{Dates, Timestamp, ToSpan};

use crate::extensions::add_interval;
use crate::models::{
    Company, CompanyMember, CustomerGroup, LoyaltyAccount, LoyaltyTransaction, Order, Product, Quote, QuoteItem,
    StoreSetting, User,
};

// ---------------------------------------------------------------- loyalty

#[derive(Clone, Copy, Debug)]
pub struct LoyaltySettings {
    pub enabled: bool,
    /// Points earned per 100 cents of earn base (default 1 = 1 per $1).
    pub earn_points_per_100_cents: i64,
    /// Money value of one point when redeemed.
    pub point_value_cents: i64,
    pub min_redeem_points: i64,
    /// Cap: points may cover at most this percent of the discounted
    /// merchandise subtotal.
    pub max_redeem_percent: i64,
    /// Earn lots lapse after this many days; 0 = never.
    pub expiry_days: i64,
}

pub async fn loyalty_settings() -> LoyaltySettings {
    LoyaltySettings {
        enabled: StoreSetting::get("loyalty_enabled")
            .await
            .map(|value| matches!(value.trim(), "1" | "true" | "yes" | "on"))
            .unwrap_or(true),
        earn_points_per_100_cents: StoreSetting::get_i64("loyalty_earn_points_per_100_cents", 1)
            .await
            .max(0),
        point_value_cents: StoreSetting::get_i64("loyalty_point_value_cents", 1).await.max(1),
        min_redeem_points: StoreSetting::get_i64("loyalty_min_redeem_points", 100).await.max(0),
        max_redeem_percent: StoreSetting::get_i64("loyalty_max_redeem_percent", 50)
            .await
            .clamp(0, 100),
        expiry_days: StoreSetting::get_i64("loyalty_expiry_days", 365).await.max(0),
    }
}

pub async fn loyalty_account(user_id: i64) -> laravel::Result<LoyaltyAccount> {
    if let Some(account) = LoyaltyAccount::query()
        .filter(LoyaltyAccount::user_id.eq(user_id))
        .first()
        .await?
    {
        return Ok(account);
    }
    create!(LoyaltyAccount { user_id }).await
}

pub async fn points_balance(user_id: i64) -> i64 {
    LoyaltyAccount::query()
        .filter(LoyaltyAccount::user_id.eq(user_id))
        .first()
        .await
        .ok()
        .flatten()
        .map(|account| account.points_balance)
        .unwrap_or(0)
}

/// Apply a signed points movement and write the ledger row. The
/// balance never goes below zero; returns the points actually applied.
async fn apply_points(
    user_id: i64,
    order_id: Option<i64>,
    refund_id: Option<i64>,
    kind: &str,
    points: i64,
    expires_at: Option<Timestamp>,
    note: Option<String>,
) -> laravel::Result<i64> {
    if points == 0 {
        return Ok(0);
    }
    let account = loyalty_account(user_id).await?;
    let applied = if points < 0 {
        // Conditional debit: concurrent spends cannot overdraw.
        let wanted = -points;
        let affected = LoyaltyAccount::query()
            .filter(LoyaltyAccount::id.eq(account.id) & LoyaltyAccount::points_balance.ge(wanted))
            .decrement(LoyaltyAccount::points_balance, wanted)
            .await?;
        if affected == 1 {
            points
        } else if account.points_balance > 0 {
            let partial = account.points_balance;
            let affected = LoyaltyAccount::query()
                .filter(LoyaltyAccount::id.eq(account.id) & LoyaltyAccount::points_balance.ge(partial))
                .decrement(LoyaltyAccount::points_balance, partial)
                .await?;
            if affected == 1 { -partial } else { 0 }
        } else {
            0
        }
    } else {
        LoyaltyAccount::query()
            .filter(LoyaltyAccount::id.eq(account.id))
            .increment(LoyaltyAccount::points_balance, points)
            .await?;
        points
    };
    if applied == 0 {
        return Ok(0);
    }
    // Consume earn lots oldest-first on any debit so expiry only ever
    // lapses points that are genuinely unspent.
    if applied < 0 {
        consume_lots(user_id, -applied).await?;
    }
    let account = LoyaltyAccount::find(account.id).await?.unwrap_or(account);
    if kind == "earn" && applied > 0 {
        LoyaltyAccount::query()
            .filter(LoyaltyAccount::id.eq(account.id))
            .increment(LoyaltyAccount::lifetime_earned, applied)
            .await?;
    }
    if kind == "redeem" && applied < 0 {
        LoyaltyAccount::query()
            .filter(LoyaltyAccount::id.eq(account.id))
            .increment(LoyaltyAccount::lifetime_redeemed, -applied)
            .await?;
    }
    let _ = create!(LoyaltyTransaction {
        user_id,
        order_id,
        refund_id,
        kind: kind.to_string(),
        points: applied,
        balance_after: account.points_balance,
        remaining_points: if kind == "earn" && applied > 0 { applied } else { 0 },
        expires_at: if kind == "earn" { expires_at } else { None },
        expiry_notified_at: None::<Timestamp>,
        note,
    })
    .await?;
    Ok(applied)
}

async fn consume_lots(user_id: i64, mut points: i64) -> laravel::Result<()> {
    let lots = LoyaltyTransaction::query()
        .filter(
            LoyaltyTransaction::user_id.eq(user_id)
                & LoyaltyTransaction::kind.eq("earn".to_string())
                & LoyaltyTransaction::remaining_points.gt(0),
        )
        .order_by(LoyaltyTransaction::id.asc())
        .get()
        .await?;
    for mut lot in lots {
        if points <= 0 {
            break;
        }
        let take = lot.remaining_points.min(points);
        let remaining = lot.remaining_points - take;
        update!(lot {
            remaining_points: remaining
        })
        .await?;
        points -= take;
    }
    Ok(())
}

/// Earn base: merchandise after cart-rule/coupon/loyalty discounts.
/// Shipping and tax do not earn; the gift-card tender portion still
/// earns (it is money spent in the store).
pub fn earn_base_cents(order: &Order) -> i64 {
    (order.subtotal_cents - order.rule_discount_cents - order.discount_cents - order.loyalty_cents).max(0)
}

pub async fn points_for_order(order: &Order, settings: &LoyaltySettings) -> i64 {
    if !settings.enabled || settings.earn_points_per_100_cents <= 0 {
        return 0;
    }
    let multiplier_bp = match order.customer_group_id {
        Some(group_id) => CustomerGroup::find(group_id)
            .await
            .ok()
            .flatten()
            .map(|group| group.loyalty_multiplier_bp)
            .unwrap_or(10_000),
        None => 10_000,
    }
    .clamp(0, 100_000);
    let base_points = earn_base_cents(order) * settings.earn_points_per_100_cents / 100;
    base_points * multiplier_bp / 10_000
}

/// Award points for a paid order. Idempotent per order.
pub async fn earn_for_order(order: &Order) -> laravel::Result<i64> {
    let Some(user_id) = order.user_id else {
        return Ok(0);
    };
    let existing = LoyaltyTransaction::query()
        .filter(LoyaltyTransaction::order_id.eq(Some(order.id)) & LoyaltyTransaction::kind.eq("earn".to_string()))
        .exists()
        .await?;
    if existing {
        return Ok(0);
    }
    let settings = loyalty_settings().await;
    let points = points_for_order(order, &settings).await;
    if points <= 0 {
        return Ok(0);
    }
    let expires_at =
        (settings.expiry_days > 0).then(|| add_interval(laravel::now().timestamp(), "day", settings.expiry_days));
    let applied = apply_points(
        user_id,
        Some(order.id),
        None,
        "earn",
        points,
        expires_at,
        Some(format!("Earned on order {}", order.number)),
    )
    .await?;
    if applied > 0 {
        Order::query()
            .filter(Order::id.eq(order.id))
            .update()
            .loyalty_points_earned(applied)
            .await?;
    }
    Ok(applied)
}

/// How many points may be redeemed against a discounted merchandise
/// subtotal, honouring balance, minimum and the percent cap.
/// Returns (points, cents).
pub fn redeemable(
    settings: &LoyaltySettings,
    balance: i64,
    requested_points: i64,
    discounted_subtotal_cents: i64,
) -> (i64, i64) {
    if !settings.enabled || requested_points <= 0 || balance <= 0 {
        return (0, 0);
    }
    let cap_cents = discounted_subtotal_cents.max(0) * settings.max_redeem_percent / 100;
    let cap_points = cap_cents / settings.point_value_cents;
    let points = requested_points.min(balance).min(cap_points);
    if points < settings.min_redeem_points {
        return (0, 0);
    }
    (points, points * settings.point_value_cents)
}

/// Debit points for a placed order. Returns points actually debited;
/// the caller rolls the order back when this is short.
pub async fn redeem_for_order(user_id: i64, order_id: i64, points: i64) -> laravel::Result<i64> {
    let applied = apply_points(
        user_id,
        Some(order_id),
        None,
        "redeem",
        -points,
        None,
        Some("Redeemed at checkout".to_string()),
    )
    .await?;
    Ok(-applied)
}

/// Admin adjustment (positive or negative), ledgered.
pub async fn adjust_points(user_id: i64, points: i64, note: Option<String>) -> laravel::Result<i64> {
    let settings = loyalty_settings().await;
    let expires_at = (points > 0 && settings.expiry_days > 0)
        .then(|| add_interval(laravel::now().timestamp(), "day", settings.expiry_days));
    // Positive adjustments are earn lots so they expire like earned
    // points; the kind stays `adjust` for the history.
    let applied = apply_points(user_id, None, None, "adjust", points, None, note).await?;
    if applied > 0 && expires_at.is_some() {
        // Stamp the lot the adjust row just created.
        if let Some(mut row) = LoyaltyTransaction::query()
            .filter(LoyaltyTransaction::user_id.eq(user_id) & LoyaltyTransaction::kind.eq("adjust".to_string()))
            .order_by(LoyaltyTransaction::id.desc())
            .first()
            .await?
        {
            update!(row {
                remaining_points: applied,
                expires_at,
            })
            .await?;
        }
    }
    Ok(applied)
}

async fn order_points(order_id: i64, kind: &str) -> i64 {
    LoyaltyTransaction::query()
        .filter(LoyaltyTransaction::order_id.eq(Some(order_id)) & LoyaltyTransaction::kind.eq(kind.to_string()))
        .get()
        .await
        .unwrap_or_default()
        .iter()
        .map(|row| row.points)
        .sum()
}

/// Cancellation: give redeemed points back and take earned points
/// away. Idempotent — safe to call from every release path.
pub async fn reverse_for_cancelled_order(order: &Order) -> laravel::Result<()> {
    let Some(user_id) = order.user_id else {
        return Ok(());
    };
    let redeemed = -order_points(order.id, "redeem").await;
    let restored = order_points(order.id, "restore").await;
    if redeemed > restored {
        apply_points(
            user_id,
            Some(order.id),
            None,
            "restore",
            redeemed - restored,
            None,
            Some(format!("Points restored — order {} cancelled", order.number)),
        )
        .await?;
    }
    let earned = order_points(order.id, "earn").await;
    let reversed = -order_points(order.id, "reverse").await;
    if earned > reversed {
        apply_points(
            user_id,
            Some(order.id),
            None,
            "reverse",
            -(earned - reversed),
            None,
            Some(format!("Earn reversed — order {} cancelled", order.number)),
        )
        .await?;
    }
    Ok(())
}

/// Refund: reverse earned points and restore redeemed points in
/// proportion to the refunded share of the order; a full refund
/// settles both completely. Idempotent per refund.
pub async fn on_refund(order: &Order, refund_id: i64, refund_amount_cents: i64, fully: bool) -> laravel::Result<()> {
    let Some(user_id) = order.user_id else {
        return Ok(());
    };
    let already = LoyaltyTransaction::query()
        .filter(LoyaltyTransaction::refund_id.eq(Some(refund_id)))
        .exists()
        .await?;
    if already {
        return Ok(());
    }
    let prior_refunded: i64 = crate::models::Refund::query()
        .filter(crate::models::Refund::order_id.eq(order.id))
        .get()
        .await
        .unwrap_or_default()
        .iter()
        .map(|refund| refund.amount_cents)
        .sum();
    // Cumulative refunded share including this refund.
    let share_bp = if fully || order.total_cents <= 0 {
        10_000
    } else {
        (prior_refunded.max(refund_amount_cents) * 10_000 / order.total_cents).clamp(0, 10_000)
    };

    let earned = order_points(order.id, "earn").await;
    let reversed = -order_points(order.id, "reverse").await;
    let earn_target = earned * share_bp / 10_000;
    if earn_target > reversed {
        apply_points(
            user_id,
            Some(order.id),
            Some(refund_id),
            "reverse",
            -(earn_target - reversed),
            None,
            Some(format!("Earn reversed — refund on order {}", order.number)),
        )
        .await?;
    }

    let redeemed = -order_points(order.id, "redeem").await;
    let restored = order_points(order.id, "restore").await;
    let restore_target = redeemed * share_bp / 10_000;
    if restore_target > restored {
        apply_points(
            user_id,
            Some(order.id),
            Some(refund_id),
            "restore",
            restore_target - restored,
            None,
            Some(format!("Points restored — refund on order {}", order.number)),
        )
        .await?;
    }
    Ok(())
}

/// Daily scheduler tick: warn about lots expiring within 7 days, then
/// lapse expired lots. Returns (warned, expired_points).
pub async fn expire_loyalty_points() -> laravel::Result<(usize, i64)> {
    let now = laravel::now().timestamp();
    let warn_before = add_interval(now, "day", 7);
    let lots = LoyaltyTransaction::query()
        .filter(LoyaltyTransaction::remaining_points.gt(0))
        .get()
        .await?
        .into_iter()
        .filter(|lot| matches!(lot.kind.as_str(), "earn" | "adjust") && lot.expires_at.is_some())
        .collect::<Vec<_>>();

    let mut warned = 0;
    let mut expired_points = 0;
    for mut lot in lots {
        let expires_at = lot.expires_at.unwrap();
        if expires_at <= now {
            let points = lot.remaining_points;
            update!(lot {
                remaining_points: 0_i64
            })
            .await?;
            // Debit without consuming lots again: this lot is the one
            // lapsing, so write the expire row directly.
            let account = loyalty_account(lot.user_id).await?;
            let debit = points.min(account.points_balance);
            if debit > 0 {
                LoyaltyAccount::query()
                    .filter(LoyaltyAccount::id.eq(account.id) & LoyaltyAccount::points_balance.ge(debit))
                    .decrement(LoyaltyAccount::points_balance, debit)
                    .await?;
            }
            let balance_after = points_balance(lot.user_id).await;
            let _ = create!(LoyaltyTransaction {
                user_id: lot.user_id,
                order_id: lot.order_id,
                refund_id: None::<i64>,
                kind: "expire".to_string(),
                points: -debit,
                balance_after,
                remaining_points: 0_i64,
                expires_at: None::<Timestamp>,
                expiry_notified_at: None::<Timestamp>,
                note: Some("Points expired".to_string()),
            })
            .await?;
            expired_points += debit;
            if let Some(user) = User::find(lot.user_id).await? {
                let _ = crate::mail::send_extension_email(
                    &user.email,
                    &user.name,
                    "Some of your loyalty points expired",
                    "Points expired",
                    &format!("{debit} loyalty points reached their expiry date and were removed from your balance."),
                    &format!("Your balance is now {} points.", balance_after),
                    "/account/wallet?tab=loyalty",
                )
                .await;
            }
        } else if expires_at <= warn_before && lot.expiry_notified_at.is_none() {
            update!(lot {
                expiry_notified_at: Some(now)
            })
            .await?;
            if let Some(user) = User::find(lot.user_id).await? {
                let sent = crate::mail::send_extension_email(
                    &user.email,
                    &user.name,
                    "Your loyalty points expire soon",
                    "Points expiring soon",
                    &format!(
                        "{} loyalty points expire within 7 days. Redeem them at checkout before they lapse.",
                        lot.remaining_points
                    ),
                    &format!("Your balance is {} points.", points_balance(lot.user_id).await),
                    "/account/wallet?tab=loyalty",
                )
                .await;
                if sent.is_ok() {
                    warned += 1;
                }
            }
        }
    }
    Ok((warned, expired_points))
}

// ---------------------------------------------------------------- company

pub struct CompanyContext {
    pub company: Company,
    pub member: CompanyMember,
}

/// The active company a user buys for, if any. A user belongs to one
/// company in this module; the first active membership wins.
pub async fn company_for_user(user_id: i64) -> Option<CompanyContext> {
    let member = CompanyMember::query()
        .filter(CompanyMember::user_id.eq(user_id) & CompanyMember::is_active.eq(true))
        .order_by(CompanyMember::id.asc())
        .first()
        .await
        .ok()
        .flatten()?;
    let company = Company::find(member.company_id).await.ok().flatten()?;
    if !company.is_active {
        return None;
    }
    Some(CompanyContext { company, member })
}

pub async fn company_members(company_id: i64) -> Vec<(CompanyMember, Option<User>)> {
    let members = CompanyMember::query()
        .filter(CompanyMember::company_id.eq(company_id))
        .order_by(CompanyMember::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut rows = Vec::new();
    for member in members {
        let user = User::find(member.user_id).await.ok().flatten();
        rows.push((member, user));
    }
    rows
}

/// Outstanding credit: unpaid company-credit orders that were not
/// cancelled/rejected. Partially refunded orders still owe the rest.
pub async fn credit_outstanding_cents(company_id: i64) -> i64 {
    Order::query()
        .filter(Order::company_id.eq(Some(company_id)))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|order| {
            order.payment_method_code.as_deref() == Some("company_credit")
                && matches!(order.payment_status.as_str(), "unpaid" | "partially_refunded")
                && !matches!(order.status.as_str(), "cancelled")
                && order.approval_status != "rejected"
        })
        .map(|order| order.total_cents)
        .sum()
}

pub async fn credit_available_cents(company: &Company) -> i64 {
    (company.credit_limit_cents - credit_outstanding_cents(company.id).await).max(0)
}

pub fn is_overdue(order: &Order) -> bool {
    order.payment_method_code.as_deref() == Some("company_credit")
        && matches!(order.payment_status.as_str(), "unpaid" | "partially_refunded")
        && order.status != "cancelled"
        && order
            .payment_due_at
            .as_ref()
            .is_some_and(|due| *due < laravel::now().timestamp())
}

/// Daily scheduler tick: remind companies about credit orders due
/// within 3 days, and flag overdue ones once. Returns emails sent.
pub async fn send_credit_reminders() -> laravel::Result<usize> {
    let now = laravel::now().timestamp();
    let soon = add_interval(now, "day", 3);
    let orders = Order::query()
        .filter(Order::payment_method_code.eq(Some("company_credit".to_string())))
        .get()
        .await?
        .into_iter()
        .filter(|order| {
            matches!(order.payment_status.as_str(), "unpaid" | "partially_refunded")
                && order.status != "cancelled"
                && order.approval_status != "rejected"
                && order.payment_due_at.is_some()
        })
        .collect::<Vec<_>>();

    let mut sent = 0;
    for mut order in orders {
        let due = order.payment_due_at.unwrap();
        let overdue = due < now;
        let (subject, heading) = if overdue {
            if order.overdue_reminder_sent_at.is_some() {
                continue;
            }
            ("Overdue: payment due for your order", "Payment overdue")
        } else if due <= soon {
            if order.credit_reminder_sent_at.is_some() {
                continue;
            }
            ("Payment due soon for your order", "Payment due soon")
        } else {
            continue;
        };
        let company_email = match order.company_id {
            Some(company_id) => Company::find(company_id).await?.and_then(|company| company.email),
            None => None,
        };
        let recipient = company_email.unwrap_or_else(|| order.customer_email.clone());
        let result = crate::mail::send_extension_email(
            &recipient,
            &order.customer_name,
            subject,
            heading,
            &format!(
                "Order {} ({}) is on company credit terms and payment is {}.",
                order.number,
                order.company_name.clone().unwrap_or_default(),
                if overdue { "overdue" } else { "due within 3 days" }
            ),
            &format!(
                "Amount due: {} {:.2}{}",
                order.currency,
                order.total_cents as f64 / 100.0,
                order
                    .purchase_order_number
                    .as_ref()
                    .map(|po| format!(" · PO {po}"))
                    .unwrap_or_default()
            ),
            &format!("/account/orders/{}", order.id),
        )
        .await;
        if result.is_ok() {
            if overdue {
                update!(order {
                    overdue_reminder_sent_at: Some(now)
                })
                .await?;
            } else {
                update!(order {
                    credit_reminder_sent_at: Some(now)
                })
                .await?;
            }
            sent += 1;
        }
    }
    Ok(sent)
}

/// Email every approver/admin of a company about a pending order.
pub async fn notify_approvers(order: &Order) {
    let Some(company_id) = order.company_id else {
        return;
    };
    for (member, user) in company_members(company_id).await {
        if !member.is_active || !member.can_approve() || Some(member.user_id) == order.user_id {
            continue;
        }
        let Some(user) = user else { continue };
        let _ = crate::mail::send_extension_email(
            &user.email,
            &user.name,
            &format!("Approval needed: order {}", order.number),
            "An order needs your approval",
            &format!(
                "{} placed order {} for {} {:.2}, above your company's approval threshold.",
                order.customer_name,
                order.number,
                order.currency,
                order.total_cents as f64 / 100.0
            ),
            order
                .purchase_order_number
                .as_ref()
                .map(|po| format!("Purchase order {po}"))
                .unwrap_or_default()
                .as_str(),
            "/account/business?tab=team",
        )
        .await;
    }
    crate::operations::notify_admins(
        "order_approval",
        &format!("Order {} awaiting company approval", order.number),
        &format!("{} · {} cents", order.customer_email, order.total_cents),
        Some(&format!("/admin/orders/{}", order.id)),
        Some(&format!("order_approval:{}", order.id)),
        Some("orders.manage"),
    )
    .await;
}

/// Approver decision on a pending company order.
pub async fn decide_approval(order: &Order, approver: &User, approve: bool) -> laravel::Result<bool> {
    if order.approval_status != "pending" {
        return Ok(false);
    }
    if approve {
        let mut order = order.clone();
        let next_status = if order.payment_method_code.as_deref() == Some("company_credit") {
            "processing".to_string()
        } else {
            "pending".to_string()
        };
        update!(order {
            approval_status: "approved".to_string(),
            approved_by: Some(approver.id),
            approved_at: Some(laravel::now().timestamp()),
            status: next_status,
        })
        .await?;
        if order.payment_method_code.as_deref() == Some("company_credit") {
            let _ = crate::sales::ensure_invoice(&order).await;
        }
        let _ = crate::sales::record_history(
            order.id,
            Some(approver.id),
            "status",
            Some(order.status.clone()),
            Some(order.payment_status.clone()),
            Some(format!("Order approved by {}.", approver.name)),
            true,
        )
        .await;
        let _ = crate::mail::send_extension_email(
            &order.customer_email,
            &order.customer_name,
            &format!("Order {} approved", order.number),
            "Your order was approved",
            &format!(
                "Order {} was approved and is now being processed{}.",
                order.number,
                if order.payment_method_code.as_deref() == Some("company_credit") {
                    " on company credit terms"
                } else {
                    ""
                }
            ),
            &format!("Total: {} {:.2}", order.currency, order.total_cents as f64 / 100.0),
            &format!("/account/orders/{}", order.id),
        )
        .await;
    } else {
        Order::query()
            .filter(Order::id.eq(order.id))
            .update()
            .approval_status("rejected".to_string())
            .approved_by(Some(approver.id))
            .approved_at(Some(laravel::now().timestamp()))
            .await?;
        // Release stock/bookings/gift card and restore loyalty points.
        crate::orders::release_order_reservation(order.id, "cancelled", "failed").await?;
        let _ = crate::mail::send_extension_email(
            &order.customer_email,
            &order.customer_name,
            &format!("Order {} was not approved", order.number),
            "Your order was not approved",
            &format!(
                "Order {} was rejected by your company's approver and has been cancelled. Any points or gift-card balance used were restored.",
                order.number
            ),
            "",
            "/account/business?tab=team",
        )
        .await;
    }
    Ok(true)
}

// ----------------------------------------------------------------- quotes

pub async fn quote_items(quote_id: i64) -> Vec<QuoteItem> {
    QuoteItem::query()
        .filter(QuoteItem::quote_id.eq(quote_id))
        .order_by(QuoteItem::id.asc())
        .get()
        .await
        .unwrap_or_default()
}

/// (product, variant id, variant name, quantity, unit price cents)
pub type QuoteOrderLine = (Product, Option<i64>, Option<String>, i64, i64);

/// Create a quote request from priced lines.
pub async fn create_quote_request(
    user: &User,
    company_id: Option<i64>,
    message: Option<String>,
    currency: &str,
    lines: Vec<QuoteOrderLine>,
) -> laravel::Result<Quote> {
    let number = crate::sales::next_number("quote", "QUO").await?;
    let subtotal: i64 = lines.iter().map(|line| line.4 * line.3).sum();
    let quote = create!(Quote {
        number,
        company_id,
        user_id: user.id,
        customer_name: user.name.clone(),
        customer_email: user.email.clone(),
        status: "requested".to_string(),
        message,
        admin_note: None::<String>,
        currency: currency.to_string(),
        subtotal_cents: subtotal,
        discount_cents: 0_i64,
        shipping_cents: 0_i64,
        tax_cents: 0_i64,
        total_cents: subtotal,
        valid_until: None::<Timestamp>,
        order_id: None::<i64>,
        responded_by: None::<i64>,
        responded_at: None::<Timestamp>,
    })
    .await?;
    for (product, variant_id, variant_name, quantity, unit_price) in lines {
        let _ = create!(QuoteItem {
            quote_id: quote.id,
            product_id: Some(product.id),
            variant_id,
            name: match variant_name {
                Some(name) => format!("{} — {}", product.name, name),
                None => product.name.clone(),
            },
            sku: product.sku.clone(),
            quantity,
            requested_unit_price_cents: unit_price,
            unit_price_cents: None::<i64>,
            line_total_cents: unit_price * quantity,
        })
        .await?;
    }
    crate::operations::notify_admins(
        "quote_request",
        &format!("Quote request {}", quote.number),
        &format!("{} requested a quote for {} cents.", user.email, subtotal),
        Some("/admin/extensions/quotes"),
        Some(&format!("quote_request:{}", quote.id)),
        Some("extensions.manage"),
    )
    .await;
    Ok(quote)
}

/// Accept a quoted quote: convert it to an order at the quoted prices.
/// Payment is company credit when the company has credit and the
/// buyer chooses it, otherwise bank transfer terms. Stock is reserved
/// exactly like checkout; a shortfall leaves the quote quoted.
pub async fn accept_quote(
    quote: &Quote,
    user: &User,
    use_credit: bool,
    purchase_order_number: Option<String>,
    shipping_address: Option<String>,
) -> Result<Order, String> {
    if quote.status != "quoted" || quote.is_expired() {
        return Err("This quote is no longer available to accept.".to_string());
    }
    let items = quote_items(quote.id).await;
    if items.is_empty() {
        return Err("This quote has no items.".to_string());
    }
    let company_context = company_for_user(user.id).await;
    let company = company_context.as_ref().map(|context| &context.company);
    let on_credit = use_credit && company.is_some_and(|company| company.credit_enabled());
    if use_credit && !on_credit {
        return Err("Company credit is not available for this quote.".to_string());
    }
    if on_credit {
        let company = company.unwrap();
        let available = credit_available_cents(company).await;
        if quote.total_cents > available {
            return Err(format!(
                "This quote exceeds your available credit ({:.2} available).",
                available as f64 / 100.0
            ));
        }
    }
    let member_role = company_context
        .as_ref()
        .map(|context| context.member.role.clone())
        .unwrap_or_else(|| "buyer".to_string());
    let needs_approval = company.is_some_and(|company| {
        company
            .approval_threshold_cents
            .is_some_and(|threshold| quote.total_cents > threshold)
    }) && member_role == "buyer";

    let order = create!(Order {
        number: format!(
            "RS-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_micros()
        ),
        user_id: Some(user.id),
        customer_name: quote.customer_name.clone(),
        customer_email: quote.customer_email.clone(),
        status: if needs_approval {
            "pending_approval".to_string()
        } else if on_credit {
            "processing".to_string()
        } else {
            "pending".to_string()
        },
        payment_status: "unpaid".to_string(),
        currency: quote.currency.clone(),
        subtotal_cents: quote.subtotal_cents,
        shipping_cents: quote.shipping_cents,
        total_cents: quote.total_cents,
        shipping_address: shipping_address.or_else(|| company.and_then(|company| company.shipping_address.clone())),
        stripe_checkout_session_id: None::<String>,
        stripe_payment_intent_id: None::<String>,
        coupon_code: None::<String>,
        discount_cents: quote.discount_cents,
        rule_discount_cents: 0_i64,
        gift_card_cents: 0_i64,
        gift_card_code: None::<String>,
        loyalty_points_redeemed: 0_i64,
        loyalty_cents: 0_i64,
        loyalty_points_earned: 0_i64,
        company_id: quote.company_id.or_else(|| company.map(|company| company.id)),
        company_name: company.map(|company| company.name.clone()),
        purchase_order_number,
        approval_status: if needs_approval {
            "pending".to_string()
        } else {
            "not_required".to_string()
        },
        approved_by: None::<i64>,
        approved_at: None::<Timestamp>,
        payment_terms_days: on_credit.then(|| company.map(|company| company.payment_terms_days).unwrap_or(30)),
        payment_due_at: on_credit.then(|| {
            add_interval(
                laravel::now().timestamp(),
                "day",
                company.map(|company| company.payment_terms_days).unwrap_or(30),
            )
        }),
        credit_reminder_sent_at: None::<Timestamp>,
        overdue_reminder_sent_at: None::<Timestamp>,
        quote_id: Some(quote.id),
        tax_cents: quote.tax_cents,
        tax_inclusive: false,
        display_currency: Some(quote.currency.clone()),
        exchange_rate: Some("1".to_string()),
        display_subtotal_cents: Some(quote.subtotal_cents),
        display_tax_cents: Some(quote.tax_cents),
        display_total_cents: Some(quote.total_cents),
        channel_id: None::<i64>,
        locale_code: None::<String>,
        shipping_method_code: None::<String>,
        shipping_method_title: Some("Quote shipping".to_string()),
        payment_method_code: Some(if on_credit {
            "company_credit".to_string()
        } else {
            "bank_transfer".to_string()
        }),
        payment_method_title: Some(if on_credit {
            "Company credit".to_string()
        } else {
            "Bank transfer".to_string()
        }),
        customer_group_id: None::<i64>,
        customer_group_code: None::<String>,
        paid_at: None::<Timestamp>,
        stock_released: false,
        confirmation_sent_at: None::<Timestamp>,
        notes: Some(format!("Created from quote {}", quote.number)),
    })
    .await
    .map_err(|error| error.to_string())?;

    for item in &items {
        let unit_price = item.unit_price_cents.unwrap_or(item.requested_unit_price_cents);
        let order_item = create!(crate::models::OrderItem {
            order_id: order.id,
            product_id: item.product_id,
            product_name: item.name.clone(),
            variant_id: item.variant_id,
            variant_name: None::<String>,
            sku: item.sku.clone(),
            quantity: item.quantity,
            unit_price_cents: unit_price,
            original_unit_price_cents: (item.requested_unit_price_cents != unit_price)
                .then_some(item.requested_unit_price_cents),
            line_total_cents: unit_price * item.quantity,
            tax_cents: 0_i64,
            tax_rate_basis_points: None::<i64>,
        })
        .await
        .map_err(|error| error.to_string())?;

        if let Some(product_id) = item.product_id
            && let Ok(Some(product)) = Product::find(product_id).await
            && product.needs_shipping()
        {
            let pool = match item.variant_id {
                Some(variant_id) => crate::inventory::Pool::variant(product_id, variant_id),
                None => crate::inventory::Pool::product(product_id),
            };
            let reserved = crate::inventory::reserve_with_ttl(
                order.id,
                Some(order_item.id),
                pool,
                item.quantity,
                None,
                product.allows_backorders(),
                crate::inventory::reservation_ttl_hours(true).await,
            )
            .await
            .map_err(|error| error.to_string())?;
            if !reserved {
                let _ = crate::inventory::release_order(order.id, "released").await;
                let _ = crate::models::OrderItem::query()
                    .filter(crate::models::OrderItem::order_id.eq(order.id))
                    .delete()
                    .await;
                let _ = Order::query().filter(Order::id.eq(order.id)).delete().await;
                return Err("Some quoted items no longer have enough stock.".to_string());
            }
        }
    }

    let mut quote_row = quote.clone();
    update!(quote_row {
        status: "converted".to_string(),
        order_id: Some(order.id),
    })
    .await
    .map_err(|error| error.to_string())?;

    let _ = crate::sales::record_history(
        order.id,
        Some(user.id),
        "status",
        Some(order.status.clone()),
        Some(order.payment_status.clone()),
        Some(format!("Order created from quote {}.", quote.number)),
        true,
    )
    .await;
    if on_credit && !needs_approval {
        let _ = crate::sales::ensure_invoice(&order).await;
    }
    if needs_approval {
        notify_approvers(&order).await;
    }
    crate::webhooks::dispatch_event(
        "order.created",
        crate::webhooks::order_payload(&order, &crate::sales::order_items(order.id).await.unwrap_or_default()),
    )
    .await;
    Ok(order)
}

/// Mark quoted quotes past their validity as expired (scheduler).
pub async fn expire_quotes() -> laravel::Result<usize> {
    let now = laravel::now().timestamp();
    let stale = Quote::query()
        .filter(Quote::status.eq("quoted".to_string()))
        .get()
        .await?
        .into_iter()
        .filter(|quote| quote.valid_until.as_ref().is_some_and(|until| *until <= now))
        .collect::<Vec<_>>();
    let count = stale.len();
    for mut quote in stale {
        update!(quote {
            status: "expired".to_string()
        })
        .await?;
    }
    Ok(count)
}

pub fn days_from_now(days: i64) -> Timestamp {
    add_interval(laravel::now().timestamp(), "day", days.max(0))
}

pub fn days_ago(days: i64) -> Timestamp {
    let now = laravel::now();
    now.minus(days.max(0).days()).timestamp()
}
