//! Phase 6b: loyalty/rewards + B2B (companies, approval, quotes,
//! tier pricing, credit terms).

use app::models::{
    Category, Company, CompanyMember, Coupon, CustomerGroup, Invoice, LoyaltyTransaction, Order, OrderItem, Product,
    Quote, StoreSetting, TierPrice, User,
};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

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

fn checkout_form(email: &str, payment_method: &str) -> Vec<(&'static str, String)> {
    vec![
        ("name", "Taylor".to_string()),
        ("email", email.to_string()),
        ("use_saved_address", "0".to_string()),
        ("line1", "1 Main St".to_string()),
        ("city", "Austin".to_string()),
        ("postal_code", "78701".to_string()),
        ("country", "US".to_string()),
        ("payment_method", payment_method.to_string()),
    ]
}

async fn buy(
    app: &Application,
    user: &User,
    product: &Product,
    quantity: i64,
    extra: Vec<(&'static str, String)>,
) -> Order {
    let add = app
        .post("/cart")
        .acting_as(user)
        .form([
            ("product_id", product.id.to_string()),
            ("quantity", quantity.to_string()),
        ])
        .await;
    add.assert_redirect_contains("/products/");
    let mut form = checkout_form(&user.email, "bank_transfer");
    form.extend(extra);
    app.post("/checkout")
        .acting_as(user)
        .with_cookies_from(&add)
        .form(form)
        .await
        .assert_redirect_contains("/checkout/thanks?order=RS-");
    Order::query()
        .order_by(Order::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap()
}

async fn make_company(
    credit_limit_cents: i64,
    approval_threshold_cents: Option<i64>,
    members: &[(&User, &str)],
) -> Company {
    let company = create!(Company {
        name: "Acme Trading".to_string(),
        code: format!("CO-{}", laravel::str::random(6).to_uppercase()),
        tax_id: Some("TAX-1".to_string()),
        email: Some("accounts@acme.example".to_string()),
        phone: None::<String>,
        billing_address: None::<String>,
        shipping_address: None::<String>,
        credit_limit_cents,
        payment_terms_days: 30_i64,
        approval_threshold_cents,
        customer_group_id: None::<i64>,
        is_active: true,
    })
    .await
    .unwrap();
    for (user, role) in members {
        create!(CompanyMember {
            company_id: company.id,
            user_id: user.id,
            role: role.to_string(),
            is_active: true,
        })
        .await
        .unwrap();
    }
    company
}

#[laravel::test]
async fn loyalty_earn_multiplier_redeem_caps_and_stacking(app: Application) {
    seed_category().await;
    let _fake = mail::fake();
    // 2x earn group.
    let group = create!(CustomerGroup {
        name: "Gold".to_string(),
        code: "gold".to_string(),
        description: None::<String>,
        is_default: false,
        position: 1_i64,
        loyalty_multiplier_bp: 20_000_i64,
    })
    .await
    .unwrap();
    let customer = make_user("customer").await;
    User::query()
        .filter(User::id.eq(customer.id))
        .update()
        .customer_group_id(Some(group.id))
        .await
        .unwrap();
    let customer = User::find(customer.id).await.unwrap().unwrap();
    let product = make_product("course", "virtual", 10_000, 0).await;

    // Earn: $100 at 1pt/$1 with 2x multiplier = 200 points on payment.
    let order = buy(&app, &customer, &product, 1, vec![]).await;
    assert_eq!(app::b2b::points_balance(customer.id).await, 0);
    app::orders::mark_order_paid(order.id, None).await.unwrap();
    assert_eq!(app::b2b::points_balance(customer.id).await, 200);
    // Idempotent: paying again does not double-earn.
    app::orders::mark_order_paid(order.id, None).await.unwrap();
    assert_eq!(app::b2b::points_balance(customer.id).await, 200);

    // Below the 100-point minimum: refused, no order placed.
    let add = app
        .post("/cart")
        .acting_as(&customer)
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let mut form = checkout_form(&customer.email, "bank_transfer");
    form.push(("loyalty_points", "50".to_string()));
    app.post("/checkout")
        .acting_as(&customer)
        .with_cookies_from(&add)
        .form(form)
        .await
        .assert_redirect_to("/cart");
    assert_eq!(Order::query().count().await.unwrap(), 1);

    // Coupon stacks before points: 10% coupon on $100 = $90 base;
    // redeeming 200 points = $2.00 off after the coupon.
    create!(Coupon {
        code: "SAVE10".to_string(),
        kind: "percent".to_string(),
        value: 10_i64,
        min_order_cents: 0_i64,
        usage_limit: None::<i64>,
        used_count: 0_i64,
        is_active: true,
        starts_at: None,
        ends_at: None,
    })
    .await
    .unwrap();
    let applied = app
        .post("/cart/coupon")
        .acting_as(&customer)
        .with_cookies_from(&add)
        .form([("code", "SAVE10".to_string())])
        .await;
    let mut form = checkout_form(&customer.email, "bank_transfer");
    form.push(("loyalty_points", "200".to_string()));
    app.post("/checkout")
        .acting_as(&customer)
        .with_cookies_from(&applied)
        .form(form)
        .await
        .assert_redirect_contains("/checkout/thanks?order=RS-");
    let order2 = Order::query()
        .order_by(Order::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(order2.discount_cents, 1_000);
    assert_eq!(order2.loyalty_points_redeemed, 200);
    assert_eq!(order2.loyalty_cents, 200);
    assert_eq!(order2.total_cents, 10_000 - 1_000 - 200);
    assert_eq!(app::b2b::points_balance(customer.id).await, 0);

    // Percent cap: 50% of the discounted subtotal.
    let settings = app::b2b::loyalty_settings().await;
    let (points, cents) = app::b2b::redeemable(&settings, 100_000, 100_000, 10_000);
    assert_eq!((points, cents), (5_000, 5_000));

    // Account page renders balance + history.
    app.get("/account/loyalty")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/account/wallet?tab=loyalty");
    app.get("/account/wallet?tab=loyalty")
        .acting_as(&customer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Account/Wallet");
}

#[laravel::test]
async fn loyalty_refund_reverses_earn_and_restores_redeem(app: Application) {
    seed_category().await;
    let _fake = mail::fake();
    let customer = make_user("customer").await;
    let product = make_product("ebook", "virtual", 10_000, 0).await;
    app::b2b::adjust_points(customer.id, 300, Some("seed".to_string()))
        .await
        .unwrap();

    // Redeem 200 of 300, pay, earn 98 (base $98 at 1pt/$1).
    let order = buy(
        &app,
        &customer,
        &product,
        1,
        vec![("loyalty_points", "200".to_string())],
    )
    .await;
    assert_eq!(order.total_cents, 9_800);
    app::orders::mark_order_paid(order.id, None).await.unwrap();
    assert_eq!(app::b2b::points_balance(customer.id).await, 100 + 98);

    // Full refund: earn reversed, redeem restored.
    let item = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    let order = Order::find(order.id).await.unwrap().unwrap();
    app::sales::create_refund(
        &order,
        None,
        app::sales::NewRefund {
            items: vec![app::sales::ItemQuantity {
                order_item_id: item.id,
                quantity: 1,
            }],
            shipping_cents: 0,
            tax_cents: 0,
            reason: Some("changed mind".to_string()),
            restock: false,
            inventory_source_id: None,
            return_request_id: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(app::b2b::points_balance(customer.id).await, 300);
    let kinds: Vec<String> = LoyaltyTransaction::query()
        .filter(LoyaltyTransaction::user_id.eq(customer.id))
        .order_by(LoyaltyTransaction::id.asc())
        .get()
        .await
        .unwrap()
        .iter()
        .map(|row| row.kind.clone())
        .collect();
    assert_eq!(kinds, vec!["adjust", "redeem", "earn", "reverse", "restore"]);
}

#[laravel::test]
async fn loyalty_cancel_restores_points_and_expiry_lapses_lots(app: Application) {
    seed_category().await;
    let fake = mail::fake();
    let customer = make_user("customer").await;
    let product = make_product("guide", "virtual", 10_000, 0).await;
    app::b2b::adjust_points(customer.id, 200, None).await.unwrap();

    // Unpaid order cancelled through reservation release restores points.
    let order = buy(
        &app,
        &customer,
        &product,
        1,
        vec![("loyalty_points", "200".to_string())],
    )
    .await;
    assert_eq!(app::b2b::points_balance(customer.id).await, 0);
    app::orders::release_order_reservation(order.id, "cancelled", "failed")
        .await
        .unwrap();
    assert_eq!(app::b2b::points_balance(customer.id).await, 200);
    // Once only.
    app::orders::release_order_reservation(order.id, "cancelled", "failed")
        .await
        .unwrap();
    assert_eq!(app::b2b::points_balance(customer.id).await, 200);

    // Expiry warning inside 7 days, then lapse after the date passes.
    let lot = LoyaltyTransaction::query()
        .filter(LoyaltyTransaction::user_id.eq(customer.id) & LoyaltyTransaction::remaining_points.gt(0))
        .first()
        .await
        .unwrap()
        .unwrap();
    LoyaltyTransaction::query()
        .filter(LoyaltyTransaction::id.eq(lot.id))
        .update()
        .expires_at(Some(app::b2b::days_from_now(3)))
        .await
        .unwrap();
    let (warned, expired) = app::b2b::expire_loyalty_points().await.unwrap();
    assert_eq!((warned, expired), (1, 0));
    fake.assert_sent_to::<app::mail::ExtensionEmail>(&customer.email);
    // Warning is once per lot.
    let (warned, _) = app::b2b::expire_loyalty_points().await.unwrap();
    assert_eq!(warned, 0);

    LoyaltyTransaction::query()
        .filter(LoyaltyTransaction::id.eq(lot.id))
        .update()
        .expires_at(Some(app::b2b::days_ago(1)))
        .await
        .unwrap();
    let (_, expired) = app::b2b::expire_loyalty_points().await.unwrap();
    assert_eq!(expired, 200);
    assert_eq!(app::b2b::points_balance(customer.id).await, 0);
}

#[laravel::test]
async fn admin_loyalty_settings_adjust_and_guard(app: Application) {
    seed_category().await;
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;

    app.get("/admin/extensions/loyalty")
        .acting_as(&customer)
        .await
        .assert_forbidden();
    app.get("/admin/loyalty")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Extensions/Loyalty");

    app.post("/admin/extensions/loyalty/settings")
        .acting_as(&admin)
        .form([
            ("enabled", "1".to_string()),
            ("earn_points_per_100_cents", "2".to_string()),
            ("point_value_cents", "1".to_string()),
            ("min_redeem_points", "50".to_string()),
            ("max_redeem_percent", "25".to_string()),
            ("expiry_days", "180".to_string()),
        ])
        .await
        .assert_redirect_to("/admin/loyalty?tab=settings");
    let settings = app::b2b::loyalty_settings().await;
    assert_eq!(settings.earn_points_per_100_cents, 2);
    assert_eq!(settings.max_redeem_percent, 25);
    assert_eq!(StoreSetting::get_i64("loyalty_expiry_days", 0).await, 180);

    app.post("/admin/extensions/loyalty/adjust")
        .acting_as(&admin)
        .form([
            ("email", customer.email.clone()),
            ("points", "150".to_string()),
            ("note", "goodwill".to_string()),
        ])
        .await
        .assert_redirect_to("/admin/loyalty?tab=balances");
    assert_eq!(app::b2b::points_balance(customer.id).await, 150);
}

#[laravel::test]
async fn company_approval_workflow_blocks_payment_until_decided(app: Application) {
    seed_category().await;
    let _fake = mail::fake();
    let buyer = make_user("customer").await;
    let approver = make_user("customer").await;
    let company = make_company(0, Some(5_000), &[(&buyer, "buyer"), (&approver, "approver")]).await;
    let product = make_product("laptop", "virtual", 10_000, 0).await;

    // Over the $50 threshold: order waits for approval, PO recorded.
    let order = buy(
        &app,
        &buyer,
        &product,
        1,
        vec![("purchase_order_number", "PO-42".to_string())],
    )
    .await;
    assert_eq!(order.company_id, Some(company.id));
    assert_eq!(order.purchase_order_number.as_deref(), Some("PO-42"));
    assert_eq!(order.approval_status, "pending");
    assert_eq!(order.status, "pending_approval");

    // Payment cannot land before approval.
    let paid = app::orders::mark_order_paid(order.id, None).await.unwrap().unwrap();
    assert_eq!(paid.payment_status, "unpaid");

    // Buyer cannot approve (no approver role).
    app.post(format!("/account/company/orders/{}/approval", order.id))
        .acting_as(&buyer)
        .form([("action", "approve".to_string())])
        .await
        .assert_forbidden();

    // Approver approves; order becomes payable.
    app.post(format!("/account/company/orders/{}/approval", order.id))
        .acting_as(&approver)
        .form([("action", "approve".to_string())])
        .await
        .assert_redirect_to("/account/business?tab=team");
    let order = Order::find(order.id).await.unwrap().unwrap();
    assert_eq!(order.approval_status, "approved");
    assert_eq!(order.approved_by, Some(approver.id));
    assert_eq!(order.status, "pending");
    app::orders::mark_order_paid(order.id, None).await.unwrap();
    assert_eq!(Order::find(order.id).await.unwrap().unwrap().payment_status, "paid");

    // Rejection cancels and releases.
    let order2 = buy(&app, &buyer, &product, 1, vec![]).await;
    assert_eq!(order2.approval_status, "pending");
    app.post(format!("/account/company/orders/{}/approval", order2.id))
        .acting_as(&approver)
        .form([("action", "reject".to_string())])
        .await
        .assert_redirect_to("/account/business?tab=team");
    let order2 = Order::find(order2.id).await.unwrap().unwrap();
    assert_eq!(order2.approval_status, "rejected");
    assert_eq!(order2.status, "cancelled");

    // Under threshold: no approval needed.
    let cheap = make_product("cable", "virtual", 1_000, 0).await;
    let order3 = buy(&app, &buyer, &cheap, 1, vec![]).await;
    assert_eq!(order3.approval_status, "not_required");
    assert_eq!(order3.status, "pending");
}

#[laravel::test]
async fn company_credit_limit_terms_invoice_and_overdue(app: Application) {
    seed_category().await;
    let fake = mail::fake();
    let buyer = make_user("customer").await;
    let company = make_company(20_000, None, &[(&buyer, "buyer")]).await;
    let product = make_product("server", "virtual", 10_000, 0).await;

    // Credit checkout: processing + unpaid, due in 30 days, invoiced.
    let add = app
        .post("/cart")
        .acting_as(&buyer)
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let mut form = checkout_form(&buyer.email, "company_credit");
    form.push(("purchase_order_number", "PO-7".to_string()));
    app.post("/checkout")
        .acting_as(&buyer)
        .with_cookies_from(&add)
        .form(form)
        .await
        .assert_redirect_contains("/checkout/thanks?order=RS-");
    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.status, "processing");
    assert_eq!(order.payment_status, "unpaid");
    assert_eq!(order.payment_terms_days, Some(30));
    let due = order.payment_due_at.unwrap();
    let expected = app::b2b::days_from_now(30);
    assert!((due.as_second() - expected.as_second()).abs() < 120);
    assert_eq!(
        Invoice::query()
            .filter(Invoice::order_id.eq(order.id))
            .count()
            .await
            .unwrap(),
        1
    );
    assert_eq!(app::b2b::credit_outstanding_cents(company.id).await, 10_000);
    assert_eq!(app::b2b::credit_available_cents(&company).await, 10_000);

    // Over the remaining credit: refused, no second order.
    let add = app
        .post("/cart")
        .acting_as(&buyer)
        .form([("product_id", product.id.to_string()), ("quantity", "2".to_string())])
        .await;
    app.post("/checkout")
        .acting_as(&buyer)
        .with_cookies_from(&add)
        .form(checkout_form(&buyer.email, "company_credit"))
        .await
        .assert_redirect_to("/cart");
    assert_eq!(Order::query().count().await.unwrap(), 1);

    // Guests/non-company customers never see company credit.
    let outsider = make_user("customer").await;
    let methods = app::http::handlers::checkout::available_payment_methods(Some(&outsider)).await;
    assert!(methods.iter().all(|method| method.kind != "company_credit"));
    let methods = app::http::handlers::checkout::available_payment_methods(Some(&buyer)).await;
    assert!(methods.iter().any(|method| method.kind == "company_credit"));

    // Due-soon reminder, then overdue flag + reminder, each once.
    Order::query()
        .filter(Order::id.eq(order.id))
        .update()
        .payment_due_at(Some(app::b2b::days_from_now(2)))
        .await
        .unwrap();
    assert_eq!(app::b2b::send_credit_reminders().await.unwrap(), 1);
    assert_eq!(app::b2b::send_credit_reminders().await.unwrap(), 0);
    Order::query()
        .filter(Order::id.eq(order.id))
        .update()
        .payment_due_at(Some(app::b2b::days_ago(1)))
        .await
        .unwrap();
    let order = Order::find(order.id).await.unwrap().unwrap();
    assert!(app::b2b::is_overdue(&order));
    assert_eq!(app::b2b::send_credit_reminders().await.unwrap(), 1);
    fake.assert_sent_to::<app::mail::ExtensionEmail>("accounts@acme.example");

    // Paying clears the outstanding credit.
    app::orders::mark_order_paid(order.id, None).await.unwrap();
    assert_eq!(app::b2b::credit_outstanding_cents(company.id).await, 0);
}

#[laravel::test]
async fn quote_request_admin_pricing_and_accept_on_credit(app: Application) {
    seed_category().await;
    let _fake = mail::fake();
    let admin = make_user("admin").await;
    let buyer = make_user("customer").await;
    let company = make_company(100_000, None, &[(&buyer, "buyer")]).await;
    let product = make_product("chair", "simple", 10_000, 50).await;

    // Request from the cart.
    let add = app
        .post("/cart")
        .acting_as(&buyer)
        .form([("product_id", product.id.to_string()), ("quantity", "10".to_string())])
        .await;
    app.post("/account/quotes")
        .acting_as(&buyer)
        .with_cookies_from(&add)
        .form([("message", "Best bulk price?".to_string())])
        .await
        .assert_redirect_to("/account/business?tab=quotes");
    let quote = Quote::query().first().await.unwrap().unwrap();
    assert_eq!(quote.status, "requested");
    assert_eq!(quote.company_id, Some(company.id));
    assert_eq!(quote.subtotal_cents, 100_000);
    let item = app::b2b::quote_items(quote.id).await.remove(0);

    // Admin prices it at $80/unit + $20 shipping, valid 14 days.
    app.post(format!("/admin/extensions/quotes/{}", quote.id))
        .acting_as(&admin)
        .form([
            ("action", "quote".to_string()),
            ("item_ids[]", item.id.to_string()),
            ("unit_prices_cents[]", "8000".to_string()),
            ("shipping_cents", "2000".to_string()),
            ("valid_days", "14".to_string()),
            ("admin_note", "Bulk pricing applied.".to_string()),
        ])
        .await
        .assert_redirect_to("/admin/quotes");
    let quote = Quote::find(quote.id).await.unwrap().unwrap();
    assert_eq!(quote.status, "quoted");
    assert_eq!(quote.total_cents, 82_000);
    assert!(quote.valid_until.is_some());

    // Accept on company credit with a PO number.
    app.post(format!("/account/quotes/{}/accept", quote.id))
        .acting_as(&buyer)
        .form([
            ("use_credit", "1".to_string()),
            ("purchase_order_number", "PO-99".to_string()),
        ])
        .await
        .assert_redirect_contains("/account/orders/");
    let quote = Quote::find(quote.id).await.unwrap().unwrap();
    assert_eq!(quote.status, "converted");
    let order = Order::find(quote.order_id.unwrap()).await.unwrap().unwrap();
    assert_eq!(order.total_cents, 82_000);
    assert_eq!(order.payment_method_code.as_deref(), Some("company_credit"));
    assert_eq!(order.purchase_order_number.as_deref(), Some("PO-99"));
    assert_eq!(order.quote_id, Some(quote.id));
    let order_item = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(order_item.unit_price_cents, 8_000);
    assert_eq!(order_item.original_unit_price_cents, Some(10_000));
    assert_eq!(app::b2b::credit_outstanding_cents(company.id).await, 82_000);

    // Expired quotes cannot be accepted; scheduler marks them expired.
    app.post("/account/quotes")
        .acting_as(&buyer)
        .form([("product_id", product.id.to_string()), ("quantity", "2".to_string())])
        .await
        .assert_redirect_to("/account/business?tab=quotes");
    let quote2 = Quote::query()
        .order_by(Quote::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap();
    let item2 = app::b2b::quote_items(quote2.id).await.remove(0);
    app.post(format!("/admin/extensions/quotes/{}", quote2.id))
        .acting_as(&admin)
        .form([
            ("action", "quote".to_string()),
            ("item_ids[]", item2.id.to_string()),
            ("unit_prices_cents[]", "9000".to_string()),
            ("valid_days", "1".to_string()),
        ])
        .await
        .assert_redirect_to("/admin/quotes");
    Quote::query()
        .filter(Quote::id.eq(quote2.id))
        .update()
        .valid_until(Some(app::b2b::days_ago(1)))
        .await
        .unwrap();
    app.post(format!("/account/quotes/{}/accept", quote2.id))
        .acting_as(&buyer)
        .form([("use_credit", "0".to_string())])
        .await
        .assert_redirect_to("/account/business?tab=quotes");
    assert_eq!(app::b2b::expire_quotes().await.unwrap(), 1);
    assert_eq!(Quote::find(quote2.id).await.unwrap().unwrap().status, "expired");
}

#[laravel::test]
async fn tier_pricing_quantity_and_company_scope(app: Application) {
    seed_category().await;
    let _fake = mail::fake();
    let customer = make_user("customer").await;
    let product = make_product("mug", "simple", 10_000, 500).await;
    create!(TierPrice {
        product_id: product.id,
        customer_group_id: None::<i64>,
        company_id: None::<i64>,
        min_quantity: 10_i64,
        price_cents: None::<i64>,
        percent_basis_points: Some(2_000_i64),
        is_active: true,
    })
    .await
    .unwrap();

    // 9 units: list price. 10 units: 20% tier.
    let pricing = app::pricing::Pricing::for_user(Some(&customer)).await;
    assert_eq!(pricing.unit_price(&product, None, 9).0, 10_000);
    assert_eq!(pricing.unit_price(&product, None, 10).0, 8_000);

    let order = buy(&app, &customer, &product, 10, vec![]).await;
    assert_eq!(order.subtotal_cents, 80_000);

    // Company-scoped tier only prices that company's members.
    let member = make_user("customer").await;
    let company = make_company(0, None, &[(&member, "buyer")]).await;
    create!(TierPrice {
        product_id: product.id,
        customer_group_id: None::<i64>,
        company_id: Some(company.id),
        min_quantity: 5_i64,
        price_cents: Some(7_000_i64),
        percent_basis_points: None::<i64>,
        is_active: true,
    })
    .await
    .unwrap();
    let member_pricing = app::pricing::Pricing::for_user(Some(&member)).await;
    assert_eq!(member_pricing.unit_price(&product, None, 5).0, 7_000);
    let guest_pricing = app::pricing::Pricing::for_user(Some(&customer)).await;
    assert_eq!(guest_pricing.unit_price(&product, None, 5).0, 10_000);
}

#[laravel::test]
async fn company_create_members_and_admin_management(app: Application) {
    seed_category().await;
    let admin = make_user("admin").await;
    let owner = make_user("customer").await;
    let teammate = make_user("customer").await;

    app.get("/account/company")
        .acting_as(&owner)
        .await
        .assert_redirect_to("/account/business?tab=team");
    app.get("/account/business?tab=team")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Account/Business");
    app.post("/account/company")
        .acting_as(&owner)
        .form([("name", "Owner Co".to_string()), ("tax_id", "TAX-9".to_string())])
        .await
        .assert_redirect_to("/account/business?tab=team");
    let context = app::b2b::company_for_user(owner.id).await.unwrap();
    assert_eq!(context.member.role, "admin");
    assert_eq!(context.company.credit_limit_cents, 0);

    // Owner (company admin) adds a teammate as approver.
    app.post("/account/company/members")
        .acting_as(&owner)
        .form([("email", teammate.email.clone()), ("role", "approver".to_string())])
        .await
        .assert_redirect_to("/account/business?tab=team");
    assert_eq!(
        app::b2b::company_for_user(teammate.id).await.unwrap().member.role,
        "approver"
    );

    // Approver cannot manage members.
    let third = make_user("customer").await;
    app.post("/account/company/members")
        .acting_as(&teammate)
        .form([("email", third.email.clone()), ("role", "buyer".to_string())])
        .await
        .assert_forbidden();

    // Store admin sets credit + threshold; pages render and guard.
    app.get("/admin/extensions/companies")
        .acting_as(&owner)
        .await
        .assert_forbidden();
    app.get("/admin/companies")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Extensions/Companies");
    app.post(format!("/admin/extensions/companies/{}", context.company.id))
        .acting_as(&admin)
        .form([
            ("name", "Owner Co".to_string()),
            ("credit_limit_cents", "250000".to_string()),
            ("payment_terms_days", "14".to_string()),
            ("approval_threshold_cents", "10000".to_string()),
            ("is_active", "1".to_string()),
        ])
        .await
        .assert_redirect_to(format!("/admin/companies/{}", context.company.id));
    let company = Company::find(context.company.id).await.unwrap().unwrap();
    assert_eq!(company.credit_limit_cents, 250_000);
    assert_eq!(company.payment_terms_days, 14);
    assert_eq!(company.approval_threshold_cents, Some(10_000));
    assert!(company.credit_enabled());
}
