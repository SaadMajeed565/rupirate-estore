//! Phase 6a: booking, subscriptions, gift cards.

use app::models::{
    Booking, BookingBlackout, BookingSchedule, Category, GiftCard, GiftCardTransaction, Invoice, Order, Product,
    Subscription, SubscriptionPlan, User,
};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

async fn make_user(role: &str) -> User {
    let user = User::factory().create().await.unwrap();
    User::query()
        .filter(User::id.eq(user.id))
        .update()
        .role(role.to_string())
        .await
        .unwrap();
    User::find(user.id).await.unwrap().unwrap()
}

async fn seed_category() {
    let _ = create!(Category {
        parent_id: None::<i64>,
        name: "Cat".to_string(),
        slug: "cat".to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap();
}

async fn make_product(slug: &str, product_type: &str, price_cents: i64, stock: i64) -> Product {
    create!(Product {
        category_id: 1_i64,
        brand_id: None::<i64>,
        product_type: product_type.to_string(),
        name: format!("Product {slug}"),
        slug: slug.to_string(),
        description: Some("Test".to_string()),
        price_cents,
        compare_at_price_cents: None::<i64>,
        stock,
        sku: None::<String>,
        image_url: None::<String>,
        is_featured: false,
        is_active: true,
    })
    .await
    .unwrap()
}

fn checkout_form(email: &str) -> Vec<(&'static str, String)> {
    vec![
        ("name", "Taylor".to_string()),
        ("email", email.to_string()),
        ("use_saved_address", "0".to_string()),
        ("line1", "1 Main St".to_string()),
        ("city", "Austin".to_string()),
        ("postal_code", "78701".to_string()),
        ("country", "US".to_string()),
        ("payment_method", "bank_transfer".to_string()),
    ]
}

/// A booking product bookable every day 10:00-12:00 in 1h slots.
async fn make_booking_product(slug: &str, capacity: i64) -> Product {
    let product = make_product(slug, "booking", 4500, 0).await;
    for weekday in 1..=7_i64 {
        create!(BookingSchedule {
            product_id: product.id,
            weekday,
            start_time: "10:00".to_string(),
            end_time: "12:00".to_string(),
            slot_duration_minutes: 60_i64,
            capacity,
            is_active: true,
        })
        .await
        .unwrap();
    }
    product
}

fn tomorrow() -> String {
    app::extensions::date_string(app::extensions::today().plus(1.days()))
}

#[laravel::test]
async fn booking_slots_respect_blackouts_capacity_and_lifecycle(app: Application) {
    seed_category().await;
    let product = make_booking_product("workshop", 2).await;
    let blackout_date = app::extensions::date_string(app::extensions::today().plus(3.days()));
    create!(BookingBlackout {
        product_id: product.id,
        date: blackout_date.clone(),
        reason: Some("Closed".to_string()),
    })
    .await
    .unwrap();

    let slots = app::extensions::upcoming_slots(product.id, 7).await;
    assert!(!slots.is_empty());
    assert!(slots.iter().all(|slot| slot.date != blackout_date));
    assert!(slots.iter().all(|slot| slot.capacity == 2 && slot.remaining() == 2));

    // Book both seats tomorrow at 10:00.
    let date = tomorrow();
    let add = app
        .post("/cart")
        .form([
            ("product_id", product.id.to_string()),
            ("quantity", "2".to_string()),
            ("booking_date", date.clone()),
            ("booking_start_time", "10:00".to_string()),
        ])
        .await;
    add.assert_redirect_to("/cart");
    let fake = mail::fake();
    app.post("/checkout")
        .with_cookies_from(&add)
        .form(checkout_form("taylor@example.com"))
        .await
        .assert_redirect_contains("/checkout/thanks?order=RS-");

    let booking = Booking::query().first().await.unwrap().unwrap();
    assert_eq!(booking.status, "reserved");
    assert_eq!(booking.quantity, 2);
    assert_eq!(
        app::extensions::slot_remaining(product.id, &date, "10:00").await,
        Some(0)
    );

    // Payment confirms; the reminder job emails tomorrow's booking once.
    let order = Order::query().first().await.unwrap().unwrap();
    app::orders::mark_order_paid(order.id, None).await.unwrap();
    let booking = Booking::find(booking.id).await.unwrap().unwrap();
    assert_eq!(booking.status, "confirmed");

    let sent = app::extensions::send_booking_reminders().await.unwrap();
    assert_eq!(sent, 1);
    fake.assert_sent_to::<app::mail::ExtensionEmail>("taylor@example.com");
    assert_eq!(app::extensions::send_booking_reminders().await.unwrap(), 0);

    // Account list shows it; cancelling releases the seats.
    let customer = make_user("customer").await;
    User::query()
        .filter(User::id.eq(customer.id))
        .update()
        .email("taylor@example.com".to_string())
        .await
        .unwrap();
    let customer = User::find(customer.id).await.unwrap().unwrap();
    app.get("/account/bookings")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/account/wallet?tab=bookings");
    app.get("/account/wallet?tab=bookings")
        .acting_as(&customer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Account/Wallet");
    app.post(format!("/account/bookings/{}/cancel", booking.id))
        .acting_as(&customer)
        .await
        .assert_redirect_to("/account/wallet?tab=bookings");
    assert_eq!(
        app::extensions::slot_remaining(product.id, &date, "10:00").await,
        Some(2)
    );
}

#[laravel::test]
async fn booking_last_seat_cannot_be_double_booked(app: Application) {
    seed_category().await;
    let product = make_booking_product("tiny-workshop", 1).await;
    let date = tomorrow();

    // Two separate carts both hold the last seat.
    let mut adds = Vec::new();
    for _ in 0..2 {
        let add = app
            .post("/cart")
            .form([
                ("product_id", product.id.to_string()),
                ("quantity", "1".to_string()),
                ("booking_date", date.clone()),
                ("booking_start_time", "10:00".to_string()),
            ])
            .await;
        add.assert_redirect_to("/cart");
        adds.push(add);
    }

    let _fake = mail::fake();
    app.post("/checkout")
        .with_cookies_from(&adds[0])
        .form(checkout_form("first@example.com"))
        .await
        .assert_redirect_contains("/checkout/thanks?order=RS-");
    // The second checkout finds the slot full and is sent back to cart.
    app.post("/checkout")
        .with_cookies_from(&adds[1])
        .form(checkout_form("second@example.com"))
        .await
        .assert_redirect_to("/cart");

    assert_eq!(Booking::query().count().await.unwrap(), 1);
    assert_eq!(Order::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn subscription_checkout_trial_discount_and_account_actions(app: Application) {
    seed_category().await;
    let customer = make_user("customer").await;
    let product = make_product("notebooks", "simple", 10_000, 50).await;
    let plan = create!(SubscriptionPlan {
        product_id: product.id,
        name: "Monthly".to_string(),
        interval_unit: "month".to_string(),
        interval_count: 1_i64,
        trial_days: 14_i64,
        discount_basis_points: 1000_i64,
        is_active: true,
        position: 0_i64,
    })
    .await
    .unwrap();

    // Guests cannot start a subscription.
    app.post("/cart")
        .form([
            ("product_id", product.id.to_string()),
            ("quantity", "1".to_string()),
            ("subscription_plan_id", plan.id.to_string()),
        ])
        .await
        .assert_redirect_to("/login");

    let add = app
        .post("/cart")
        .acting_as(&customer)
        .form([
            ("product_id", product.id.to_string()),
            ("quantity", "1".to_string()),
            ("subscription_plan_id", plan.id.to_string()),
        ])
        .await;
    add.assert_redirect_to("/cart");
    let _fake = mail::fake();
    app.post("/checkout")
        .acting_as(&customer)
        .with_cookies_from(&add)
        .form(checkout_form(&customer.email))
        .await
        .assert_redirect_contains("/checkout/thanks?order=RS-");

    // Trial: initial order is free; subscription stores the discounted
    // renewal price (10% off 100.00 = 90.00).
    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.total_cents, 0);
    let subscription = Subscription::query().first().await.unwrap().unwrap();
    assert_eq!(subscription.status, "trialing");
    assert_eq!(subscription.unit_price_cents, 9000);
    assert!(subscription.trial_ends_at.is_some());
    assert_eq!(subscription.payment_method_code.as_deref(), Some("bank_transfer"));

    // Pause, resume, skip, cancel from the account.
    for (action, status, skip) in [
        ("pause", "paused", false),
        ("resume", "active", false),
        ("skip", "active", true),
        ("cancel", "cancelled", true),
    ] {
        app.post(format!("/account/subscriptions/{}", subscription.id))
            .acting_as(&customer)
            .form([("action", action)])
            .await
            .assert_redirect_to("/account/wallet?tab=subscriptions");
        let updated = Subscription::find(subscription.id).await.unwrap().unwrap();
        assert_eq!(updated.status, status, "after {action}");
        assert_eq!(updated.skip_next, skip, "after {action}");
    }
}

#[laravel::test]
async fn subscription_renewal_skip_and_dunning(_app: Application) {
    seed_category().await;
    let customer = make_user("customer").await;
    let product = make_product("coffee", "simple", 6000, 50).await;
    let plan = create!(SubscriptionPlan {
        product_id: product.id,
        name: "Weekly".to_string(),
        interval_unit: "week".to_string(),
        interval_count: 1_i64,
        trial_days: 0_i64,
        discount_basis_points: 0_i64,
        is_active: true,
        position: 0_i64,
    })
    .await
    .unwrap();
    let past = laravel::now().minus(1.days()).timestamp();
    let make_subscription = |method: &str, skip: bool| {
        let customer_id = customer.id;
        let email = customer.email.clone();
        let method = method.to_string();
        async move {
            create!(Subscription {
                user_id: customer_id,
                product_id: product.id,
                plan_id: plan.id,
                variant_id: None::<i64>,
                quantity: 1_i64,
                status: "active".to_string(),
                unit_price_cents: 6000_i64,
                currency: "USD".to_string(),
                payment_method_code: Some(method),
                customer_name: "Demo".to_string(),
                customer_email: email,
                shipping_address: Some("1 Main St".to_string()),
                current_period_start: Some(past),
                current_period_end: Some(past),
                next_billing_at: Some(past),
                trial_ends_at: None,
                cancelled_at: None,
                skip_next: skip,
                failed_attempts: 0_i64,
                initial_order_id: None::<i64>,
                last_order_id: None::<i64>,
            })
            .await
            .unwrap()
        }
    };
    let offline = make_subscription("bank_transfer", false).await;
    let skipping = make_subscription("bank_transfer", true).await;
    let card = make_subscription("stripe", false).await;

    let fake = mail::fake();
    let processed = app::extensions::process_due_subscriptions().await.unwrap();
    assert_eq!(processed, 3);

    // Offline renewal: order + invoice created, period advanced.
    let offline = Subscription::find(offline.id).await.unwrap().unwrap();
    assert_eq!(offline.status, "active");
    let renewal_order_id = offline.last_order_id.expect("renewal order");
    let renewal = Order::find(renewal_order_id).await.unwrap().unwrap();
    assert_eq!(renewal.total_cents, 6000);
    assert_eq!(renewal.payment_status, "unpaid");
    assert!(
        Invoice::query()
            .filter(Invoice::order_id.eq(renewal.id))
            .exists()
            .await
            .unwrap()
    );

    // Skip: no order, flag cleared, billing advanced.
    let skipping = Subscription::find(skipping.id).await.unwrap().unwrap();
    assert!(!skipping.skip_next);
    assert!(skipping.last_order_id.is_none());
    assert!(skipping.next_billing_at.unwrap() > laravel::now().timestamp());

    // Card without a saved payment method: past due + dunning email.
    let card = Subscription::find(card.id).await.unwrap().unwrap();
    assert_eq!(card.status, "past_due");
    assert_eq!(card.failed_attempts, 1);
    fake.assert_sent_times::<app::mail::ExtensionEmail>(2);
}

#[laravel::test]
async fn gift_card_purchase_issue_delivery_and_partial_redemption(app: Application) {
    seed_category().await;
    let gift_product = make_product("gift-card", "gift_card", 5000, 0).await;
    let widget = make_product("widget", "simple", 8000, 10).await;

    let add = app
        .post("/cart")
        .form([
            ("product_id", gift_product.id.to_string()),
            ("quantity", "1".to_string()),
            ("gift_card_amount_cents", "5000".to_string()),
            ("gift_recipient_email", "friend@example.com".to_string()),
            ("gift_recipient_name", "Friend".to_string()),
            ("gift_message", "Happy birthday".to_string()),
        ])
        .await;
    add.assert_redirect_to("/cart");
    let fake = mail::fake();
    app.post("/checkout")
        .with_cookies_from(&add)
        .form(checkout_form("buyer@example.com"))
        .await
        .assert_redirect_contains("/checkout/thanks?order=RS-");

    // Not issued until paid.
    assert_eq!(GiftCard::query().count().await.unwrap(), 0);
    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.total_cents, 5000);
    app::orders::mark_order_paid(order.id, None).await.unwrap();

    let card = GiftCard::query().first().await.unwrap().unwrap();
    assert_eq!(card.balance_cents, 5000);
    assert_eq!(card.recipient_email.as_deref(), Some("friend@example.com"));
    assert!(card.delivered_at.is_some());
    fake.assert_sent_to::<app::mail::ExtensionEmail>("friend@example.com");
    // Issuance is idempotent.
    app::orders::mark_order_paid(order.id, None).await.unwrap();
    assert_eq!(GiftCard::query().count().await.unwrap(), 1);

    // Partial redemption: 50.00 card against an 80.00 widget + shipping.
    let add = app
        .post("/cart")
        .form([("product_id", widget.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let applied = app
        .post("/checkout/gift-card")
        .with_cookies_from(&add)
        .form([("code", card.code.clone())])
        .await;
    applied.assert_redirect_to("/checkout");
    app.post("/checkout")
        .with_cookies_from(&applied)
        .form(checkout_form("friend@example.com"))
        .await
        .assert_redirect_contains("/checkout/thanks?order=RS-");

    let orders = Order::query().order_by(Order::id.desc()).get().await.unwrap();
    let redeem_order = &orders[0];
    assert_eq!(redeem_order.gift_card_cents, 5000);
    assert_eq!(redeem_order.gift_card_code.as_deref(), Some(card.code.as_str()));
    assert_eq!(redeem_order.total_cents, 8000 - 5000); // free shipping over threshold
    let card = GiftCard::find(card.id).await.unwrap().unwrap();
    assert_eq!(card.balance_cents, 0);
    assert_eq!(card.status, "depleted");
    let ledger = GiftCardTransaction::query()
        .filter(GiftCardTransaction::gift_card_id.eq(card.id))
        .order_by(GiftCardTransaction::id.asc())
        .get()
        .await
        .unwrap();
    assert_eq!(ledger.len(), 2);
    assert_eq!(ledger[0].kind, "issue");
    assert_eq!(ledger[1].kind, "redeem");
    assert_eq!(ledger[1].amount_cents, -5000);

    // Cancelling the redemption order restores the balance once.
    app::orders::release_order_reservation(redeem_order.id, "cancelled", "failed")
        .await
        .unwrap();
    let card = GiftCard::find(card.id).await.unwrap().unwrap();
    assert_eq!(card.balance_cents, 5000);
    assert_eq!(card.status, "active");
}

#[laravel::test]
async fn gift_card_full_redemption_scheduled_delivery_and_expiry(app: Application) {
    seed_category().await;
    let widget = make_product("small-widget", "simple", 3000, 10).await;
    let card = app::extensions::issue_gift_card(app::extensions::NewGiftCard {
        amount_cents: 10_000,
        currency: "USD".to_string(),
        purchaser_user_id: None,
        recipient_email: Some("later@example.com".to_string()),
        recipient_name: None,
        message: None,
        deliver_at: Some(laravel::now().plus(2.days()).timestamp()),
        expires_at: Some(app::extensions::add_interval(laravel::now().timestamp(), "year", 1)),
        order_id: None,
        order_item_id: None,
        created_by_admin: true,
        code: Some("GIFT-TEST-FULL-0001".to_string()),
    })
    .await
    .unwrap();

    // Scheduled delivery does not go out early.
    let fake = mail::fake();
    assert_eq!(app::extensions::deliver_due_gift_cards().await.unwrap(), 0);
    GiftCard::query()
        .filter(GiftCard::id.eq(card.id))
        .update()
        .deliver_at(Some(laravel::now().minus(1.days()).timestamp()))
        .await
        .unwrap();
    assert_eq!(app::extensions::deliver_due_gift_cards().await.unwrap(), 1);
    fake.assert_sent_to::<app::mail::ExtensionEmail>("later@example.com");

    // Full redemption makes the order free (30.00 + 9.99 shipping).
    let add = app
        .post("/cart")
        .form([("product_id", widget.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let mut form = checkout_form("later@example.com");
    form.push(("gift_card_code", card.code.clone()));
    app.post("/checkout")
        .with_cookies_from(&add)
        .form(form)
        .await
        .assert_redirect_contains("/checkout/thanks?order=RS-");
    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.gift_card_cents, 3999);
    assert_eq!(order.total_cents, 0);
    assert_eq!(order.payment_status, "paid");
    let card = GiftCard::find(card.id).await.unwrap().unwrap();
    assert_eq!(card.balance_cents, 10_000 - 3999);

    // Expired and void cards are refused at checkout.
    let expired = app::extensions::issue_gift_card(app::extensions::NewGiftCard {
        amount_cents: 5000,
        currency: "USD".to_string(),
        purchaser_user_id: None,
        recipient_email: None,
        recipient_name: None,
        message: None,
        deliver_at: None,
        expires_at: Some(laravel::now().minus(1.days()).timestamp()),
        order_id: None,
        order_item_id: None,
        created_by_admin: true,
        code: Some("GIFT-TEST-EXPIRED-1".to_string()),
    })
    .await
    .unwrap();
    assert!(!expired.is_redeemable());
    let add = app
        .post("/cart")
        .form([("product_id", widget.id.to_string()), ("quantity", "1".to_string())])
        .await;
    app.post("/checkout/gift-card")
        .with_cookies_from(&add)
        .form([("code", expired.code.clone())])
        .await
        .assert_redirect_to("/checkout");
    app.get("/checkout")
        .with_cookies_from(&add)
        .await
        .assert_inertia()
        .equals("giftCardCents", 0);
}

#[laravel::test]
async fn admin_extensions_manage_and_guard(app: Application) {
    seed_category().await;
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let booking_product = make_booking_product("admin-workshop", 5).await;
    let product = make_product("admin-widget", "simple", 5000, 10).await;

    // Non-admins are refused everywhere in extensions admin.
    for path in [
        "/admin/extensions/bookings",
        "/admin/extensions/subscriptions",
        "/admin/extensions/gift-cards",
    ] {
        app.get(path).acting_as(&customer).await.assert_forbidden();
    }
    for path in ["/admin/bookings", "/admin/subscriptions", "/admin/gift-cards"] {
        app.get(path).acting_as(&admin).await.assert_ok();
    }

    app.post("/admin/extensions/schedules")
        .acting_as(&admin)
        .form([
            ("product_id", booking_product.id.to_string()),
            ("weekday", "6".to_string()),
            ("start_time", "09:00".to_string()),
            ("end_time", "13:00".to_string()),
            ("slot_duration_minutes", "60".to_string()),
            ("capacity", "4".to_string()),
        ])
        .await
        .assert_redirect_to("/admin/bookings?tab=schedules");
    app.post("/admin/extensions/blackouts")
        .acting_as(&admin)
        .form([
            ("product_id", booking_product.id.to_string()),
            ("date", tomorrow()),
            ("reason", "Holiday".to_string()),
        ])
        .await
        .assert_redirect_to("/admin/bookings?tab=schedules");
    assert_eq!(BookingBlackout::query().count().await.unwrap(), 1);

    app.post("/admin/extensions/plans")
        .acting_as(&admin)
        .form([
            ("product_id", product.id.to_string()),
            ("name", "Monthly".to_string()),
            ("interval_unit", "month".to_string()),
            ("interval_count", "1".to_string()),
            ("trial_days", "7".to_string()),
            ("discount_percent", "15".to_string()),
        ])
        .await
        .assert_redirect_to("/admin/subscriptions?tab=plans");
    let plan = SubscriptionPlan::query().first().await.unwrap().unwrap();
    assert_eq!(plan.discount_basis_points, 1500);
    assert_eq!(plan.trial_days, 7);

    // Admin issue / adjust / void with ledger rows.
    let _fake = mail::fake();
    app.post("/admin/extensions/gift-cards")
        .acting_as(&admin)
        .form([
            ("amount_cents", "2500".to_string()),
            ("recipient_email", "vip@example.com".to_string()),
        ])
        .await
        .assert_redirect_to("/admin/gift-cards");
    let card = GiftCard::query().first().await.unwrap().unwrap();
    assert!(card.created_by_admin);
    assert_eq!(card.balance_cents, 2500);

    app.post(format!("/admin/extensions/gift-cards/{}", card.id))
        .acting_as(&admin)
        .form([("action", "adjust"), ("amount_cents", "500")])
        .await
        .assert_redirect_to("/admin/gift-cards");
    let card = GiftCard::find(card.id).await.unwrap().unwrap();
    assert_eq!(card.balance_cents, 3000);

    app.post(format!("/admin/extensions/gift-cards/{}", card.id))
        .acting_as(&admin)
        .form([("action", "void")])
        .await
        .assert_redirect_to("/admin/gift-cards");
    let card = GiftCard::find(card.id).await.unwrap().unwrap();
    assert_eq!(card.status, "void");
    assert_eq!(card.balance_cents, 0);
    let kinds: Vec<String> = GiftCardTransaction::query()
        .filter(GiftCardTransaction::gift_card_id.eq(card.id))
        .order_by(GiftCardTransaction::id.asc())
        .get()
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.kind)
        .collect();
    assert_eq!(kinds, vec!["issue", "adjust", "void"]);
}

#[laravel::test]
async fn product_page_shows_slots_and_plans(app: Application) {
    seed_category().await;
    let booking_product = make_booking_product("page-workshop", 3).await;
    let product = make_product("page-widget", "simple", 5000, 10).await;
    create!(SubscriptionPlan {
        product_id: product.id,
        name: "Monthly".to_string(),
        interval_unit: "month".to_string(),
        interval_count: 1_i64,
        trial_days: 0_i64,
        discount_basis_points: 2000_i64,
        is_active: true,
        position: 0_i64,
    })
    .await
    .unwrap();

    app.get(format!("/products/{}", booking_product.slug))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Products/Show")
        .has("bookingSlots")
        .equals("bookingSlots.0.capacity", 3);
    app.get(format!("/products/{}", product.slug))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Products/Show")
        .equals("subscriptionPlans.0.name", "Monthly")
        .equals("subscriptionPlans.0.price_cents", 4000);
}
