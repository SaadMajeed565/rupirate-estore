use app::models::{
    Category, Channel, ChannelProduct, Order, OrderItem, Product, ProductTranslation, StoreCurrency, StoreLocale,
    StoreSetting, TaxCategory, TaxRate, User,
};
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

async fn make_category() -> Category {
    create!(Category {
        parent_id: None::<i64>,
        name: "Clothing".to_string(),
        slug: "clothing".to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap()
}

async fn make_product(category_id: i64, slug: &str, price_cents: i64) -> Product {
    create!(Product {
        category_id,
        brand_id: None::<i64>,
        product_type: "simple".to_string(),
        attribute_family_id: None::<i64>,
        tax_category_id: None::<i64>,
        name: "Trail Shirt".to_string(),
        slug: slug.to_string(),
        description: Some("A shirt".to_string()),
        price_cents,
        compare_at_price_cents: None::<i64>,
        stock: 10_i64,
        sku: None::<String>,
        image_url: None::<String>,
        meta_title: None::<String>,
        meta_description: None::<String>,
        meta_keywords: None::<String>,
        weight_grams: None::<i64>,
        is_featured: false,
        is_active: true,
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn admin_manages_channels_locales_currencies_and_tax(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;

    for path in ["/admin/channels", "/admin/locales", "/admin/currencies", "/admin/tax"] {
        app.get(path).acting_as(&customer).await.assert_forbidden();
    }
    for path in [
        "/admin/markets?tab=channels",
        "/admin/markets?tab=locales",
        "/admin/markets?tab=currencies",
        "/admin/tax",
    ] {
        app.get(path).acting_as(&admin).await.assert_ok();
    }

    // Defaults are seeded on first admin visit.
    assert_eq!(StoreLocale::query().count().await.unwrap(), 1);
    assert_eq!(StoreCurrency::query().count().await.unwrap(), 1);
    assert_eq!(Channel::query().count().await.unwrap(), 1);

    app.post("/admin/locales")
        .acting_as(&admin)
        .json(json!({ "code": "ur", "name": "Urdu", "is_active": true }))
        .await
        .assert_redirect_to("/admin/markets?tab=locales");
    let urdu = StoreLocale::query()
        .filter(StoreLocale::code.eq("ur".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(urdu.direction, "rtl");

    // Invalid locale code and exchange rate are rejected, nothing created.
    app.post("/admin/locales")
        .acting_as(&admin)
        .json(json!({ "code": "not a locale!", "name": "Bad" }))
        .await;
    assert_eq!(StoreLocale::query().count().await.unwrap(), 2);

    app.post("/admin/currencies")
        .acting_as(&admin)
        .json(json!({ "code": "EUR", "name": "Euro", "symbol": "€", "exchange_rate": "0.5", "is_active": true }))
        .await
        .assert_redirect_to("/admin/markets?tab=currencies");
    app.post("/admin/currencies")
        .acting_as(&admin)
        .json(json!({ "code": "GBP", "name": "Pound", "symbol": "£", "exchange_rate": "banana" }))
        .await;
    assert_eq!(StoreCurrency::query().count().await.unwrap(), 2);

    app.post("/admin/channels")
        .acting_as(&admin)
        .json(json!({
            "name": "Pakistan store",
            "code": "pk",
            "hostname": "https://pk.example.com:8443/shop",
            "default_locale_code": "ur",
            "default_currency_code": "EUR",
            "is_active": true
        }))
        .await
        .assert_redirect_to("/admin/markets?tab=channels");
    let channel = Channel::query()
        .filter(Channel::code.eq("pk".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(channel.hostname.as_deref(), Some("pk.example.com"));

    app.post("/admin/tax")
        .acting_as(&admin)
        .json(json!({
            "name": "Standard",
            "code": "standard",
            "rates": [
                { "name": "US tax", "percent": "10", "country": "US", "is_active": true },
                { "name": "Texas tax", "percent": "8.25", "country": "US", "state": "TX", "is_active": true },
                { "name": "", "percent": "", "is_active": true }
            ]
        }))
        .await
        .assert_redirect_to("/admin/tax");
    let rates = TaxRate::query().order_by(TaxRate::position.asc()).get().await.unwrap();
    assert_eq!(rates.len(), 2);
    assert_eq!(rates[1].percent_basis_points, 825);
}

#[laravel::test]
async fn channel_hostname_controls_visibility_and_locale(app: Application) {
    let category = make_category().await;
    let product = make_product(category.id, "trail-shirt", 4000).await;
    let open_product = make_product(category.id, "open-shirt", 3000).await;

    let channel = create!(Channel {
        name: "Pakistan store".to_string(),
        code: "pk".to_string(),
        hostname: Some("pk.example.com".to_string()),
        default_locale_code: Some("ur".to_string()),
        default_currency_code: None::<String>,
        root_category_id: None::<i64>,
        is_default: false,
        is_active: true,
    })
    .await
    .unwrap();
    create!(StoreLocale {
        code: "ur".to_string(),
        name: "Urdu".to_string(),
        direction: "rtl".to_string(),
        is_default: false,
        is_active: true,
        position: 1_i64,
    })
    .await
    .unwrap();
    create!(ChannelProduct {
        channel_id: channel.id,
        product_id: product.id,
    })
    .await
    .unwrap();
    create!(ProductTranslation {
        product_id: product.id,
        locale_code: "ur".to_string(),
        name: Some("Urdu Shirt Name".to_string()),
        description: None::<String>,
    })
    .await
    .unwrap();

    // Default channel: assigned product hidden, unassigned visible, page 404s.
    let listing = app.get("/products").await;
    listing.assert_ok();
    listing.assert_see("open-shirt");
    assert!(!format!("{:?}", listing).contains("trail-shirt"));
    app.get("/products/trail-shirt").await.assert_not_found();
    app.get(format!("/products/{}", open_product.slug)).await.assert_ok();

    // Channel hostname: product visible with the channel locale translation.
    let channel_listing = app.get("/products").header("Host", "pk.example.com").await;
    channel_listing.assert_ok();
    channel_listing.assert_see("Urdu Shirt Name");
    app.get("/products/trail-shirt")
        .header("Host", "pk.example.com")
        .await
        .assert_ok();
}

#[laravel::test]
async fn checkout_snapshots_currency_tax_channel_and_locale(app: Application) {
    let category = make_category().await;
    let mut product = make_product(category.id, "taxed-shirt", 10_000).await;

    create!(StoreCurrency {
        code: "EUR".to_string(),
        name: "Euro".to_string(),
        symbol: "€".to_string(),
        exchange_rate: "0.5".to_string(),
        is_base: false,
        is_active: true,
        position: 1_i64,
    })
    .await
    .unwrap();
    create!(StoreLocale {
        code: "ur".to_string(),
        name: "Urdu".to_string(),
        direction: "rtl".to_string(),
        is_default: false,
        is_active: true,
        position: 1_i64,
    })
    .await
    .unwrap();
    let tax_category = create!(TaxCategory {
        name: "Standard".to_string(),
        code: "standard".to_string(),
        description: None::<String>,
    })
    .await
    .unwrap();
    for (name, basis_points, state) in [("US tax", 1000_i64, None), ("Texas tax", 2000_i64, Some("TX"))] {
        create!(TaxRate {
            tax_category_id: tax_category.id,
            name: name.to_string(),
            percent_basis_points: basis_points,
            country: Some("US".to_string()),
            state: state.map(str::to_string),
            postcode: None::<String>,
            is_active: true,
            position: 0_i64,
        })
        .await
        .unwrap();
    }
    Product::query()
        .filter(Product::id.eq(product.id))
        .update()
        .tax_category_id(Some(tax_category.id))
        .await
        .unwrap();
    product.tax_category_id = Some(tax_category.id);

    let prefs = app
        .post("/preferences")
        .form([
            ("locale_code", "ur"),
            ("currency_code", "EUR"),
            ("redirect_to", "/products"),
        ])
        .await;
    prefs.assert_redirect_to("/products");

    let add = app
        .post("/cart")
        .with_cookies_from(&prefs)
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;

    let checkout = app
        .post("/checkout")
        .with_cookies_from(&add)
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("line1", "1 Main St"),
            ("city", "Austin"),
            ("state", "TX"),
            ("postal_code", "78701"),
            ("country", "US"),
            ("payment_method", "manual"),
        ])
        .await;
    checkout.assert_redirect_contains("/checkout/thanks?order=RS-");

    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.currency, "USD"); // base currency is the source of truth
    assert_eq!(order.subtotal_cents, 10_000);
    assert_eq!(order.tax_cents, 2_000); // Texas 20% beats US 10% (most specific)
    assert!(!order.tax_inclusive);
    assert_eq!(order.shipping_cents, 0); // over the free-shipping threshold
    assert_eq!(order.total_cents, 12_000);
    assert_eq!(order.display_currency.as_deref(), Some("EUR"));
    assert_eq!(order.exchange_rate.as_deref(), Some("0.5"));
    assert_eq!(order.display_subtotal_cents, Some(5_000));
    assert_eq!(order.display_tax_cents, Some(1_000));
    assert_eq!(order.display_total_cents, Some(6_000));
    assert_eq!(order.locale_code.as_deref(), Some("ur"));
    assert!(order.channel_id.is_some());

    let item = OrderItem::query().first().await.unwrap().unwrap();
    assert_eq!(item.tax_cents, 2_000);
    assert_eq!(item.tax_rate_basis_points, Some(2000));
}

#[laravel::test]
async fn tax_inclusive_prices_extract_tax_without_growing_total(app: Application) {
    let category = make_category().await;
    let product = make_product(category.id, "inclusive-shirt", 10_000).await;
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
        percent_basis_points: 2500_i64,
        country: Some("PK".to_string()),
        state: None::<String>,
        postcode: None::<String>,
        is_active: true,
        position: 0_i64,
    })
    .await
    .unwrap();
    Product::query()
        .filter(Product::id.eq(product.id))
        .update()
        .tax_category_id(Some(tax_category.id))
        .await
        .unwrap();
    StoreSetting::set("tax_inclusive_prices", "1").await.unwrap();

    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let checkout = app
        .post("/checkout")
        .with_cookies_from(&add)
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
    assert!(order.tax_inclusive);
    assert_eq!(order.tax_cents, 2_000); // 25% extracted from 100.00
    assert_eq!(order.total_cents, 10_000);
}

#[test]
fn conversion_rounds_half_up_to_minor_unit() {
    assert_eq!(app::store_context::convert_with_rate(101, "USD", "EUR", "0.5"), 51);
    assert_eq!(app::store_context::convert_with_rate(100, "USD", "EUR", "0.5"), 50);
    assert_eq!(app::store_context::convert_with_rate(100, "USD", "USD", "0.5"), 100);
    assert_eq!(app::store_context::line_tax_cents(10_000, 825, false), 825);
    assert_eq!(app::store_context::line_tax_cents(10_000, 2500, true), 2_000);
}
