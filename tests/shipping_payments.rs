use app::checkout_methods::{self, CartMeasure, Destination};
use app::models::{
    Category, Order, PaymentMethod, Product, ShippingMethod, ShippingRateTier, ShippingZone, ShippingZoneRegion, User,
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

async fn make_product(slug: &str, price_cents: i64, weight_grams: Option<i64>) -> Product {
    let category = create!(Category {
        parent_id: None::<i64>,
        name: format!("Cat {slug}"),
        slug: format!("cat-{slug}"),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap();
    create!(Product {
        category_id: category.id,
        brand_id: None::<i64>,
        product_type: "simple".to_string(),
        attribute_family_id: None::<i64>,
        name: slug.replace('-', " "),
        slug: slug.to_string(),
        description: Some("A product".to_string()),
        price_cents,
        compare_at_price_cents: None::<i64>,
        stock: 50_i64,
        sku: None::<String>,
        image_url: None::<String>,
        meta_title: None::<String>,
        meta_description: None::<String>,
        meta_keywords: None::<String>,
        weight_grams,
        is_featured: false,
        is_active: true,
    })
    .await
    .unwrap()
}

#[allow(clippy::too_many_arguments)]
async fn make_method(
    code: &str,
    kind: &str,
    zone_id: Option<i64>,
    amount_cents: i64,
    per_item_cents: i64,
    min_order_cents: Option<i64>,
    position: i64,
) -> ShippingMethod {
    create!(ShippingMethod {
        code: code.to_string(),
        title: code.replace('-', " "),
        description: None::<String>,
        kind: kind.to_string(),
        shipping_zone_id: zone_id,
        amount_cents,
        per_item_cents,
        min_order_cents,
        max_order_cents: None::<i64>,
        is_active: true,
        position,
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn shipping_quotes_respect_zones_weight_per_item_and_free_minimum(app: Application) {
    let _ = app;
    let product = make_product("heavy-box", 1000, Some(600)).await;

    let zone = create!(ShippingZone {
        name: "Texas".to_string(),
        code: "texas".to_string(),
        is_active: true,
        position: 0_i64,
    })
    .await
    .unwrap();
    create!(ShippingZoneRegion {
        shipping_zone_id: zone.id,
        country: Some("US".to_string()),
        state: Some("TX".to_string()),
        postcode_from: Some("75000".to_string()),
        postcode_to: Some("79999".to_string()),
    })
    .await
    .unwrap();

    make_method("texas-flat", "flat", Some(zone.id), 499, 0, None, 0).await;
    let weight = make_method("by-weight", "weight", None, 0, 0, None, 1).await;
    create!(ShippingRateTier {
        shipping_method_id: weight.id,
        min_weight_grams: 0_i64,
        max_weight_grams: Some(1000_i64),
        amount_cents: 300_i64,
        position: 0_i64,
    })
    .await
    .unwrap();
    create!(ShippingRateTier {
        shipping_method_id: weight.id,
        min_weight_grams: 1001_i64,
        max_weight_grams: None::<i64>,
        amount_cents: 800_i64,
        position: 1_i64,
    })
    .await
    .unwrap();
    make_method("per-item", "per_item", None, 200, 150, None, 2).await;
    make_method("free-over", "free", None, 0, 0, Some(5000), 3).await;

    // 2 x 600g = 1200g, subtotal 2000: texas + weight tier 2 + per-item.
    let measure = CartMeasure::from_lines(std::iter::once((&product, 2, 1000)));
    let texas = Destination::new(Some("US"), Some("TX"), Some("78701"));
    let quotes = checkout_methods::shipping_quotes(&measure, &texas).await;
    let by_code = |code: &str| quotes.iter().find(|quote| quote.code == code);
    assert_eq!(by_code("texas-flat").unwrap().amount_cents, 499);
    assert_eq!(by_code("by-weight").unwrap().amount_cents, 800);
    assert_eq!(by_code("per-item").unwrap().amount_cents, 200 + 2 * 150);
    assert!(by_code("free-over").is_none(), "below the free minimum");

    // Outside the postcode range (and state) the zone method disappears;
    // a bigger subtotal unlocks free shipping.
    let measure = CartMeasure::from_lines(std::iter::once((&product, 6, 1000)));
    let california = Destination::new(Some("US"), Some("CA"), Some("90001"));
    let quotes = checkout_methods::shipping_quotes(&measure, &california).await;
    assert!(quotes.iter().all(|quote| quote.code != "texas-flat"));
    assert_eq!(
        quotes
            .iter()
            .find(|quote| quote.code == "free-over")
            .unwrap()
            .amount_cents,
        0
    );
    assert_eq!(checkout_methods::default_quote(&quotes).unwrap().code, "free-over");
}

#[laravel::test]
async fn legacy_defaults_keep_flat_and_free_over_behaviour(app: Application) {
    let product = make_product("legacy-item", 2000, None).await;
    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let _fake = mail::fake();
    // No shipping/payment selection posted: seeded standard flat rate and
    // the first available registry payment method apply.
    app.post("/checkout")
        .with_cookies_from(&add)
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("use_saved_address", "0"),
            ("line1", "1 Main St"),
            ("city", "Austin"),
            ("state", "TX"),
            ("postal_code", "78701"),
            ("country", "US"),
        ])
        .await
        .assert_redirect_contains("/checkout/thanks?order=RS-");

    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.shipping_cents, 999);
    assert_eq!(order.shipping_method_code.as_deref(), Some("standard"));
    assert_eq!(order.payment_method_code.as_deref(), Some("bank_transfer"));
    assert_eq!(order.status, "pending");
    assert_eq!(order.payment_status, "unpaid");
}

#[laravel::test]
async fn checkout_selects_shipping_and_cod_with_snapshots(app: Application) {
    let product = make_product("cod-item", 9000, Some(100)).await;
    make_method("express", "flat", None, 2500, 0, None, 5).await;

    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let _fake = mail::fake();
    app.post("/checkout")
        .with_cookies_from(&add)
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("use_saved_address", "0"),
            ("line1", "1 Main St"),
            ("city", "Austin"),
            ("state", "TX"),
            ("postal_code", "78701"),
            ("country", "US"),
            ("shipping_method", "express"),
            ("payment_method", "cod"),
        ])
        .await
        .assert_redirect_contains("/checkout/thanks?order=RS-");

    let order = Order::query().first().await.unwrap().unwrap();
    // Express chosen even though free-over was available.
    assert_eq!(order.shipping_cents, 2500);
    assert_eq!(order.shipping_method_code.as_deref(), Some("express"));
    assert_eq!(order.shipping_method_title.as_deref(), Some("express"));
    assert_eq!(order.payment_method_code.as_deref(), Some("cod"));
    assert_eq!(order.payment_method_title.as_deref(), Some("Cash on delivery"));
    assert_eq!(order.total_cents, 9000 + 2500);
    assert_eq!(order.status, "pending");
    assert_eq!(order.payment_status, "unpaid");
}

#[laravel::test]
async fn checkout_rejects_unavailable_shipping_and_disabled_payment(app: Application) {
    let product = make_product("guarded-item", 2000, None).await;
    checkout_methods::ensure_defaults().await;
    PaymentMethod::query()
        .filter(PaymentMethod::code.eq("cod".to_string()))
        .update()
        .is_enabled(false)
        .await
        .unwrap();

    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let _fake = mail::fake();
    let base = [
        ("name", "Taylor"),
        ("email", "taylor@example.com"),
        ("use_saved_address", "0"),
        ("line1", "1 Main St"),
        ("city", "Austin"),
        ("state", "TX"),
        ("postal_code", "78701"),
        ("country", "US"),
    ];

    let mut form = base.to_vec();
    form.push(("shipping_method", "does-not-exist"));
    app.post("/checkout")
        .with_cookies_from(&add)
        .form(form)
        .await
        .assert_redirect_to("/checkout");
    assert_eq!(Order::query().count().await.unwrap(), 0);

    let mut form = base.to_vec();
    form.push(("payment_method", "cod"));
    app.post("/checkout")
        .with_cookies_from(&add)
        .form(form)
        .await
        .assert_redirect_to("/checkout");
    assert_eq!(Order::query().count().await.unwrap(), 0);

    // Paddle is registered but never offered for cart checkout.
    let mut form = base.to_vec();
    form.push(("payment_method", "paddle"));
    app.post("/checkout")
        .with_cookies_from(&add)
        .form(form)
        .await
        .assert_redirect_to("/checkout");
    assert_eq!(Order::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn checkout_lists_enabled_payment_methods_only(app: Application) {
    let product = make_product("listed-item", 2000, None).await;
    checkout_methods::ensure_defaults().await;
    PaymentMethod::query()
        .filter(PaymentMethod::code.eq("cod".to_string()))
        .update()
        .is_enabled(false)
        .await
        .unwrap();

    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    // Registry order: bank transfer first available (no Stripe keys),
    // COD disabled and Paddle hidden, so only one method is listed.
    app.get("/checkout")
        .with_cookies_from(&add)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Checkout/Show")
        .has("shippingMethods")
        .equals("paymentMethods.0.code", "bank_transfer")
        .equals("shippingMethods.0.code", "standard");
}

#[laravel::test]
async fn admin_manages_shipping_zones_methods_and_payments(app: Application) {
    let customer = make_user("customer").await;
    let admin = make_user("admin").await;

    app.get("/admin/shipping").acting_as(&customer).await.assert_forbidden();
    app.get("/admin/payments").acting_as(&customer).await.assert_forbidden();
    app.get("/admin/shipping-zones")
        .acting_as(&customer)
        .await
        .assert_forbidden();

    app.post("/admin/shipping-zones")
        .acting_as(&admin)
        .json(serde_json::json!({
            "name": "Domestic",
            "code": "domestic",
            "is_active": true,
            "position": 0,
            "regions": [{ "country": "PK", "state": null, "postcode_from": null, "postcode_to": null }],
        }))
        .await
        .assert_redirect_to("/admin/shipping-zones");
    let zone = ShippingZone::query()
        .filter(ShippingZone::code.eq("domestic".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        ShippingZoneRegion::query()
            .filter(ShippingZoneRegion::shipping_zone_id.eq(zone.id))
            .count()
            .await
            .unwrap(),
        1
    );

    app.post("/admin/shipping")
        .acting_as(&admin)
        .json(serde_json::json!({
            "code": "domestic-weight",
            "title": "Domestic by weight",
            "description": null,
            "kind": "weight",
            "shipping_zone_id": zone.id,
            "amount_cents": 0,
            "per_item_cents": 0,
            "min_order_cents": null,
            "max_order_cents": null,
            "is_active": true,
            "position": 0,
            "tiers": [
                { "min_weight_grams": 0, "max_weight_grams": 1000, "amount_cents": 250 },
                { "min_weight_grams": 1001, "max_weight_grams": null, "amount_cents": 500 },
            ],
        }))
        .await
        .assert_redirect_to("/admin/shipping");
    let method = ShippingMethod::query()
        .filter(ShippingMethod::code.eq("domestic-weight".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        ShippingRateTier::query()
            .filter(ShippingRateTier::shipping_method_id.eq(method.id))
            .count()
            .await
            .unwrap(),
        2
    );

    // Registry: toggle COD off, built-ins cannot be deleted.
    checkout_methods::ensure_defaults().await;
    let cod = PaymentMethod::query()
        .filter(PaymentMethod::code.eq("cod".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    app.post(format!("/admin/payments/{}", cod.id))
        .acting_as(&admin)
        .json(serde_json::json!({
            "code": "cod",
            "title": "Cash on delivery",
            "description": null,
            "instructions": "Pay the rider.",
            "kind": "cod",
            "is_enabled": false,
            "position": 2,
        }))
        .await
        .assert_redirect_contains(&format!("/admin/payments/{}/edit", cod.id));
    let cod = PaymentMethod::find(cod.id).await.unwrap().unwrap();
    assert!(!cod.is_enabled);
    assert_eq!(cod.instructions.as_deref(), Some("Pay the rider."));

    app.delete(format!("/admin/payments/{}", cod.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/payments");
    assert!(PaymentMethod::find(cod.id).await.unwrap().is_some());
}
