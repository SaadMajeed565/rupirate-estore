use app::models::{Cart, CartItem, Coupon, Order, Product};
use hmac::{Hmac, Mac};
use laravel::http::client;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use sha2::Sha256;
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

fn stripe_app() -> laravel::Application {
    app::testing::configure()
        .with_env("STRIPE_SECRET", "sk_test_123")
        .with_env("STRIPE_WEBHOOK_SECRET", "whsec_test_123")
        .create()
}

fn stripe_signature(secret: &str, payload: &str) -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let signed_payload = format!("{timestamp}.{payload}");
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(signed_payload.as_bytes());
    let signature = hex::encode(mac.finalize().into_bytes());
    format!("t={timestamp},v1={signature}")
}

async fn make_product(stock: i64, price_cents: i64) -> Product {
    create!(Product {
        category_id: 1_i64,
        brand_id: None::<i64>,
        name: format!("Product {price_cents}-{stock}"),
        slug: format!("product-{}-{}", price_cents, stock),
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

async fn make_coupon(code: &str, kind: &str, value: i64) -> Coupon {
    create!(Coupon {
        code: code.to_string(),
        kind: kind.to_string(),
        value,
        min_order_cents: 0_i64,
        usage_limit: None::<i64>,
        used_count: 0_i64,
        is_active: true,
        starts_at: None,
        ends_at: None,
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn manual_checkout_places_order_reprices_and_sends_confirmation(app: Application) {
    let _category = create!(app::models::Category {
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
    let product = make_product(5, 2000).await;
    let _coupon = make_coupon("SAVE10", "percent", 10).await;

    // add to cart
    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "2".to_string())])
        .await;
    add.assert_redirect_contains("/products/");

    // apply coupon
    let coupon = app
        .post("/cart/coupon")
        .with_cookies_from(&add)
        .form([("code", "save10")])
        .await;
    coupon.assert_redirect_to("/cart");

    // change product price after cart was created; checkout should reprice
    Product::query()
        .filter(Product::id.eq(product.id))
        .update()
        .price_cents(2500_i64)
        .await
        .unwrap();

    let fake = mail::fake();
    let checkout = app
        .post("/checkout")
        .with_cookies_from(&coupon)
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("use_saved_address", "0"),
            ("line1", "1 Main St"),
            ("city", "Austin"),
            ("postal_code", "78701"),
            ("country", "US"),
        ])
        .await;
    checkout.assert_redirect_contains("/checkout/thanks?order=RS-");

    let order = Order::query().first().await.unwrap().unwrap();
    // No Stripe configured in this test app: order is placed as pending manual payment.
    assert_eq!(order.payment_status, "unpaid");
    assert_eq!(order.status, "pending");
    assert_eq!(order.customer_email, "taylor@example.com");
    assert_eq!(order.discount_cents, 500); // 10% of repriced subtotal (2500 * 2)
    assert_eq!(order.subtotal_cents, 5000);
    assert!(order.shipping_cents >= 0);
    assert_eq!(
        order.total_cents,
        order.subtotal_cents - order.discount_cents + order.shipping_cents
    );

    let refreshed = Product::find(product.id).await.unwrap().unwrap();
    assert_eq!(refreshed.stock, 3);

    let coupon = Coupon::query()
        .filter(Coupon::code.eq("SAVE10".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(coupon.used_count, 1);

    fake.assert_sent_to::<app::mail::OrderConfirmation>("taylor@example.com");
    fake.assert_sent_times::<app::mail::OrderConfirmation>(1);
}

#[laravel::test]
async fn checkout_rejects_insufficient_stock(app: Application) {
    let _category = create!(app::models::Category {
        parent_id: None::<i64>,
        name: "Cat2".to_string(),
        slug: "cat2".to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap();
    let product = make_product(1, 2000).await;

    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "2".to_string())])
        .await;
    // cart should cap to 1
    let cart_item = CartItem::query().first().await.unwrap().unwrap();
    assert_eq!(cart_item.quantity, 1);

    // force cart quantity above stock to simulate race
    let mut item = cart_item;
    let _ = laravel::model::update!(item { quantity: 2_i64 }).await;

    let checkout = app
        .post("/checkout")
        .with_cookies_from(&add)
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("use_saved_address", "0"),
            ("line1", "1 Main St"),
            ("city", "Austin"),
            ("postal_code", "78701"),
            ("country", "US"),
        ])
        .await;
    checkout.assert_redirect_to("/cart");
    assert_eq!(Order::query().count().await.unwrap(), 0);
    let refreshed = Product::find(product.id).await.unwrap().unwrap();
    assert_eq!(refreshed.stock, 1);
}

#[laravel::test(app = stripe_app)]
async fn stripe_checkout_creates_session_and_redirects(app: Application) {
    let _category = create!(app::models::Category {
        parent_id: None::<i64>,
        name: "Cat3".to_string(),
        slug: "cat3".to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap();
    let product = make_product(5, 3000).await;

    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;

    let http = client::fake().with(
        "api.stripe.com/*",
        json!({
            "id": "cs_test_123",
            "url": "https://checkout.stripe.com/c/pay/cs_test_123",
            "payment_intent": "pi_test_123"
        }),
    );

    let checkout = app
        .post("/checkout")
        .with_cookies_from(&add)
        .header("X-Inertia", "true")
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("use_saved_address", "0"),
            ("line1", "1 Main St"),
            ("city", "Austin"),
            ("postal_code", "78701"),
            ("country", "US"),
        ])
        .await;
    checkout.assert_status(409);
    checkout.assert_header("x-inertia-location", "https://checkout.stripe.com/c/pay/cs_test_123");

    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.payment_status, "unpaid");
    assert_eq!(order.status, "pending");
    assert_eq!(order.stripe_checkout_session_id.as_deref(), Some("cs_test_123"));

    http.assert_sent(|request| {
        request.method() == laravel::http::Method::POST
            && request.url().contains("api.stripe.com/v1/checkout/sessions")
            && request.data()["mode"] == "payment"
            && request.data()["metadata[order_id]"].as_str() == Some(order.id.to_string().as_str())
            && request.data()["line_items[0][price_data][unit_amount]"] == "3000"
    });
}

#[laravel::test(app = stripe_app)]
async fn stripe_failure_restores_cart_and_stock(app: Application) {
    let _category = create!(app::models::Category {
        parent_id: None::<i64>,
        name: "Cat4".to_string(),
        slug: "cat4".to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap();
    let product = make_product(5, 3000).await;
    let _coupon = make_coupon("SAVE5", "fixed", 500).await;

    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "2".to_string())])
        .await;
    let coupon = app
        .post("/cart/coupon")
        .with_cookies_from(&add)
        .form([("code", "SAVE5")])
        .await;

    let _http = client::fake().with(
        "api.stripe.com/*",
        client::response()
            .status(402)
            .json(json!({"error": {"message": "nope"}})),
    );

    let checkout = app
        .post("/checkout")
        .with_cookies_from(&coupon)
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("use_saved_address", "0"),
            ("line1", "1 Main St"),
            ("city", "Austin"),
            ("postal_code", "78701"),
            ("country", "US"),
        ])
        .await;
    checkout.assert_redirect_to("/cart");

    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.payment_status, "failed");
    assert_eq!(order.status, "cancelled");
    assert!(order.stock_released);

    let refreshed = Product::find(product.id).await.unwrap().unwrap();
    assert_eq!(refreshed.stock, 5);
    let coupon = Coupon::query()
        .filter(Coupon::code.eq("SAVE5".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(coupon.used_count, 0);

    // cart restored
    let cart = Cart::query().first().await.unwrap().unwrap();
    let items = CartItem::query()
        .filter(CartItem::cart_id.eq(cart.id))
        .get()
        .await
        .unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].quantity, 2);
}

#[laravel::test(app = stripe_app)]
async fn stripe_webhook_marks_order_paid_idempotently_and_sends_one_email(app: Application) {
    let _category = create!(app::models::Category {
        parent_id: None::<i64>,
        name: "Cat5".to_string(),
        slug: "cat5".to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap();
    let product = make_product(5, 3000).await;

    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;

    let _http = client::fake().with(
        "api.stripe.com/*",
        json!({
            "id": "cs_test_paid",
            "url": "https://checkout.stripe.com/c/pay/cs_test_paid",
            "payment_intent": "pi_test_paid"
        }),
    );

    let checkout = app
        .post("/checkout")
        .with_cookies_from(&add)
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("use_saved_address", "0"),
            ("line1", "1 Main St"),
            ("city", "Austin"),
            ("postal_code", "78701"),
            ("country", "US"),
        ])
        .await;
    checkout.assert_status(302);

    let order = Order::query().first().await.unwrap().unwrap();
    let fake = mail::fake();

    let payload = json!({
        "id": "evt_test_1",
        "livemode": false,
        "type": "checkout.session.completed",
        "data": {
            "object": {
                "id": "cs_test_paid",
                "object": "checkout.session",
                "customer": "cus_123",
                "subscription": null,
                "mode": "payment",
                "metadata": {"order_id": order.id.to_string(), "order_number": order.number}
            }
        }
    })
    .to_string();
    let sig = stripe_signature("whsec_test_123", &payload);

    app.post("/stripe/webhook")
        .header("Stripe-Signature", sig.clone())
        .body(payload.clone())
        .await
        .assert_ok();

    let paid = Order::find(order.id).await.unwrap().unwrap();
    assert_eq!(paid.payment_status, "paid");
    assert_eq!(paid.status, "processing");
    assert!(paid.paid_at.is_some());
    fake.assert_sent_times::<app::mail::OrderConfirmation>(1);

    // idempotent replay
    app.post("/stripe/webhook")
        .header("Stripe-Signature", sig)
        .body(payload)
        .await
        .assert_ok();
    fake.assert_sent_times::<app::mail::OrderConfirmation>(1);
}

#[laravel::test(app = stripe_app)]
async fn expired_webhook_releases_stock_once(app: Application) {
    let _category = create!(app::models::Category {
        parent_id: None::<i64>,
        name: "Cat6".to_string(),
        slug: "cat6".to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap();
    let product = make_product(5, 3000).await;

    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "2".to_string())])
        .await;
    let _http = client::fake().with(
        "api.stripe.com/*",
        json!({"id": "cs_test_exp", "url": "https://checkout.stripe.com/c/pay/cs_test_exp"}),
    );
    let _checkout = app
        .post("/checkout")
        .with_cookies_from(&add)
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("use_saved_address", "0"),
            ("line1", "1 Main St"),
            ("city", "Austin"),
            ("postal_code", "78701"),
            ("country", "US"),
        ])
        .await;

    let order = Order::query().first().await.unwrap().unwrap();
    let payload = json!({
        "id": "evt_expired_1",
        "livemode": false,
        "type": "checkout.session.expired",
        "data": {"object": {"id": "cs_test_exp", "metadata": {"order_id": order.id.to_string()}}}
    })
    .to_string();
    let sig = stripe_signature("whsec_test_123", &payload);
    app.post("/stripe/webhook")
        .header("Stripe-Signature", sig)
        .body(payload)
        .await
        .assert_ok();

    let failed = Order::find(order.id).await.unwrap().unwrap();
    assert_eq!(failed.payment_status, "failed");
    assert_eq!(failed.status, "cancelled");
    assert!(failed.stock_released);
    let refreshed = Product::find(product.id).await.unwrap().unwrap();
    assert_eq!(refreshed.stock, 5);
}

#[laravel::test]
async fn thanks_page_hides_other_users_order(app: Application) {
    let _category = create!(app::models::Category {
        parent_id: None::<i64>,
        name: "Cat7".to_string(),
        slug: "cat7".to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap();
    let product = make_product(1, 1000).await;
    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let checkout = app
        .post("/checkout")
        .with_cookies_from(&add)
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("use_saved_address", "0"),
            ("line1", "1 Main St"),
            ("city", "Austin"),
            ("postal_code", "78701"),
            ("country", "US"),
        ])
        .await;
    checkout.assert_redirect_contains("/checkout/thanks?order=");

    let order = Order::query().first().await.unwrap().unwrap();
    // different session/client cannot see it by number only
    app.get(format!("/checkout/thanks?order={}", order.number))
        .await
        .assert_not_found();
}
