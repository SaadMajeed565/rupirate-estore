use app::inventory::{self, Pool};
use app::models::{
    Category, Channel, InventoryItem, InventoryReservation, InventorySource, InventorySourceChannel, Order, Product,
    StockMovement, User,
};
use app::notifications::LowStock;
use laravel::mail;
use laravel::model::create;
use laravel::notification;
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

async fn make_product(slug: &str, stock: i64, backorder_policy: &str, threshold: i64) -> Product {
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
        price_cents: 2000_i64,
        compare_at_price_cents: None::<i64>,
        stock,
        sku: Some(format!("SKU-{slug}")),
        image_url: None::<String>,
        meta_title: None::<String>,
        meta_description: None::<String>,
        meta_keywords: None::<String>,
        weight_grams: Some(100_i64),
        low_stock_threshold: threshold,
        backorder_policy: backorder_policy.to_string(),
        is_featured: false,
        is_active: true,
    })
    .await
    .unwrap()
}

async fn make_source(code: &str, priority: i64, is_default: bool) -> InventorySource {
    create!(InventorySource {
        name: format!("Warehouse {code}"),
        code: code.to_string(),
        address: Some("1 Depot Road".to_string()),
        country: Some("PK".to_string()),
        priority,
        is_default,
        is_active: true,
    })
    .await
    .unwrap()
}

async fn checkout_one(app: &Application, product: &Product, quantity: i64) -> Order {
    let add = app
        .post("/cart")
        .form([
            ("product_id", product.id.to_string()),
            ("quantity", quantity.to_string()),
        ])
        .await;
    let _mail = mail::fake();
    app.post("/checkout")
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
async fn admin_manages_sources_adjustments_and_transfers(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let product = make_product("widget", 10, "deny", 5).await;
    let channel = create!(Channel {
        name: "PK store".to_string(),
        code: "pk".to_string(),
        hostname: None::<String>,
        default_locale_code: Some("en".to_string()),
        default_currency_code: None::<String>,
        root_category_id: None::<i64>,
        is_default: false,
        is_active: true,
    })
    .await
    .unwrap();

    app.get("/admin/inventory")
        .acting_as(&customer)
        .await
        .assert_forbidden();
    app.post("/admin/inventory/sources")
        .acting_as(&customer)
        .form([("name", "Nope"), ("code", "nope")])
        .await
        .assert_forbidden();

    app.post("/admin/inventory/sources")
        .acting_as(&admin)
        .form([
            ("name", "Karachi depot"),
            ("code", "khi"),
            ("country", "pk"),
            ("priority", "1"),
            ("is_active", "1"),
            ("channel_ids[0]", &channel.id.to_string()),
        ])
        .await
        .assert_redirect_to("/admin/inventory?tab=sources");
    let khi = InventorySource::query()
        .filter(InventorySource::code.eq("khi".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(khi.country.as_deref(), Some("PK"));
    assert_eq!(
        InventorySourceChannel::query()
            .filter(InventorySourceChannel::inventory_source_id.eq(khi.id))
            .count()
            .await
            .unwrap(),
        1
    );

    // Existing stock materializes into the default source; set Karachi to 4
    // on top, then transfer 3 back.
    let default = inventory::ensure_default_source().await.unwrap();
    assert_eq!(inventory::available(Pool::product(product.id)).await.unwrap(), 10);

    app.post("/admin/inventory/adjust")
        .acting_as(&admin)
        .form([
            ("inventory_source_id", khi.id.to_string()),
            ("product_id", product.id.to_string()),
            ("quantity", "4".to_string()),
            ("mode", "set".to_string()),
            ("reason", "opening count".to_string()),
        ])
        .await
        .assert_redirect_to("/admin/inventory?tab=stock");
    assert_eq!(Product::find(product.id).await.unwrap().unwrap().stock, 14);

    app.post("/admin/inventory/transfer")
        .acting_as(&admin)
        .form([
            ("from_source_id", khi.id.to_string()),
            ("to_source_id", default.id.to_string()),
            ("product_id", product.id.to_string()),
            ("quantity", "3".to_string()),
        ])
        .await
        .assert_redirect_to("/admin/inventory?tab=stock");
    let khi_item = inventory::item_for(khi.id, Pool::product(product.id)).await.unwrap();
    assert_eq!(khi_item.quantity, 1);
    assert_eq!(Product::find(product.id).await.unwrap().unwrap().stock, 14);

    let kinds: Vec<String> = StockMovement::query()
        .order_by(StockMovement::id.asc())
        .get()
        .await
        .unwrap()
        .into_iter()
        .map(|movement| movement.kind)
        .collect();
    assert_eq!(kinds, vec!["adjust", "transfer_out", "transfer_in"]);

    app.get("/admin/inventory")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Inventory/Index")
        .has("sources")
        .has("rows")
        .has("movements");
}

#[laravel::test]
async fn checkout_splits_reservation_by_priority_and_payment_deducts(app: Application) {
    let admin = make_user("admin").await;
    let product = make_product("split-widget", 0, "deny", 0).await;
    let first = make_source("first", 0, true).await;
    let second = make_source("second", 1, false).await;
    inventory::set_quantity(first.id, Pool::product(product.id), 2, None)
        .await
        .unwrap();
    inventory::set_quantity(second.id, Pool::product(product.id), 5, None)
        .await
        .unwrap();
    assert_eq!(Product::find(product.id).await.unwrap().unwrap().stock, 7);

    let order = checkout_one(&app, &product, 4).await;
    let reservations = InventoryReservation::query()
        .filter(InventoryReservation::order_id.eq(order.id))
        .order_by(InventoryReservation::id.asc())
        .get()
        .await
        .unwrap();
    assert_eq!(reservations.len(), 2);
    assert_eq!(reservations[0].quantity, 2);
    assert_eq!(reservations[1].quantity, 2);
    assert!(
        reservations
            .iter()
            .all(|r| r.status == "reserved" && r.expires_at.is_some())
    );
    // Available drops, on-hand does not until payment.
    assert_eq!(Product::find(product.id).await.unwrap().unwrap().stock, 3);
    assert_eq!(
        inventory::item_for(first.id, Pool::product(product.id))
            .await
            .unwrap()
            .quantity,
        2
    );

    app.post(format!("/admin/orders/{}", order.id))
        .acting_as(&admin)
        .form([("status", "processing"), ("payment_status", "paid"), ("notes", "")])
        .await
        .assert_redirect();
    let first_item = inventory::item_for(first.id, Pool::product(product.id)).await.unwrap();
    let second_item = inventory::item_for(second.id, Pool::product(product.id)).await.unwrap();
    assert_eq!((first_item.quantity, first_item.reserved), (0, 0));
    assert_eq!((second_item.quantity, second_item.reserved), (3, 0));
    assert_eq!(Product::find(product.id).await.unwrap().unwrap().stock, 3);
    assert_eq!(
        InventoryReservation::query()
            .filter(
                InventoryReservation::order_id.eq(order.id) & InventoryReservation::status.eq("deducted".to_string())
            )
            .count()
            .await
            .unwrap(),
        2
    );
}

#[laravel::test]
async fn cancel_and_expiry_release_reservations(app: Application) {
    let admin = make_user("admin").await;
    let product = make_product("release-widget", 6, "deny", 0).await;

    let order = checkout_one(&app, &product, 2).await;
    assert_eq!(Product::find(product.id).await.unwrap().unwrap().stock, 4);
    app.post(format!("/admin/orders/{}", order.id))
        .acting_as(&admin)
        .form([("status", "cancelled"), ("payment_status", "unpaid"), ("notes", "")])
        .await
        .assert_redirect();
    assert_eq!(Product::find(product.id).await.unwrap().unwrap().stock, 6);
    assert_eq!(
        InventoryReservation::query()
            .filter(InventoryReservation::status.eq("released".to_string()))
            .count()
            .await
            .unwrap(),
        1
    );

    // A second order whose reservation TTL has passed expires and cancels.
    let stale = checkout_one(&app, &product, 3).await;
    assert_eq!(Product::find(product.id).await.unwrap().unwrap().stock, 3);
    InventoryReservation::query()
        .filter(InventoryReservation::order_id.eq(stale.id))
        .update()
        .expires_at(Some(laravel::now().minus(1.hours()).timestamp()))
        .await
        .unwrap();
    assert_eq!(inventory::expire_reservations().await.unwrap(), 1);
    assert_eq!(Product::find(product.id).await.unwrap().unwrap().stock, 6);
    let stale = Order::find(stale.id).await.unwrap().unwrap();
    assert_eq!(stale.status, "cancelled");
    assert_eq!(
        InventoryReservation::query()
            .filter(InventoryReservation::status.eq("expired".to_string()))
            .count()
            .await
            .unwrap(),
        1
    );
}

#[laravel::test]
async fn backorders_sell_past_zero_and_low_stock_notifies_admins(app: Application) {
    let admin = make_user("admin").await;
    let notifications = notification::fake();
    let product = make_product("backorder-widget", 1, "notify", 5).await;

    let order = checkout_one(&app, &product, 3).await;
    assert_eq!(order.payment_status, "unpaid");
    // 1 on hand, 3 reserved: available is the owed quantity.
    assert_eq!(Product::find(product.id).await.unwrap().unwrap().stock, -2);
    let item = InventoryItem::query()
        .filter(InventoryItem::product_id.eq(product.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!((item.quantity, item.reserved), (1, 3));

    notifications.assert_sent_to_where::<LowStock>(&admin, |sent| {
        sent.queued() && sent.notification().available == -2 && sent.notification().threshold == 5
    });

    // Deny policy still blocks past zero.
    let denied = make_product("denied-widget", 0, "deny", 0).await;
    app.post("/cart")
        .form([("product_id", denied.id.to_string()), ("quantity", "1".to_string())])
        .await
        .assert_redirect_contains("/products/");
    assert_eq!(
        app::models::CartItem::query()
            .filter(app::models::CartItem::product_id.eq(denied.id))
            .count()
            .await
            .unwrap(),
        0
    );
}
