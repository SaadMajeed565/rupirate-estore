use std::sync::Arc;
use std::time::Duration;

use app::jobs::DeliverWebhook;
use app::models::{
    Category, Coupon, CustomerGroup, GroupPrice, Order, OrderItem, Product, ProductVariant, StockMovement, User,
    WebhookDelivery, WebhookEndpoint,
};
use laravel::auth::{PersonalAccessToken, Scopes};
use laravel::http::client;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;
use rupirate::webhook::send::{AttemptOutcome, RetryPolicy, Sender, WebhookFake, Webhooks};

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

async fn make_category(slug: &str) -> Category {
    create!(Category {
        parent_id: None::<i64>,
        name: format!("Category {slug}"),
        slug: slug.to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap()
}

async fn make_product(category_id: i64, slug: &str, price_cents: i64, stock: i64) -> Product {
    create!(Product {
        category_id,
        brand_id: None::<i64>,
        name: format!("Product {slug}"),
        slug: slug.to_string(),
        description: Some(format!("A {slug} for testing")),
        price_cents,
        compare_at_price_cents: None::<i64>,
        stock,
        sku: Some(format!("SKU-{slug}")),
        image_url: None::<String>,
        is_featured: false,
        is_active: true,
    })
    .await
    .unwrap()
}

async fn make_token(user: &User, scopes: &[&str]) -> String {
    // Always pass the explicit scope list: an empty list stays
    // empty (Scopes::Only), never the framework's all-access default.
    PersonalAccessToken::create(user, "test")
        .scopes(scopes.iter().copied())
        .await
        .unwrap()
        .plain_text()
        .to_string()
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

#[laravel::test]
async fn storefront_catalog_search_filter_pagination_and_detail(app: Application) {
    let category = make_category("gadgets").await;
    let other = make_category("apparel").await;
    let widget = make_product(category.id, "blue-widget", 5_000, 10).await;
    make_product(category.id, "red-widget", 7_000, 10).await;
    make_product(other.id, "plain-shirt", 3_000, 10).await;
    let hidden = make_product(category.id, "hidden-widget", 1_000, 10).await;
    Product::query()
        .filter(Product::id.eq(hidden.id))
        .update()
        .is_active(false)
        .await
        .unwrap();
    create!(ProductVariant {
        product_id: widget.id,
        sku: Some("SKU-blue-s".to_string()),
        name: "Small".to_string(),
        price_cents: 4_500,
        compare_at_price_cents: None::<i64>,
        stock: 4_i64,
        image_url: None::<String>,
        options: Some("{\"size\":\"S\"}".to_string()),
        is_active: true,
        position: 0_i64,
    })
    .await
    .unwrap();

    let list = app.get("/api/v1/products?per_page=2&page=1").await;
    list.assert_ok()
        .assert_json_path("meta.total", 3)
        .assert_json_path("meta.last_page", 2)
        .assert_json_count_at("data", 2);
    assert!(list.header("x-ratelimit-limit").is_some());

    app.get("/api/v1/products?q=widget")
        .await
        .assert_ok()
        .assert_json_path("meta.total", 2);
    app.get("/api/v1/products?category=apparel")
        .await
        .assert_ok()
        .assert_json_path("meta.total", 1)
        .assert_json_path("data.0.slug", "plain-shirt");
    app.get("/api/v1/products?sort=price_asc")
        .await
        .assert_ok()
        .assert_json_path("data.0.slug", "plain-shirt");

    app.get("/api/v1/products/blue-widget")
        .await
        .assert_ok()
        .assert_json_path("data.price_cents", 5_000)
        .assert_json_path("data.variants.0.name", "Small")
        .assert_json_path("data.variants.0.price_cents", 4_500);
    app.get("/api/v1/products/hidden-widget")
        .await
        .assert_not_found()
        .assert_json_path("error.code", "not_found");

    app.get("/api/v1/categories")
        .await
        .assert_ok()
        .assert_json_path("meta.total", 2);
    app.get("/api/v1/categories/gadgets")
        .await
        .assert_ok()
        .assert_json_path("data.slug", "gadgets");
}

#[laravel::test]
async fn token_user_gets_group_pricing_and_invalid_token_is_401(app: Application) {
    let category = make_category("pricing").await;
    let product = make_product(category.id, "priced", 10_000, 10).await;
    let customer = make_user("customer").await;
    create!(CustomerGroup {
        name: "General".to_string(),
        code: "general".to_string(),
        is_default: true,
        position: 0_i64,
    })
    .await
    .unwrap();
    let group = create!(CustomerGroup {
        name: "Wholesale".to_string(),
        code: "wholesale".to_string(),
        is_default: false,
        position: 1_i64,
    })
    .await
    .unwrap();
    create!(GroupPrice {
        customer_group_id: group.id,
        product_id: product.id,
        kind: "percent".to_string(),
        percent_basis_points: Some(2_000_i64),
        price_cents: None::<i64>,
    })
    .await
    .unwrap();
    User::query()
        .filter(User::id.eq(customer.id))
        .update()
        .customer_group_id(group.id)
        .await
        .unwrap();
    let customer = User::find(customer.id).await.unwrap().unwrap();
    let token = make_token(&customer, &[]).await;

    app.get("/api/v1/products/priced")
        .await
        .assert_ok()
        .assert_json_path("data.price_cents", 10_000);
    app.get("/api/v1/products/priced")
        .header("Authorization", bearer(&token))
        .await
        .assert_ok()
        .assert_json_path("data.price_cents", 8_000)
        .assert_json_path("data.compare_at_price_cents", 10_000);
    let invalid = app
        .get("/api/v1/products/priced")
        .header("Authorization", "Bearer 999|bogus")
        .await;
    assert_eq!(invalid.status(), 401);
    invalid.assert_json_path("error.code", "invalid_token");
}

#[laravel::test]
async fn guest_cart_quote_and_customer_orders(app: Application) {
    let category = make_category("cart-cat").await;
    let product = make_product(category.id, "cart-widget", 10_000, 10).await;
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

    // No cart identity yet.
    let missing = app.get("/api/v1/cart").await;
    assert_eq!(missing.status(), 400);
    missing.assert_json_path("error.code", "cart_token_required");

    let created = app.post("/api/v1/cart").await;
    created.assert_created();
    let cart_token = created.json()["data"]["cart_token"].as_str().unwrap().to_string();

    app.post("/api/v1/cart/items")
        .header("X-Cart-Token", cart_token.clone())
        .json(json!({ "product_id": product.id, "quantity": 2 }))
        .await
        .assert_ok()
        .assert_json_path("data.subtotal_cents", 20_000)
        .assert_json_path("data.item_count", 2);

    // Another guest cannot see this cart with a wrong token.
    app.get("/api/v1/cart")
        .header("X-Cart-Token", "not-the-token")
        .await
        .assert_not_found();

    let quote = app
        .post("/api/v1/checkout/quote")
        .header("X-Cart-Token", cart_token.clone())
        .json(json!({ "country": "US", "coupon_code": "SAVE10" }))
        .await;
    quote
        .assert_ok()
        .assert_json_path("data.subtotal_cents", 20_000)
        .assert_json_path("data.coupon_discount_cents", 2_000);
    assert!(quote.json()["data"]["total_cents"].as_i64().unwrap() >= 18_000);
    assert!(!quote.json()["data"]["payment_methods"].as_array().unwrap().is_empty());

    app.post("/api/v1/checkout/quote")
        .header("X-Cart-Token", cart_token.clone())
        .json(json!({ "coupon_code": "NOPE" }))
        .await
        .assert_unprocessable()
        .assert_json_path("error.code", "coupon_invalid");

    // Update + remove lines.
    let cart = app.get("/api/v1/cart").header("X-Cart-Token", cart_token.clone()).await;
    let item_id = cart.json()["data"]["items"][0]["id"].as_i64().unwrap();
    app.patch(format!("/api/v1/cart/items/{item_id}"))
        .header("X-Cart-Token", cart_token.clone())
        .json(json!({ "quantity": 1 }))
        .await
        .assert_ok()
        .assert_json_path("data.subtotal_cents", 10_000);
    app.delete(format!("/api/v1/cart/items/{item_id}"))
        .header("X-Cart-Token", cart_token)
        .await
        .assert_ok()
        .assert_json_path("data.item_count", 0);

    // Customer orders are ownership-scoped.
    let owner = make_user("customer").await;
    let stranger = make_user("customer").await;
    let order = create!(Order {
        number: "ORD-API-1".to_string(),
        user_id: Some(owner.id),
        customer_name: owner.name.clone(),
        customer_email: owner.email.clone(),
        status: "processing".to_string(),
        payment_status: "paid".to_string(),
        currency: "USD".to_string(),
        subtotal_cents: 10_000,
        shipping_cents: 0_i64,
        total_cents: 10_000,
        shipping_address: None::<String>,
        stripe_checkout_session_id: None::<String>,
        stripe_payment_intent_id: None::<String>,
        coupon_code: None::<String>,
        discount_cents: 0_i64,
        paid_at: None,
        confirmation_sent_at: None,
        notes: None::<String>,
    })
    .await
    .unwrap();
    create!(OrderItem {
        order_id: order.id,
        product_id: Some(product.id),
        product_name: product.name.clone(),
        variant_id: None::<i64>,
        variant_name: None::<String>,
        sku: None::<String>,
        quantity: 1_i64,
        unit_price_cents: 10_000,
        line_total_cents: 10_000,
    })
    .await
    .unwrap();
    let owner_token = make_token(&owner, &[]).await;
    let stranger_token = make_token(&stranger, &[]).await;

    app.get("/api/v1/orders").await.assert_unauthorized();
    app.get("/api/v1/orders")
        .header("Authorization", bearer(&owner_token))
        .await
        .assert_ok()
        .assert_json_path("meta.total", 1);
    app.get(format!("/api/v1/orders/{}", order.id))
        .header("Authorization", bearer(&owner_token))
        .await
        .assert_ok()
        .assert_json_path("data.items.0.product_name", product.name.clone());
    app.get(format!("/api/v1/orders/{}", order.id))
        .header("Authorization", bearer(&stranger_token))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn admin_api_abilities_crud_order_status_and_inventory(app: Application) {
    let category = make_category("admin-cat").await;
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let read_token = make_token(&admin, &["products:read", "orders:read"]).await;
    let full_token = make_token(
        &admin,
        &[
            "products:read",
            "products:write",
            "categories:read",
            "categories:write",
            "orders:read",
            "orders:write",
            "customers:read",
            "customers:write",
            "inventory:read",
            "inventory:write",
        ],
    )
    .await;
    // Abilities on a non-admin account grant nothing.
    let customer_token = make_token(&customer, &["products:read", "products:write"]).await;

    app.get("/api/v1/admin/products").await.assert_unauthorized();
    app.get("/api/v1/admin/products")
        .header("Authorization", bearer(&customer_token))
        .await
        .assert_forbidden()
        .assert_json_path("error.code", "admin_required");
    app.post("/api/v1/admin/products")
        .header("Authorization", bearer(&read_token))
        .json(json!({
            "category_id": category.id, "name": "Nope", "slug": "nope", "price_cents": 100
        }))
        .await
        .assert_forbidden();

    let created = app
        .post("/api/v1/admin/products")
        .header("Authorization", bearer(&full_token))
        .json(json!({
            "category_id": category.id,
            "name": "API Widget",
            "slug": "api-widget",
            "price_cents": 2_500,
            "stock": 7
        }))
        .await;
    created.assert_created().assert_json_path("data.stock", 7);
    let product_id = created.json()["data"]["id"].as_i64().unwrap();

    app.post("/api/v1/admin/products")
        .header("Authorization", bearer(&full_token))
        .json(json!({
            "category_id": category.id, "name": "Dupe", "slug": "api-widget", "price_cents": 100
        }))
        .await
        .assert_unprocessable()
        .assert_json_path("error.code", "slug_taken");

    app.patch(format!("/api/v1/admin/products/{product_id}"))
        .header("Authorization", bearer(&full_token))
        .json(json!({ "price_cents": 3_000 }))
        .await
        .assert_ok()
        .assert_json_path("data.price_cents", 3_000)
        .assert_json_path("data.name", "API Widget");

    let created_category = app
        .post("/api/v1/admin/categories")
        .header("Authorization", bearer(&full_token))
        .json(json!({ "name": "New Cat", "slug": "new-cat" }))
        .await;
    created_category.assert_created();
    let new_category_id = created_category.json()["data"]["id"].as_i64().unwrap();
    app.patch(format!("/api/v1/admin/categories/{new_category_id}"))
        .header("Authorization", bearer(&full_token))
        .json(json!({ "parent_id": new_category_id }))
        .await
        .assert_unprocessable()
        .assert_json_path("error.code", "invalid_parent");
    app.delete(format!("/api/v1/admin/categories/{new_category_id}"))
        .header("Authorization", bearer(&full_token))
        .await
        .assert_no_content();

    // Customers: safe fields only.
    app.patch(format!("/api/v1/admin/customers/{}", customer.id))
        .header("Authorization", bearer(&full_token))
        .json(json!({ "name": "Renamed", "role": "admin", "email": "evil@example.com" }))
        .await
        .assert_ok()
        .assert_json_path("data.name", "Renamed")
        .assert_json_path("data.role", "customer");
    let customer_after = User::find(customer.id).await.unwrap().unwrap();
    assert_eq!(customer_after.role, "customer");
    assert_ne!(customer_after.email, "evil@example.com");

    // Inventory adjust goes through the ledger and mirrors stock.
    app.post("/api/v1/admin/inventory/adjust")
        .header("Authorization", bearer(&full_token))
        .json(json!({ "product_id": product_id, "delta": 3, "reason": "restock" }))
        .await
        .assert_ok()
        .assert_json_path("data.pool_available", 10);
    assert_eq!(Product::find(product_id).await.unwrap().unwrap().stock, 10);
    assert!(
        StockMovement::query()
            .filter(StockMovement::product_id.eq(product_id))
            .count()
            .await
            .unwrap()
            >= 1
    );
    app.post("/api/v1/admin/inventory/adjust")
        .header("Authorization", bearer(&full_token))
        .json(json!({ "product_id": product_id, "delta": -100 }))
        .await
        .assert_unprocessable();

    // Order status: marking paid runs the paid invariants once.
    let order = create!(Order {
        number: "ORD-API-2".to_string(),
        user_id: Some(customer.id),
        customer_name: customer.name.clone(),
        customer_email: customer.email.clone(),
        status: "pending".to_string(),
        payment_status: "unpaid".to_string(),
        currency: "USD".to_string(),
        subtotal_cents: 3_000,
        shipping_cents: 0_i64,
        total_cents: 3_000,
        shipping_address: None::<String>,
        stripe_checkout_session_id: None::<String>,
        stripe_payment_intent_id: None::<String>,
        coupon_code: None::<String>,
        discount_cents: 0_i64,
        paid_at: None,
        confirmation_sent_at: None,
        notes: None::<String>,
    })
    .await
    .unwrap();
    app.patch(format!("/api/v1/admin/orders/{}", order.id))
        .header("Authorization", bearer(&full_token))
        .json(json!({ "status": "shipped" }))
        .await
        .assert_unprocessable()
        .assert_json_path("error.code", "status_is_derived");
    app.patch(format!("/api/v1/admin/orders/{}", order.id))
        .header("Authorization", bearer(&full_token))
        .json(json!({ "payment_status": "paid" }))
        .await
        .assert_ok()
        .assert_json_path("data.payment_status", "paid")
        .assert_json_path("data.status", "processing");
    let paid_order = Order::find(order.id).await.unwrap().unwrap();
    assert!(paid_order.paid_at.is_some());
}

#[laravel::test]
async fn admin_token_ui_issue_and_revoke(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;

    app.get("/admin/api-tokens")
        .acting_as(&customer)
        .await
        .assert_forbidden();
    app.get("/admin/webhooks").acting_as(&customer).await.assert_forbidden();
    app.get("/admin/developers?tab=docs")
        .acting_as(&admin)
        .await
        .assert_ok();

    app.post("/admin/api-tokens")
        .acting_as(&admin)
        .json(json!({ "name": "UI token", "abilities": ["products:read"] }))
        .await
        .assert_redirect_to("/admin/developers?tab=tokens");
    let tokens = PersonalAccessToken::of(&admin).await.unwrap();
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].scopes, ["products:read"].into_iter().collect::<Scopes>());

    // Empty abilities are refused: a framework token issued with no
    // scopes would allow everything, so the UI must never mint one.
    app.post("/admin/api-tokens")
        .acting_as(&admin)
        .json(json!({ "name": "Empty", "abilities": [] }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["abilities"]);
    assert_eq!(PersonalAccessToken::of(&admin).await.unwrap().len(), 1);

    // The issued token works, then stops working once revoked. The
    // plaintext is only flashed once, so mint a second token directly
    // to prove revocation rejects it.
    let plain = make_token(&admin, &["products:read"]).await;
    app.get("/api/v1/admin/products")
        .header("Authorization", bearer(&plain))
        .await
        .assert_ok();
    let second = PersonalAccessToken::of(&admin).await.unwrap()[1].id;
    app.delete(format!("/admin/api-tokens/{second}"))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/developers?tab=tokens");
    app.get("/api/v1/admin/products")
        .header("Authorization", bearer(&plain))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn webhook_admin_crud_and_test_ping(app: Application) {
    let admin = make_user("admin").await;
    let queue = queue::fake();

    app.post("/admin/webhooks")
        .acting_as(&admin)
        .json(json!({
            "name": "ERP",
            "url": "https://example.com/hooks",
            "secret": "",
            "events": ["order.paid", "bogus.event"],
            "is_active": true
        }))
        .await
        .assert_redirect_to("/admin/developers?tab=webhooks");
    let endpoint = WebhookEndpoint::query().first().await.unwrap().unwrap();
    assert_eq!(endpoint.events_list(), vec!["order.paid".to_string()]);
    assert!(endpoint.secret.len() >= 16);
    let generated_secret = endpoint.secret.clone();

    // Short secrets and empty event lists are refused.
    app.post("/admin/webhooks")
        .acting_as(&admin)
        .json(json!({
            "name": "Bad", "url": "https://example.com/x", "secret": "short",
            "events": ["order.paid"], "is_active": true
        }))
        .await
        .assert_unprocessable();

    // Test ping queues a delivery + job.
    app.post(format!("/admin/webhooks/{}/test", endpoint.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/developers?tab=webhooks");
    let delivery = WebhookDelivery::query().first().await.unwrap().unwrap();
    assert_eq!(delivery.event, "webhook.test");
    assert_eq!(delivery.status, "queued");
    queue.assert_pushed_times::<DeliverWebhook>(1);

    // Editing without a secret keeps the current one.
    app.post(format!("/admin/webhooks/{}", endpoint.id))
        .acting_as(&admin)
        .json(json!({
            "name": "ERP renamed",
            "url": "https://example.com/hooks2",
            "secret": "",
            "events": ["order.created"],
            "is_active": false
        }))
        .await
        .assert_redirect_to("/admin/developers?tab=webhooks");
    let endpoint = WebhookEndpoint::find(endpoint.id).await.unwrap().unwrap();
    assert_eq!(endpoint.secret, generated_secret);
    assert!(!endpoint.is_active);

    app.get("/admin/developers?tab=webhooks")
        .acting_as(&admin)
        .await
        .assert_ok();
    app.delete(format!("/admin/webhooks/{}", endpoint.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/developers?tab=webhooks");
    assert_eq!(WebhookEndpoint::query().count().await.unwrap(), 0);
    assert_eq!(WebhookDelivery::query().count().await.unwrap(), 0);
}

async fn make_endpoint(events: &[&str]) -> WebhookEndpoint {
    create!(WebhookEndpoint {
        name: "Receiver".to_string(),
        url: "https://example.com/hooks".to_string(),
        secret: "test-signing-secret-123456".to_string(),
        events: serde_json::to_string(events).unwrap(),
        is_active: true,
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn webhook_events_fire_once_per_transition(app: Application) {
    let category = make_category("events-cat").await;
    let product = make_product(category.id, "event-widget", 4_000, 10).await;
    make_endpoint(&[
        "order.created",
        "order.paid",
        "order.shipped",
        "order.refunded",
        "product.updated",
        "customer.created",
    ])
    .await;
    let queue = queue::fake();

    // customer.created via registration.
    app.post("/register")
        .json(json!({
            "name": "Hook Customer",
            "email": "hook-customer@example.com",
            "password": "password123",
            "password_confirmation": "password123"
        }))
        .await
        .assert_redirect();
    assert_eq!(
        WebhookDelivery::query()
            .filter(WebhookDelivery::event.eq("customer.created".to_string()))
            .count()
            .await
            .unwrap(),
        1
    );

    // order.created + order.paid via a free virtual checkout.
    Product::query()
        .filter(Product::id.eq(product.id))
        .update()
        .product_type("virtual".to_string())
        .price_cents(0)
        .await
        .unwrap();
    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    app.post("/checkout")
        .with_cookies_from(&add)
        .json(json!({
            "name": "Hook Customer",
            "email": "hook-customer@example.com",
            "payment_method": "bank_transfer"
        }))
        .await;
    let order = Order::query().first().await.unwrap().unwrap();
    for event in ["order.created", "order.paid"] {
        assert_eq!(
            WebhookDelivery::query()
                .filter(WebhookDelivery::event.eq(event.to_string()))
                .count()
                .await
                .unwrap(),
            1,
            "expected one {event} delivery"
        );
    }

    // Re-marking paid does not re-fire.
    app::orders::mark_order_paid(order.id, None).await.unwrap();
    assert_eq!(
        WebhookDelivery::query()
            .filter(WebhookDelivery::event.eq("order.paid".to_string()))
            .count()
            .await
            .unwrap(),
        1
    );

    // Shipped + refunded via the sales domain.
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await
        .unwrap();
    app::sales::create_shipment(
        &order,
        None,
        app::sales::NewShipment {
            seller_id: None,
            carrier: Some("DHL".to_string()),
            tracking_number: Some("TRACK1".to_string()),
            notes: None,
            mark_shipped: true,
            items: vec![app::sales::ItemQuantity {
                order_item_id: items[0].id,
                quantity: 1,
            }],
        },
    )
    .await
    .unwrap();
    assert_eq!(
        WebhookDelivery::query()
            .filter(WebhookDelivery::event.eq("order.shipped".to_string()))
            .count()
            .await
            .unwrap(),
        1
    );

    // order.refunded via the sales domain (separate paid order).
    let paid_order = create!(Order {
        number: "ORD-API-REFUND".to_string(),
        user_id: None::<i64>,
        customer_name: "Hook Customer".to_string(),
        customer_email: "hook-customer@example.com".to_string(),
        status: "processing".to_string(),
        payment_status: "paid".to_string(),
        currency: "USD".to_string(),
        subtotal_cents: 4_000,
        shipping_cents: 0_i64,
        total_cents: 4_000,
        shipping_address: None::<String>,
        stripe_checkout_session_id: None::<String>,
        stripe_payment_intent_id: None::<String>,
        coupon_code: None::<String>,
        discount_cents: 0_i64,
        paid_at: None,
        confirmation_sent_at: None,
        notes: None::<String>,
    })
    .await
    .unwrap();
    let paid_item = create!(OrderItem {
        order_id: paid_order.id,
        product_id: Some(product.id),
        product_name: product.name.clone(),
        variant_id: None::<i64>,
        variant_name: None::<String>,
        sku: None::<String>,
        quantity: 1_i64,
        unit_price_cents: 4_000,
        line_total_cents: 4_000,
    })
    .await
    .unwrap();
    app::sales::create_refund(
        &paid_order,
        None,
        app::sales::NewRefund {
            items: vec![app::sales::ItemQuantity {
                order_item_id: paid_item.id,
                quantity: 1,
            }],
            shipping_cents: 0,
            tax_cents: 0,
            reason: Some("Changed mind".to_string()),
            restock: false,
            inventory_source_id: None,
            return_request_id: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(
        WebhookDelivery::query()
            .filter(WebhookDelivery::event.eq("order.refunded".to_string()))
            .count()
            .await
            .unwrap(),
        1
    );

    // product.updated via the admin API.
    let admin = make_user("admin").await;
    let token = make_token(&admin, &["products:write"]).await;
    app.patch(format!("/api/v1/admin/products/{}", product.id))
        .header("Authorization", bearer(&token))
        .json(json!({ "price_cents": 4_500 }))
        .await
        .assert_ok();
    assert_eq!(
        WebhookDelivery::query()
            .filter(WebhookDelivery::event.eq("product.updated".to_string()))
            .count()
            .await
            .unwrap(),
        1
    );

    // Every delivery queued exactly one job.
    let deliveries = WebhookDelivery::query().count().await.unwrap();
    queue.assert_pushed_times::<DeliverWebhook>(deliveries as usize);
}

#[laravel::test]
async fn webhook_delivery_job_records_success_and_failure(app: Application) {
    let endpoint = make_endpoint(&["order.paid"]).await;
    let fake = Arc::new(WebhookFake::new());
    app.swap(
        Webhooks::new().sender(Arc::clone(&fake) as Arc<dyn Sender>).retry(
            RetryPolicy::new()
                .max_attempts(2)
                .base_delay(Duration::ZERO)
                .max_delay(Duration::ZERO),
        ),
    );

    // Success: signed, delivered, one attempt.
    let queue = queue::fake();
    let delivery = app::webhooks::queue_delivery(&endpoint, "order.paid", json!({ "order": { "id": 1 } }))
        .await
        .unwrap();
    drop(queue);
    app.job(DeliverWebhook {
        delivery_id: delivery.id,
    })
    .await
    .assert_succeeded();
    let delivery = WebhookDelivery::find(delivery.id).await.unwrap().unwrap();
    assert_eq!(delivery.status, "delivered");
    assert_eq!(delivery.attempts, 1);
    assert_eq!(delivery.response_status, Some(200));
    let sent = fake.sent();
    assert_eq!(sent.len(), 1);
    assert!(
        sent[0]
            .headers
            .iter()
            .any(|(name, value)| name.eq_ignore_ascii_case("x-webhook-signature") && value.starts_with("t=")),
        "delivery must carry an HMAC signature header"
    );
    assert!(
        sent[0]
            .headers
            .iter()
            .any(|(name, value)| name.eq_ignore_ascii_case("x-webhook-id") && value == &delivery.delivery_id)
    );

    // Failure: both attempts 500 -> failed with the attempt count.
    fake.queue([AttemptOutcome::status(500), AttemptOutcome::status(500)]);
    let queue = queue::fake();
    let delivery = app::webhooks::queue_delivery(&endpoint, "order.paid", json!({ "order": { "id": 2 } }))
        .await
        .unwrap();
    drop(queue);
    app.job(DeliverWebhook {
        delivery_id: delivery.id,
    })
    .await
    .assert_succeeded();
    let delivery = WebhookDelivery::find(delivery.id).await.unwrap().unwrap();
    assert_eq!(delivery.status, "failed");
    assert_eq!(delivery.attempts, 2);
    assert_eq!(delivery.response_status, Some(500));
    assert!(delivery.error.is_some());
}

fn stripe_app() -> laravel::Application {
    app::testing::configure()
        .with_env("STRIPE_SECRET", "sk_test_123")
        .with_env("STRIPE_WEBHOOK_SECRET", "whsec_test_123")
        .create()
}

#[laravel::test]
async fn api_checkout_places_offline_order_validates_and_clears_cart(app: Application) {
    let category = make_category("api-checkout").await;
    let product = make_product(category.id, "api-checkout-widget", 4_000, 5).await;
    create!(Coupon {
        code: "API10".to_string(),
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

    let created = app.post("/api/v1/cart").await;
    created.assert_created();
    let token = created.json()["data"]["cart_token"].as_str().unwrap().to_string();
    app.post("/api/v1/cart/items")
        .header("X-Cart-Token", token.clone())
        .json(json!({ "product_id": product.id, "quantity": 2 }))
        .await
        .assert_ok();

    let quote = app
        .post("/api/v1/checkout/quote")
        .header("X-Cart-Token", token.clone())
        .json(json!({ "country": "US", "coupon_code": "API10" }))
        .await;
    quote.assert_ok();
    let quote_total = quote.json()["data"]["total_cents"].as_i64().unwrap();
    let shipping_method = quote.json()["data"]["selected_shipping_method"]
        .as_str()
        .map(str::to_string);

    // Missing address for a shippable item.
    app.post("/api/v1/checkout/orders")
        .header("X-Cart-Token", token.clone())
        .json(json!({ "name": "Taylor", "email": "taylor@example.com" }))
        .await
        .assert_unprocessable()
        .assert_json_path("error.code", "invalid_address");

    // Framework validation shape for malformed input.
    app.post("/api/v1/checkout/orders")
        .header("X-Cart-Token", token.clone())
        .json(json!({ "name": "Taylor", "email": "not-an-email" }))
        .await
        .assert_unprocessable();

    // Invalid coupon and unavailable payment method fail before creating an order.
    app.post("/api/v1/checkout/orders")
        .header("X-Cart-Token", token.clone())
        .json(json!({
            "name": "Taylor", "email": "taylor@example.com",
            "line1": "1 Main St", "city": "Austin", "postal_code": "78701", "country": "US",
            "payment_method": "bank_transfer", "coupon_code": "NOPE"
        }))
        .await
        .assert_unprocessable()
        .assert_json_path("error.code", "coupon_invalid");
    app.post("/api/v1/checkout/orders")
        .header("X-Cart-Token", token.clone())
        .json(json!({
            "name": "Taylor", "email": "taylor@example.com",
            "line1": "1 Main St", "city": "Austin", "postal_code": "78701", "country": "US",
            "payment_method": "crypto"
        }))
        .await
        .assert_unprocessable()
        .assert_json_path("error.code", "payment_unavailable");

    let mut body = json!({
        "name": "Taylor", "email": "taylor@example.com",
        "line1": "1 Main St", "city": "Austin", "postal_code": "78701", "country": "US",
        "payment_method": "bank_transfer", "coupon_code": "API10"
    });
    if let Some(code) = shipping_method {
        body["shipping_method_code"] = json!(code);
    }
    let placed = app
        .post("/api/v1/checkout/orders")
        .header("X-Cart-Token", token.clone())
        .json(body)
        .await;
    placed
        .assert_created()
        .assert_json_path("data.payment_status", "unpaid")
        .assert_json_path("data.status", "pending")
        .assert_json_path("data.payment_method_code", "bank_transfer")
        .assert_json_path("data.coupon_code", "API10")
        .assert_json_path("data.requires_payment", false);
    assert_eq!(placed.json()["data"]["total_cents"].as_i64().unwrap(), quote_total);
    assert_eq!(placed.json()["data"]["items"].as_array().unwrap().len(), 1);
    assert!(placed.json()["data"]["checkout_url"].is_null());

    // Cart is cleared after placement; placing again is rejected.
    app.get("/api/v1/cart")
        .header("X-Cart-Token", token.clone())
        .await
        .assert_ok()
        .assert_json_path("data.item_count", 0);
    app.post("/api/v1/checkout/orders")
        .header("X-Cart-Token", token)
        .json(json!({ "name": "Taylor", "email": "taylor@example.com" }))
        .await
        .assert_unprocessable()
        .assert_json_path("error.code", "cart_empty");
}

#[laravel::test(app = stripe_app)]
async fn api_checkout_stripe_returns_checkout_url(app: Application) {
    let category = make_category("api-stripe").await;
    let product = make_product(category.id, "api-stripe-widget", 3_000, 5).await;
    let created = app.post("/api/v1/cart").await;
    created.assert_created();
    let token = created.json()["data"]["cart_token"].as_str().unwrap().to_string();
    app.post("/api/v1/cart/items")
        .header("X-Cart-Token", token.clone())
        .json(json!({ "product_id": product.id, "quantity": 1 }))
        .await
        .assert_ok();

    let http = client::fake().with(
        "api.stripe.com/*",
        json!({
            "id": "cs_test_api",
            "url": "https://checkout.stripe.com/c/pay/cs_test_api",
            "payment_intent": "pi_test_api"
        }),
    );
    let placed = app
        .post("/api/v1/checkout/orders")
        .header("X-Cart-Token", token)
        .json(json!({
            "name": "Taylor", "email": "taylor@example.com",
            "line1": "1 Main St", "city": "Austin", "postal_code": "78701", "country": "US",
            "payment_method": "stripe"
        }))
        .await;
    placed
        .assert_created()
        .assert_json_path("data.requires_payment", true)
        .assert_json_path("data.checkout_url", "https://checkout.stripe.com/c/pay/cs_test_api")
        .assert_json_path("data.payment_method_code", "stripe")
        .assert_json_path("data.payment_status", "unpaid");
    let number = placed.json()["data"]["number"].as_str().unwrap().to_string();
    let order = Order::query()
        .filter(Order::number.eq(number))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(order.stripe_checkout_session_id.as_deref(), Some("cs_test_api"));
    assert_eq!(order.stripe_payment_intent_id.as_deref(), Some("pi_test_api"));
    http.assert_sent(|request| {
        request.method() == laravel::http::Method::POST && request.url().contains("api.stripe.com/v1/checkout/sessions")
    });
}

#[laravel::test(app = stripe_app)]
async fn api_checkout_stripe_failure_restores_cart(app: Application) {
    let category = make_category("api-stripe-fail").await;
    let product = make_product(category.id, "api-stripe-fail-widget", 3_000, 5).await;
    let created = app.post("/api/v1/cart").await;
    created.assert_created();
    let token = created.json()["data"]["cart_token"].as_str().unwrap().to_string();
    app.post("/api/v1/cart/items")
        .header("X-Cart-Token", token.clone())
        .json(json!({ "product_id": product.id, "quantity": 2 }))
        .await
        .assert_ok();

    let _http = client::fake().with(
        "api.stripe.com/*",
        client::response()
            .status(402)
            .json(json!({ "error": { "message": "nope" } })),
    );
    let failed = app
        .post("/api/v1/checkout/orders")
        .header("X-Cart-Token", token.clone())
        .json(json!({
            "name": "Taylor", "email": "taylor@example.com",
            "line1": "1 Main St", "city": "Austin", "postal_code": "78701", "country": "US",
            "payment_method": "stripe"
        }))
        .await;
    assert_eq!(failed.status(), 502);
    failed.assert_json_path("error.code", "payment_gateway_error");

    // Cart restored with its items; the attempted order is cancelled/failed.
    app.get("/api/v1/cart")
        .header("X-Cart-Token", token)
        .await
        .assert_ok()
        .assert_json_path("data.item_count", 2);
    let order = Order::query()
        .filter(Order::customer_email.eq("taylor@example.com"))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(order.payment_status, "failed");
    assert_eq!(order.status, "cancelled");
    assert!(order.stock_released);
    let refreshed = Product::find(product.id).await.unwrap().unwrap();
    assert_eq!(refreshed.stock, 5);
}
