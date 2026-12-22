//! Phase 6c: multi-vendor marketplace (sellers, product approval,
//! commissions, split seller orders, payouts, isolation).

use app::models::{
    Category, CategoryCommission, CommissionTransaction, Order, OrderItem, Product, ProductReview, Seller,
    SellerNotification, SellerPayout, Shipment, StoreSetting, User,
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

async fn seed_category() -> Category {
    create!(Category {
        parent_id: None::<i64>,
        name: "Cat".to_string(),
        slug: "cat".to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap()
}

async fn make_seller(user: &User, slug: &str, status: &str, rate: Option<i64>) -> Seller {
    create!(Seller {
        user_id: user.id,
        store_name: format!("Store {slug}"),
        slug: slug.to_string(),
        email: Some(user.email.clone()),
        status: status.to_string(),
        commission_basis_points: rate,
    })
    .await
    .unwrap()
}

async fn make_product(slug: &str, price_cents: i64, stock: i64, seller_id: Option<i64>, approval: &str) -> Product {
    let product = create!(Product {
        category_id: 1_i64,
        brand_id: None::<i64>,
        product_type: "simple".to_string(),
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
        seller_id,
        approval_status: approval.to_string(),
    })
    .await
    .unwrap();
    app::inventory::set_available(app::inventory::Pool::product(product.id), stock, "test")
        .await
        .unwrap();
    product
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

async fn buy(app: &Application, user: &User, lines: &[(&Product, i64)]) -> Order {
    let mut cookies = None;
    for (product, quantity) in lines {
        let mut request = app.post("/cart").acting_as(user);
        if let Some(previous) = &cookies {
            request = request.with_cookies_from(previous);
        }
        let response = request
            .form([
                ("product_id", product.id.to_string()),
                ("quantity", quantity.to_string()),
            ])
            .await;
        response.assert_redirect_contains("/products/");
        cookies = Some(response);
    }
    app.post("/checkout")
        .acting_as(user)
        .with_cookies_from(cookies.as_ref().unwrap())
        .form(checkout_form(&user.email))
        .await
        .assert_redirect_contains("/checkout/thanks?order=RS-");
    Order::query()
        .order_by(Order::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test]
async fn seller_application_approval_and_product_approval_flow(app: Application) {
    seed_category().await;
    let _fake = mail::fake();
    let admin = make_user("admin").await;
    let applicant = make_user("customer").await;
    let stranger = make_user("customer").await;

    // Apply -> pending; dashboard shows the application, no selling yet.
    app.post("/seller/apply")
        .acting_as(&applicant)
        .form([("store_name", "Craft Corner"), ("description", "Handmade")])
        .await
        .assert_redirect_to("/seller/apply");
    let seller = Seller::query().first().await.unwrap().unwrap();
    assert_eq!(seller.status, "pending");
    assert_eq!(seller.slug, "craft-corner");
    app.post("/seller/products")
        .acting_as(&applicant)
        .form([
            ("name", "Too Early"),
            ("category_id", "1"),
            ("price_cents", "1000"),
            ("stock", "5"),
        ])
        .await
        .assert_forbidden();

    // Non-admin cannot approve; admin can.
    app.post(format!("/admin/extensions/marketplace/sellers/{}", seller.id))
        .acting_as(&stranger)
        .form([("action", "approve")])
        .await
        .assert_forbidden();
    app.post(format!("/admin/extensions/marketplace/sellers/{}", seller.id))
        .acting_as(&admin)
        .form([("action", "approve")])
        .await
        .assert_redirect_to("/admin/marketplace/sellers");
    assert_eq!(Seller::find(seller.id).await.unwrap().unwrap().status, "approved");

    // Seller product starts pending: hidden from shop, page and cart.
    app.post("/seller/products")
        .acting_as(&applicant)
        .form([
            ("name", "Woven Scarf"),
            ("category_id", "1"),
            ("price_cents", "3000"),
            ("stock", "10"),
        ])
        .await
        .assert_redirect_to("/seller/products");
    let product = Product::query().first().await.unwrap().unwrap();
    assert_eq!(product.seller_id, Some(seller.id));
    assert_eq!(product.approval_status, "pending");
    app.get(format!("/products/{}", product.slug)).await.assert_not_found();
    app.get("/sellers/craft-corner").await.assert_ok();
    let customer = make_user("customer").await;
    app.post("/cart")
        .acting_as(&customer)
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let cart_items = app::models::CartItem::query().get().await.unwrap();
    assert!(cart_items.is_empty(), "pending product must not enter a cart");

    // Admin approves the product -> live, sold-by filter finds it.
    app.post(format!("/admin/extensions/marketplace/products/{}", product.id))
        .acting_as(&admin)
        .form([("action", "approve")])
        .await
        .assert_redirect_to("/admin/marketplace/approvals");
    app.get(format!("/products/{}", product.slug)).await.assert_ok();
    app.get("/products?seller=craft-corner").await.assert_ok();
    let order = buy(&app, &customer, &[(&product, 1)]).await;
    assert_eq!(order.payment_status, "unpaid");

    // Editing re-enters approval when required; toggle off publishes.
    app.post(format!("/seller/products/{}", product.id))
        .acting_as(&applicant)
        .form([
            ("name", "Woven Scarf"),
            ("category_id", "1"),
            ("price_cents", "3200"),
            ("stock", "9"),
        ])
        .await
        .assert_redirect_to("/seller/products");
    assert_eq!(
        Product::find(product.id).await.unwrap().unwrap().approval_status,
        "pending"
    );
    StoreSetting::set("marketplace_product_approval_required", "0")
        .await
        .unwrap();
    app.post("/seller/products")
        .acting_as(&applicant)
        .form([
            ("name", "Instant Hat"),
            ("category_id", "1"),
            ("price_cents", "2000"),
            ("stock", "3"),
        ])
        .await
        .assert_redirect_to("/seller/products");
    let instant = Product::query()
        .filter(Product::slug.eq("instant-hat".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(instant.approval_status, "approved");
}

#[laravel::test]
async fn commission_rate_precedence_payment_credit_and_idempotency(app: Application) {
    seed_category().await;
    let _fake = mail::fake();
    StoreSetting::set("marketplace_commission_basis_points", "1000")
        .await
        .unwrap();
    create!(CategoryCommission {
        category_id: 1_i64,
        commission_basis_points: 2000_i64,
    })
    .await
    .unwrap();
    let seller_user = make_user("customer").await;
    let category_seller = make_seller(&seller_user, "cat-rate", "approved", None).await;
    let override_user = make_user("customer").await;
    let override_seller = make_seller(&override_user, "own-rate", "approved", Some(500)).await;
    let p1 = make_product("cat-item", 10_000, 10, Some(category_seller.id), "approved").await;
    let p2 = make_product("own-item", 10_000, 10, Some(override_seller.id), "approved").await;
    let house = make_product("house-item", 10_000, 10, None, "approved").await;
    let customer = make_user("customer").await;
    let order = buy(&app, &customer, &[(&p1, 1), (&p2, 2), (&house, 1)]).await;

    app::orders::mark_order_paid(order.id, None).await.unwrap();
    // Idempotent: paying again credits nothing twice.
    app::orders::mark_order_paid(order.id, None).await.unwrap();

    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .order_by(OrderItem::id.asc())
        .get()
        .await
        .unwrap();
    assert_eq!(items.len(), 3);
    let by_product = |product_id: i64| items.iter().find(|item| item.product_id == Some(product_id)).unwrap();
    // Category rate 20% on 100.00 -> commission 20.00, earning 80.00.
    let cat_item = by_product(p1.id);
    assert_eq!(cat_item.seller_id, Some(category_seller.id));
    assert_eq!(cat_item.commission_basis_points, Some(2000));
    assert_eq!(cat_item.commission_cents, 2000);
    assert_eq!(cat_item.seller_earning_cents, 8000);
    // Per-seller override 5% beats category: 200.00 -> 10.00 / 190.00.
    let own_item = by_product(p2.id);
    assert_eq!(own_item.commission_basis_points, Some(500));
    assert_eq!(own_item.commission_cents, 1000);
    assert_eq!(own_item.seller_earning_cents, 19_000);
    // House line earns no commission.
    let house_item = by_product(house.id);
    assert_eq!(house_item.seller_id, None);
    assert_eq!(house_item.commission_cents, 0);

    let seller = Seller::find(category_seller.id).await.unwrap().unwrap();
    assert_eq!(seller.balance_cents, 8000);
    assert_eq!(seller.lifetime_earned_cents, 8000);
    let ledger = CommissionTransaction::query()
        .filter(CommissionTransaction::seller_id.eq(category_seller.id))
        .get()
        .await
        .unwrap();
    assert_eq!(ledger.len(), 1);
    assert_eq!(ledger[0].kind, "commission");
    assert_eq!(ledger[0].balance_after, 8000);
    let notifications = SellerNotification::query()
        .filter(SellerNotification::seller_id.eq(category_seller.id))
        .get()
        .await
        .unwrap();
    assert_eq!(notifications.len(), 1);
    assert_eq!(notifications[0].kind, "order_paid");
}

#[laravel::test]
async fn split_order_seller_isolation_and_fulfillment_rollup(app: Application) {
    seed_category().await;
    let _fake = mail::fake();
    let user_a = make_user("customer").await;
    let seller_a = make_seller(&user_a, "seller-a", "approved", None).await;
    let user_b = make_user("customer").await;
    let seller_b = make_seller(&user_b, "seller-b", "approved", None).await;
    let pa = make_product("a-item", 5000, 10, Some(seller_a.id), "approved").await;
    let pb = make_product("b-item", 6000, 10, Some(seller_b.id), "approved").await;
    let customer = make_user("customer").await;
    let order = buy(&app, &customer, &[(&pa, 1), (&pb, 1)]).await;
    app::orders::mark_order_paid(order.id, None).await.unwrap();
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .order_by(OrderItem::id.asc())
        .get()
        .await
        .unwrap();

    // Isolation: A cannot edit B's product, ship B's item, or ship an
    // order with none of A's items.
    app.post(format!("/seller/products/{}", pb.id))
        .acting_as(&user_a)
        .form([
            ("name", "Hijack"),
            ("category_id", "1"),
            ("price_cents", "1"),
            ("stock", "1"),
        ])
        .await
        .assert_not_found();
    app.post(format!("/seller/orders/{}/ship", order.id))
        .acting_as(&user_a)
        .form([
            ("carrier", "DHL"),
            ("tracking_number", "A1"),
            (
                "items[0][order_item_id]",
                &items
                    .iter()
                    .find(|item| item.seller_id == Some(seller_b.id))
                    .unwrap()
                    .id
                    .to_string(),
            ),
            ("items[0][quantity]", "1"),
        ])
        .await
        .assert_redirect_to("/seller/orders");
    assert!(Shipment::query().get().await.unwrap().is_empty());

    // A ships own items with tracking; order rolls to partially shipped.
    app.post(format!("/seller/orders/{}/ship", order.id))
        .acting_as(&user_a)
        .form([("carrier", "DHL"), ("tracking_number", "A-TRACK")])
        .await
        .assert_redirect_to("/seller/orders");
    let shipments = Shipment::query().get().await.unwrap();
    assert_eq!(shipments.len(), 1);
    assert_eq!(shipments[0].seller_id, Some(seller_a.id));
    assert_eq!(shipments[0].tracking_number.as_deref(), Some("A-TRACK"));
    assert_eq!(
        Order::find(order.id).await.unwrap().unwrap().status,
        "partially_shipped"
    );

    // B cannot touch A's shipment; B ships own -> shipped; deliveries
    // roll the main order to completed.
    app.post(format!("/seller/shipments/{}", shipments[0].id))
        .acting_as(&user_b)
        .form([("status", "delivered")])
        .await
        .assert_not_found();
    app.post(format!("/seller/orders/{}/ship", order.id))
        .acting_as(&user_b)
        .form([("carrier", "UPS"), ("tracking_number", "B-TRACK")])
        .await
        .assert_redirect_to("/seller/orders");
    assert_eq!(Order::find(order.id).await.unwrap().unwrap().status, "shipped");
    let shipments = Shipment::query().order_by(Shipment::id.asc()).get().await.unwrap();
    assert_eq!(shipments.len(), 2);
    app.post(format!("/seller/shipments/{}", shipments[0].id))
        .acting_as(&user_a)
        .form([("status", "delivered")])
        .await
        .assert_redirect_to("/seller/orders");
    app.post(format!("/seller/shipments/{}", shipments[1].id))
        .acting_as(&user_b)
        .form([("status", "delivered")])
        .await
        .assert_redirect_to("/seller/orders");
    assert_eq!(Order::find(order.id).await.unwrap().unwrap().status, "completed");
}

#[laravel::test]
async fn refund_reverses_earnings_and_payout_lifecycle(app: Application) {
    seed_category().await;
    let _fake = mail::fake();
    StoreSetting::set("marketplace_commission_basis_points", "1000")
        .await
        .unwrap();
    StoreSetting::set("marketplace_min_payout_cents", "1000").await.unwrap();
    let admin = make_user("admin").await;
    let seller_user = make_user("customer").await;
    let seller = make_seller(&seller_user, "payee", "approved", None).await;
    let product = make_product("pay-item", 10_000, 10, Some(seller.id), "approved").await;
    let customer = make_user("customer").await;
    let order = buy(&app, &customer, &[(&product, 2)]).await;
    app::orders::mark_order_paid(order.id, None).await.unwrap();
    // 200.00 gross, 10% commission -> 180.00 earning.
    assert_eq!(Seller::find(seller.id).await.unwrap().unwrap().balance_cents, 18_000);

    // Below minimum and above balance are refused.
    app.post("/seller/payouts")
        .acting_as(&seller_user)
        .form([("amount_cents", "500"), ("method", "bank")])
        .await
        .assert_redirect_to("/seller/earnings");
    app.post("/seller/payouts")
        .acting_as(&seller_user)
        .form([("amount_cents", "99999"), ("method", "bank")])
        .await
        .assert_redirect_to("/seller/earnings");
    assert!(SellerPayout::query().get().await.unwrap().is_empty());

    // Request holds the amount; a second request cannot double-spend.
    app.post("/seller/payouts")
        .acting_as(&seller_user)
        .form([("amount_cents", "15000"), ("method", "bank")])
        .await
        .assert_redirect_to("/seller/earnings");
    app.post("/seller/payouts")
        .acting_as(&seller_user)
        .form([("amount_cents", "10000"), ("method", "bank")])
        .await
        .assert_redirect_to("/seller/earnings");
    let payouts = SellerPayout::query().get().await.unwrap();
    assert_eq!(payouts.len(), 1);
    let payout = payouts[0].clone();

    // Partial refund of 1 of 2 reverses half the earning (90.00);
    // balance 90.00 no longer covers the 150.00 payout.
    let paid_order = Order::find(order.id).await.unwrap().unwrap();
    let item = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    app::sales::create_refund(
        &paid_order,
        Some(admin.id),
        app::sales::NewRefund {
            items: vec![app::sales::ItemQuantity {
                order_item_id: item.id,
                quantity: 1,
            }],
            shipping_cents: 0,
            tax_cents: 0,
            reason: None,
            restock: false,
            inventory_source_id: None,
            return_request_id: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(Seller::find(seller.id).await.unwrap().unwrap().balance_cents, 9000);
    let reversals = CommissionTransaction::query()
        .filter(CommissionTransaction::kind.eq("reversal".to_string()))
        .get()
        .await
        .unwrap();
    assert_eq!(reversals.len(), 1);
    assert_eq!(reversals[0].amount_cents, -9000);

    // Paying the oversized payout is refused; balance never negative.
    app.post(format!("/admin/extensions/marketplace/payouts/{}", payout.id))
        .acting_as(&admin)
        .form([("action", "pay"), ("reference", "REF-1")])
        .await
        .assert_redirect_to("/admin/marketplace/payouts");
    assert_eq!(
        SellerPayout::find(payout.id).await.unwrap().unwrap().status,
        "requested"
    );
    assert_eq!(Seller::find(seller.id).await.unwrap().unwrap().balance_cents, 9000);

    // Reject releases the hold; a right-sized payout approves + pays.
    app.post(format!("/admin/extensions/marketplace/payouts/{}", payout.id))
        .acting_as(&admin)
        .form([("action", "reject")])
        .await
        .assert_redirect_to("/admin/marketplace/payouts");
    app.post("/seller/payouts")
        .acting_as(&seller_user)
        .form([("amount_cents", "9000"), ("method", "bank")])
        .await
        .assert_redirect_to("/seller/earnings");
    let payout2 = SellerPayout::query()
        .order_by(SellerPayout::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap();
    app.post(format!("/admin/extensions/marketplace/payouts/{}", payout2.id))
        .acting_as(&admin)
        .form([("action", "approve")])
        .await
        .assert_redirect_to("/admin/marketplace/payouts");
    app.post(format!("/admin/extensions/marketplace/payouts/{}", payout2.id))
        .acting_as(&admin)
        .form([("action", "pay"), ("reference", "BANK-42")])
        .await
        .assert_redirect_to("/admin/marketplace/payouts");
    let paid = SellerPayout::find(payout2.id).await.unwrap().unwrap();
    assert_eq!(paid.status, "paid");
    assert_eq!(paid.reference.as_deref(), Some("BANK-42"));
    let seller = Seller::find(seller.id).await.unwrap().unwrap();
    assert_eq!(seller.balance_cents, 0);
    assert_eq!(seller.lifetime_paid_cents, 9000);

    // Full remaining refund after payout: reversal records, balance
    // floors at zero instead of going negative.
    let order_now = Order::find(order.id).await.unwrap().unwrap();
    app::sales::create_refund(
        &order_now,
        Some(admin.id),
        app::sales::NewRefund {
            items: vec![app::sales::ItemQuantity {
                order_item_id: item.id,
                quantity: 1,
            }],
            shipping_cents: 0,
            tax_cents: order_now.tax_cents,
            reason: None,
            restock: false,
            inventory_source_id: None,
            return_request_id: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(Seller::find(seller.id).await.unwrap().unwrap().balance_cents, 0);
}

#[laravel::test]
async fn suspended_seller_hidden_and_rating_from_reviews(app: Application) {
    seed_category().await;
    let _fake = mail::fake();
    let admin = make_user("admin").await;
    let seller_user = make_user("customer").await;
    let seller = make_seller(&seller_user, "rated", "approved", None).await;
    let product = make_product("rated-item", 5000, 10, Some(seller.id), "approved").await;
    let reviewer = make_user("customer").await;
    for rating in [5_i64, 3] {
        create!(ProductReview {
            product_id: product.id,
            user_id: Some(reviewer.id),
            author_name: "Reviewer".to_string(),
            rating,
            title: None::<String>,
            body: "Good".to_string(),
            status: "approved".to_string(),
            is_verified_purchase: true,
        })
        .await
        .unwrap();
    }
    let (average, count) = app::marketplace::seller_rating(seller.id).await;
    assert_eq!(count, 2);
    assert!((average - 4.0).abs() < f64::EPSILON);
    app.get("/sellers/rated").await.assert_ok();
    app.get(format!("/products/{}", product.slug)).await.assert_ok();

    // Suspend: storefront page and product vanish, cart refuses.
    app.post(format!("/admin/extensions/marketplace/sellers/{}", seller.id))
        .acting_as(&admin)
        .form([("action", "suspend")])
        .await
        .assert_redirect_to("/admin/marketplace/sellers");
    app.get("/sellers/rated").await.assert_not_found();
    app.get(format!("/products/{}", product.slug)).await.assert_not_found();
    let customer = make_user("customer").await;
    app.post("/cart")
        .acting_as(&customer)
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    assert!(app::models::CartItem::query().get().await.unwrap().is_empty());

    // Re-approve restores selling without touching product flags.
    app.post(format!("/admin/extensions/marketplace/sellers/{}", seller.id))
        .acting_as(&admin)
        .form([("action", "approve")])
        .await
        .assert_redirect_to("/admin/marketplace/sellers");
    app.get(format!("/products/{}", product.slug)).await.assert_ok();
}
