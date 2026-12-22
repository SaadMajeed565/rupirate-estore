use app::models::{
    AttributeOption, CartItem, CatalogAttribute, Category, DownloadEntitlement, Order, Product, ProductComponent,
    ProductDownload, ProductRelation, ProductVariant, User,
};
use app::variants;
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

async fn make_category() -> Category {
    create!(Category {
        parent_id: None::<i64>,
        name: "Catalog".to_string(),
        slug: "catalog".to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap()
}

async fn make_product(category_id: i64, product_type: &str, slug: &str, price_cents: i64, stock: i64) -> Product {
    create!(Product {
        category_id,
        brand_id: None::<i64>,
        product_type: product_type.to_string(),
        attribute_family_id: None::<i64>,
        name: slug.replace('-', " "),
        slug: slug.to_string(),
        description: Some("A product".to_string()),
        price_cents,
        compare_at_price_cents: None::<i64>,
        stock,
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

async fn add_component(product_id: i64, component_product_id: i64, kind: &str, quantity: i64) {
    create!(ProductComponent {
        product_id,
        component_product_id,
        kind: kind.to_string(),
        quantity,
        is_required: true,
        position: 0_i64,
    })
    .await
    .unwrap();
}

#[laravel::test]
async fn grouped_product_adds_chosen_components(app: Application) {
    let category = make_category().await;
    let grouped = make_product(category.id, "grouped", "desk-set", 0, 0).await;
    let lamp = make_product(category.id, "simple", "lamp", 3000, 10).await;
    let mat = make_product(category.id, "simple", "desk-mat", 1500, 10).await;
    add_component(grouped.id, lamp.id, "grouped", 1).await;
    add_component(grouped.id, mat.id, "grouped", 2).await;

    // Choose 2 lamps and no mats: only the lamp lands in the cart.
    let add = app
        .post("/cart")
        .json(json!({
            "product_id": grouped.id,
            "quantity": 1,
            "components": [
                { "product_id": lamp.id, "quantity": 2 },
                { "product_id": mat.id, "quantity": 0 }
            ]
        }))
        .await;
    add.assert_redirect_to("/cart");

    let items = CartItem::query().get().await.unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].product_id, lamp.id);
    assert_eq!(items[0].quantity, 2);
    assert_eq!(items[0].unit_price_cents, 3000);
}

#[laravel::test]
async fn bundle_purchase_reserves_component_stock(app: Application) {
    let category = make_category().await;
    let bundle = make_product(category.id, "bundle", "starter-bundle", 5000, 0).await;
    let keyboard = make_product(category.id, "simple", "keyboard", 4000, 10).await;
    let mouse = make_product(category.id, "simple", "mouse", 2000, 3).await;
    add_component(bundle.id, keyboard.id, "bundle", 2).await;
    add_component(bundle.id, mouse.id, "bundle", 1).await;

    let add = app
        .post("/cart")
        .form([("product_id", bundle.id.to_string()), ("quantity", "2".to_string())])
        .await;
    add.assert_redirect_contains("/products/starter-bundle");
    let items = CartItem::query().get().await.unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].product_id, bundle.id);
    assert_eq!(items[0].unit_price_cents, 5000);
    assert_eq!(items[0].quantity, 2);

    let fake = mail::fake();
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
    checkout.assert_redirect_contains("/checkout/thanks?order=RS-");
    let _ = fake;

    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.subtotal_cents, 10000);
    // Component stock decremented per bundle; the bundle's own stock is untouched.
    assert_eq!(Product::find(keyboard.id).await.unwrap().unwrap().stock, 6);
    assert_eq!(Product::find(mouse.id).await.unwrap().unwrap().stock, 1);
    assert_eq!(Product::find(bundle.id).await.unwrap().unwrap().stock, 0);
}

#[laravel::test]
async fn downloadable_checkout_needs_no_shipping_and_grants_entitlement(app: Application) {
    let category = make_category().await;
    let customer = make_user("customer").await;
    let ebook = make_product(category.id, "downloadable", "rust-ebook", 2000, 0).await;
    create!(ProductDownload {
        product_id: ebook.id,
        name: "Ebook PDF".to_string(),
        url: "https://files.example.com/ebook.pdf".to_string(),
        downloads_limit: Some(5_i64),
        position: 0_i64,
    })
    .await
    .unwrap();

    let add = app
        .post("/cart")
        .acting_as(&customer)
        .form([("product_id", ebook.id.to_string()), ("quantity", "1".to_string())])
        .await;
    add.assert_redirect_contains("/products/rust-ebook");

    // No shipping address fields at all: nothing needs shipping.
    let fake = mail::fake();
    let checkout = app
        .post("/checkout")
        .acting_as(&customer)
        .with_cookies_from(&add)
        .form([
            ("name", "Taylor"),
            ("email", customer.email.as_str()),
            ("use_saved_address", "0"),
        ])
        .await;
    checkout.assert_redirect_contains("/checkout/thanks?order=RS-");
    let _ = fake;

    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.shipping_cents, 0);
    assert_eq!(order.total_cents, 2000);
    // Offline payment: pending/unpaid, and downloads stay locked until
    // payment is confirmed.
    assert_eq!(order.status, "pending");
    assert_eq!(order.payment_status, "unpaid");
    assert_eq!(DownloadEntitlement::query().count().await.unwrap(), 0);

    let admin = make_user("admin").await;
    app.post(format!("/admin/orders/{}", order.id))
        .acting_as(&admin)
        .form([("status", "processing"), ("payment_status", "paid")])
        .await
        .assert_redirect_contains(&format!("/admin/orders/{}", order.id));

    let entitlements = DownloadEntitlement::query().get().await.unwrap();
    assert_eq!(entitlements.len(), 1);
    assert_eq!(entitlements[0].name, "Ebook PDF");
    assert_eq!(entitlements[0].downloads_limit, Some(5));
    assert_eq!(entitlements[0].remaining(), Some(5));
    assert_eq!(entitlements[0].customer_email, customer.email);

    // Granting again (webhook/admin retry) does not duplicate access.
    app::orders::grant_download_entitlements(order.id).await.unwrap();
    assert_eq!(DownloadEntitlement::query().count().await.unwrap(), 1);

    app.get("/account/downloads")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/account/wallet?tab=downloads");
    app.get("/account/wallet?tab=downloads")
        .acting_as(&customer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Account/Wallet")
        .has("downloads");
}

#[laravel::test]
async fn virtual_checkout_needs_no_shipping(app: Application) {
    let category = make_category().await;
    let course = make_product(category.id, "virtual", "online-course", 1500, 0).await;

    let add = app
        .post("/cart")
        .form([("product_id", course.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let fake = mail::fake();
    let checkout = app
        .post("/checkout")
        .with_cookies_from(&add)
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("use_saved_address", "0"),
        ])
        .await;
    checkout.assert_redirect_contains("/checkout/thanks?order=RS-");
    let _ = fake;

    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.shipping_cents, 0);
    assert_eq!(order.total_cents, 1500);
}

#[laravel::test]
async fn admin_manages_relations_components_and_downloads(app: Application) {
    let category = make_category().await;
    let admin = make_user("admin").await;
    let bundle = make_product(category.id, "bundle", "admin-bundle", 9000, 0).await;
    let part = make_product(category.id, "simple", "part", 1000, 5).await;
    let related = make_product(category.id, "simple", "related-one", 1000, 5).await;

    let update = app
        .post(format!("/admin/products/{}", bundle.slug))
        .acting_as(&admin)
        .json(json!({
            "category_id": category.id,
            "product_type": "bundle",
            "name": "Admin Bundle",
            "slug": "admin-bundle",
            "price_cents": 9000,
            "stock": 0,
            "is_active": true,
            "relations": [
                { "related_product_id": related.id, "kind": "related" },
                { "related_product_id": part.id, "kind": "cross_sell" }
            ],
            "components": [
                { "component_product_id": part.id, "quantity": 3, "is_required": true }
            ],
            "downloads": []
        }))
        .await;
    update.assert_redirect_contains("/edit");

    let relations = ProductRelation::query()
        .filter(ProductRelation::product_id.eq(bundle.id))
        .get()
        .await
        .unwrap();
    assert_eq!(relations.len(), 2);
    let components = ProductComponent::query()
        .filter(ProductComponent::product_id.eq(bundle.id))
        .get()
        .await
        .unwrap();
    assert_eq!(components.len(), 1);
    assert_eq!(components[0].kind, "bundle");
    assert_eq!(components[0].quantity, 3);

    // Self-reference is rejected and nothing is persisted.
    let self_ref = app
        .post(format!("/admin/products/{}", bundle.slug))
        .acting_as(&admin)
        .json(json!({
            "category_id": category.id,
            "product_type": "bundle",
            "name": "Admin Bundle",
            "slug": "admin-bundle",
            "price_cents": 9000,
            "stock": 0,
            "is_active": true,
            "relations": [{ "related_product_id": bundle.id, "kind": "related" }],
            "components": [],
            "downloads": []
        }))
        .await;
    self_ref
        .assert_unprocessable()
        .assert_see("cannot be related to itself");
    assert_eq!(
        ProductRelation::query()
            .filter(ProductRelation::product_id.eq(bundle.id))
            .count()
            .await
            .unwrap(),
        2
    );

    // Storefront shows relation data; cart shows the cross-sell.
    app.get(format!("/products/{}", bundle.slug))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Products/Show")
        .has("relatedProducts")
        .equals("relatedProducts.0.id", related.id);

    let add = app
        .post("/cart")
        .form([("product_id", bundle.id.to_string()), ("quantity", "1".to_string())])
        .await;
    app.get("/cart")
        .with_cookies_from(&add)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cart/Index")
        .equals("crossSellProducts.0.id", part.id);
}

#[laravel::test]
async fn variant_builder_generates_combinations_and_keeps_existing(app: Application) {
    // Pure combination logic.
    let combos = variants::combinations(&[
        (
            "color".to_string(),
            vec![
                ("Red".to_string(), "red".to_string()),
                ("Blue".to_string(), "blue".to_string()),
            ],
        ),
        (
            "size".to_string(),
            vec![
                ("Small".to_string(), "s".to_string()),
                ("Large".to_string(), "l".to_string()),
            ],
        ),
    ]);
    assert_eq!(combos.len(), 4);
    assert_eq!(combos[0].name, "Red / Small");
    assert_eq!(combos[0].options, r#"{"color":"red","size":"s"}"#);

    let category = make_category().await;
    let admin = make_user("admin").await;
    let shirt = make_product(category.id, "configurable", "builder-shirt", 4000, 0).await;

    let mut attribute_ids = Vec::new();
    for (code, name, options) in [
        ("color", "Color", vec![("Red", "red"), ("Blue", "blue")]),
        ("size", "Size", vec![("Small", "s"), ("Large", "l")]),
    ] {
        let attribute = create!(CatalogAttribute {
            code: code.to_string(),
            name: name.to_string(),
            kind: "select".to_string(),
            is_configurable: true,
            is_filterable: false,
            is_required: false,
            position: 0_i64,
        })
        .await
        .unwrap();
        for (i, (label, value)) in options.into_iter().enumerate() {
            create!(AttributeOption {
                catalog_attribute_id: attribute.id,
                label: label.to_string(),
                value: value.to_string(),
                swatch: None::<String>,
                position: i as i64,
            })
            .await
            .unwrap();
        }
        attribute_ids.push(attribute.id);
    }

    // One combination already exists with its own price and stock.
    let existing = create!(ProductVariant {
        product_id: shirt.id,
        sku: Some("SHIRT-RED-S".to_string()),
        name: "Red / Small".to_string(),
        price_cents: 4500_i64,
        compare_at_price_cents: None::<i64>,
        stock: 7_i64,
        image_url: None::<String>,
        options: Some(r#"{"size":"s","color":"red"}"#.to_string()),
        is_active: true,
        position: 0_i64,
    })
    .await
    .unwrap();

    let generate = app
        .post(format!("/admin/products/{}/variants/generate", shirt.slug))
        .acting_as(&admin)
        .json(json!({ "attribute_ids": attribute_ids }))
        .await;
    generate.assert_redirect_contains("/edit");

    let all = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(shirt.id))
        .get()
        .await
        .unwrap();
    assert_eq!(all.len(), 4);
    let kept = all.iter().find(|variant| variant.id == existing.id).unwrap();
    assert_eq!(kept.price_cents, 4500);
    assert_eq!(kept.stock, 7);
    assert_eq!(kept.sku.as_deref(), Some("SHIRT-RED-S"));

    // Running it again creates nothing new.
    let again = app
        .post(format!("/admin/products/{}/variants/generate", shirt.slug))
        .acting_as(&admin)
        .json(json!({ "attribute_ids": attribute_ids }))
        .await;
    again.assert_redirect_contains("/edit");
    assert_eq!(
        ProductVariant::query()
            .filter(ProductVariant::product_id.eq(shirt.id))
            .count()
            .await
            .unwrap(),
        4
    );
}

#[laravel::test]
async fn sitemap_contains_product_and_category_urls(app: Application) {
    let category = make_category().await;
    let _product = make_product(category.id, "simple", "sitemap-widget", 1000, 5).await;
    let inactive = make_product(category.id, "simple", "hidden-widget", 1000, 5).await;
    Product::query()
        .filter(Product::id.eq(inactive.id))
        .update()
        .is_active(false)
        .await
        .unwrap();

    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_see("/products/sitemap-widget")
        .assert_see("/categories/catalog")
        .assert_dont_see("/products/hidden-widget");
}

#[laravel::test]
async fn product_page_renders_seo_meta(app: Application) {
    let category = make_category().await;
    let product = make_product(category.id, "simple", "seo-widget", 1000, 5).await;
    Product::query()
        .filter(Product::id.eq(product.id))
        .update()
        .meta_title(Some("SEO Widget Title".to_string()))
        .meta_description(Some("The best widget for search results.".to_string()))
        .meta_keywords(Some("widget, seo".to_string()))
        .await
        .unwrap();

    app.get("/products/seo-widget")
        .await
        .assert_ok()
        .assert_head()
        .meta("description", "The best widget for search results.")
        .meta("keywords", "widget, seo");
}
