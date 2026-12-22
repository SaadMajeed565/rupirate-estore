use app::inventory::{self, Pool};
use app::models::{
    AdminNotification, Category, Coupon, DownloadEntitlement, Order, OrderItem, Product, TaxCategory, TaxRate, User,
};
use app::notifications::LowStock;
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

async fn make_product(slug: &str, price_cents: i64, stock: i64, threshold: i64) -> Product {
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
        stock,
        sku: Some(format!("SKU-{slug}")),
        image_url: None::<String>,
        meta_title: None::<String>,
        meta_description: None::<String>,
        meta_keywords: None::<String>,
        weight_grams: Some(100_i64),
        low_stock_threshold: threshold,
        is_featured: false,
        is_active: true,
    })
    .await
    .unwrap()
}

#[test]
fn discount_allocation_is_proportional_and_exact() {
    // Largest remainder: allocations always sum to the discount.
    assert_eq!(
        app::store_context::allocate_discount(&[100, 100, 100], 100),
        vec![34, 33, 33]
    );
    assert_eq!(
        app::store_context::allocate_discount(&[6_000, 4_000], 1_000),
        vec![600, 400]
    );
    assert_eq!(
        app::store_context::allocate_discount(&[333, 333, 334], 100),
        vec![33, 33, 34]
    );
    // Clamped to the subtotal, never negative, zero lines get nothing.
    assert_eq!(app::store_context::allocate_discount(&[500, 0], 900), vec![500, 0]);
    assert_eq!(app::store_context::allocate_discount(&[500, 500], 0), vec![0, 0]);
    assert_eq!(
        app::store_context::discounted_line_totals(&[6_000, 4_000], 1_000),
        vec![5_400, 3_600]
    );
}

#[laravel::test]
async fn tax_is_computed_after_coupon_discount_allocation(app: Application) {
    let taxed = make_product("taxed-widget", 6_000, 10, 5).await;
    let untaxed = make_product("plain-widget", 4_000, 10, 5).await;
    let tax_category = create!(TaxCategory {
        name: "Standard".to_string(),
        code: "standard".to_string(),
        description: None::<String>,
    })
    .await
    .unwrap();
    create!(TaxRate {
        tax_category_id: tax_category.id,
        name: "PK tax".to_string(),
        percent_basis_points: 2000_i64,
        country: Some("PK".to_string()),
        state: None::<String>,
        postcode: None::<String>,
        is_active: true,
        position: 0_i64,
    })
    .await
    .unwrap();
    Product::query()
        .filter(Product::id.eq(taxed.id))
        .update()
        .tax_category_id(Some(tax_category.id))
        .await
        .unwrap();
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

    let add = app
        .post("/cart")
        .form([("product_id", taxed.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let add = app
        .post("/cart")
        .with_cookies_from(&add)
        .form([("product_id", untaxed.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let coupon = app
        .post("/cart/coupon")
        .with_cookies_from(&add)
        .form([("code", "SAVE10")])
        .await;
    coupon.assert_redirect_to("/cart");

    // Cart estimate already taxes the discounted line: 20% of 5,400.
    let cart_page = app.get("/cart").with_cookies_from(&coupon).await;
    cart_page.assert_ok();

    let checkout = app
        .post("/checkout")
        .with_cookies_from(&coupon)
        .form([
            ("name", "Saad"),
            ("email", "saad@example.com"),
            ("line1", "1 Main St"),
            ("city", "Lahore"),
            ("postal_code", "54000"),
            ("country", "PK"),
            ("payment_method", "manual"),
        ])
        .await;
    checkout.assert_redirect_contains("/checkout/thanks?order=RS-");

    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.subtotal_cents, 10_000);
    assert_eq!(order.discount_cents, 1_000);
    // 10% coupon allocates 600 to the taxed line: tax is 20% of 5,400,
    // not 20% of the pre-discount 6,000.
    assert_eq!(order.tax_cents, 1_080);
    assert_eq!(
        order.total_cents,
        order.subtotal_cents - order.discount_cents + order.shipping_cents + order.tax_cents
    );
    let items = OrderItem::query().get().await.unwrap();
    let taxed_item = items.iter().find(|item| item.product_id == Some(taxed.id)).unwrap();
    assert_eq!(taxed_item.tax_cents, 1_080);
    let untaxed_item = items.iter().find(|item| item.product_id == Some(untaxed.id)).unwrap();
    assert_eq!(untaxed_item.tax_cents, 0);
}

#[laravel::test]
async fn download_proxy_enforces_limit_and_signature(app: Application) {
    let customer = make_user("customer").await;
    let other = make_user("customer").await;
    let order = create!(Order {
        number: "RS-9001".to_string(),
        user_id: Some(customer.id),
        customer_name: customer.name.clone(),
        customer_email: customer.email.clone(),
        status: "completed".to_string(),
        payment_status: "paid".to_string(),
        currency: "USD".to_string(),
        subtotal_cents: 1000_i64,
        shipping_cents: 0_i64,
        total_cents: 1000_i64,
    })
    .await
    .unwrap();
    let entitlement = create!(DownloadEntitlement {
        order_id: order.id,
        order_item_id: None::<i64>,
        user_id: Some(customer.id),
        customer_email: customer.email.clone(),
        product_id: None::<i64>,
        product_download_id: None::<i64>,
        name: "Guide PDF".to_string(),
        url: "https://files.example.com/guide.pdf".to_string(),
        downloads_limit: Some(2_i64),
        downloads_used: 0_i64,
    })
    .await
    .unwrap();

    let signed = laravel::url::temporary_signed_route(
        app::http::handlers::account::download_file,
        30.minutes(),
        entitlement.id,
    )
    .unwrap();
    let path = signed.split("localhost").last().unwrap_or(&signed).to_string();
    let path = if path.starts_with("http") {
        path.splitn(4, '/').nth(3).map(|rest| format!("/{rest}")).unwrap()
    } else {
        path
    };

    // Unsigned and tampered links are refused before any use is claimed.
    app.get(format!("/account/downloads/{}/file", entitlement.id))
        .acting_as(&customer)
        .await
        .assert_forbidden();
    app.get(format!("{path}x"))
        .acting_as(&customer)
        .await
        .assert_forbidden();
    // Another customer cannot use the owner's signed link.
    app.get(&path).acting_as(&other).await.assert_not_found();
    assert_eq!(
        DownloadEntitlement::find(entitlement.id)
            .await
            .unwrap()
            .unwrap()
            .downloads_used,
        0
    );

    // Two signed downloads claim both uses and redirect to the file.
    for expected_used in [1, 2] {
        app.get(&path)
            .acting_as(&customer)
            .await
            .assert_redirect_to("https://files.example.com/guide.pdf");
        assert_eq!(
            DownloadEntitlement::find(entitlement.id)
                .await
                .unwrap()
                .unwrap()
                .downloads_used,
            expected_used
        );
    }
    // The third is refused at the limit and claims nothing.
    app.get(&path)
        .acting_as(&customer)
        .await
        .assert_redirect_to("/account/downloads");
    assert_eq!(
        DownloadEntitlement::find(entitlement.id)
            .await
            .unwrap()
            .unwrap()
            .downloads_used,
        2
    );
}

#[laravel::test]
async fn low_stock_alerts_once_per_crossing(app: Application) {
    let admin = make_user("admin").await;
    let notifications = notification::fake();
    let product = make_product("crossing-widget", 2000, 10, 5).await;
    let pool = Pool::product(product.id);
    let source = inventory::ensure_default_source().await.unwrap();

    // Cross below the threshold: one alert.
    inventory::adjust(source.id, pool, -6, Some("test".to_string()))
        .await
        .unwrap();
    notifications.assert_sent_times::<LowStock>(1);
    assert_eq!(AdminNotification::query().count().await.unwrap(), 1);

    // Further reductions while below: no repeat alert.
    inventory::adjust(source.id, pool, -1, Some("test".to_string()))
        .await
        .unwrap();
    inventory::adjust(source.id, pool, -1, Some("test".to_string()))
        .await
        .unwrap();
    notifications.assert_sent_times::<LowStock>(1);
    assert_eq!(AdminNotification::query().count().await.unwrap(), 1);

    // Recover above the threshold, then cross again: a second alert.
    inventory::adjust(source.id, pool, 10, Some("restock".to_string()))
        .await
        .unwrap();
    notifications.assert_sent_times::<LowStock>(1);
    inventory::adjust(source.id, pool, -8, Some("test".to_string()))
        .await
        .unwrap();
    notifications.assert_sent_times::<LowStock>(2);
    assert_eq!(AdminNotification::query().count().await.unwrap(), 2);
    let _ = admin;
    let _ = app;
}

#[laravel::test]
async fn public_pages_serve_full_body_on_cache_hits(app: Application) {
    // Regression: cache_response appended after the Inertia middleware
    // stored empty bodies, so every cache hit was a blank page.
    let _product = make_product("cache-widget", 2000, 10, 5).await;
    for _ in 0..3 {
        app.get("/").await.assert_ok().assert_see("cache-widget");
        app.get("/products").await.assert_ok().assert_see("cache-widget");
    }
}
