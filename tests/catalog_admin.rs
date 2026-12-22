use app::models::{
    AttributeFamily, AttributeFamilyAttribute, AttributeOption, Brand, CartItem, CatalogAttribute, Category, Order,
    OrderItem, Product, ProductVariant, User,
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

#[laravel::test]
async fn non_admins_cannot_manage_catalog_setup(app: Application) {
    let customer = make_user("customer").await;

    app.get("/admin/attributes")
        .acting_as(&customer)
        .await
        .assert_forbidden();
    app.get("/admin/families").acting_as(&customer).await.assert_forbidden();
    app.get("/admin/brands").acting_as(&customer).await.assert_forbidden();

    app.post("/admin/attributes")
        .acting_as(&customer)
        .json(json!({ "code": "color", "name": "Color", "kind": "select" }))
        .await
        .assert_forbidden();
    app.post("/admin/families")
        .acting_as(&customer)
        .json(json!({ "name": "Clothing", "code": "clothing", "attribute_ids": [] }))
        .await
        .assert_forbidden();
    app.post("/admin/brands")
        .acting_as(&customer)
        .json(json!({ "name": "Northwind", "slug": "northwind" }))
        .await
        .assert_forbidden();

    assert_eq!(CatalogAttribute::query().count().await.unwrap(), 0);
    assert_eq!(AttributeFamily::query().count().await.unwrap(), 0);
    assert_eq!(Brand::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn admin_manages_attributes_families_and_brands(app: Application) {
    let admin = make_user("admin").await;

    app.get("/admin/catalog-structure?tab=attributes")
        .acting_as(&admin)
        .await
        .assert_ok();
    app.get("/admin/catalog-structure?tab=families")
        .acting_as(&admin)
        .await
        .assert_ok();
    app.get("/admin/brands").acting_as(&admin).await.assert_ok();

    // Create an attribute with options.
    let created = app
        .post("/admin/attributes")
        .acting_as(&admin)
        .json(json!({
            "code": "Color",
            "name": "Color",
            "kind": "select",
            "is_configurable": true,
            "is_filterable": true,
            "is_required": false,
            "position": 1,
            "options": [
                { "label": "Red", "value": "red", "swatch": "#c0392b" },
                { "label": "Ocean Blue", "value": "", "swatch": "" },
                { "label": "", "value": "", "swatch": "" }
            ]
        }))
        .await;
    created.assert_redirect_to("/admin/catalog-structure?tab=attributes");

    let color = CatalogAttribute::query()
        .filter(CatalogAttribute::code.eq("color".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert!(color.is_configurable);
    let options = AttributeOption::query()
        .filter(AttributeOption::catalog_attribute_id.eq(color.id))
        .order_by(AttributeOption::position.asc())
        .get()
        .await
        .unwrap();
    assert_eq!(options.len(), 2);
    assert_eq!(options[0].value, "red");
    assert_eq!(options[1].value, "ocean-blue");

    // Update replaces options.
    let updated = app
        .post(format!("/admin/attributes/{}", color.id))
        .acting_as(&admin)
        .json(json!({
            "code": "color",
            "name": "Colour",
            "kind": "select",
            "is_configurable": true,
            "options": [{ "label": "Green", "value": "green" }]
        }))
        .await;
    updated.assert_redirect_contains("/edit");
    let options = AttributeOption::query()
        .filter(AttributeOption::catalog_attribute_id.eq(color.id))
        .get()
        .await
        .unwrap();
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].value, "green");

    // Create a family assigning the attribute, then update the assignment away.
    let family_created = app
        .post("/admin/families")
        .acting_as(&admin)
        .json(json!({
            "name": "Clothing",
            "code": "clothing",
            "position": 0,
            "attribute_ids": [color.id]
        }))
        .await;
    family_created.assert_redirect_to("/admin/catalog-structure?tab=families");
    let family = AttributeFamily::query().first().await.unwrap().unwrap();
    assert_eq!(
        AttributeFamilyAttribute::query()
            .filter(AttributeFamilyAttribute::attribute_family_id.eq(family.id))
            .count()
            .await
            .unwrap(),
        1
    );

    let family_updated = app
        .post(format!("/admin/families/{}", family.id))
        .acting_as(&admin)
        .json(json!({
            "name": "Apparel",
            "code": "clothing",
            "position": 2,
            "attribute_ids": []
        }))
        .await;
    family_updated.assert_redirect_to("/admin/catalog-structure?tab=families");
    assert_eq!(
        AttributeFamilyAttribute::query()
            .filter(AttributeFamilyAttribute::attribute_family_id.eq(family.id))
            .count()
            .await
            .unwrap(),
        0
    );

    // Brand create / update / delete.
    let brand_created = app
        .post("/admin/brands")
        .acting_as(&admin)
        .json(json!({
            "name": "Northwind",
            "slug": "northwind",
            "description": "Trail gear",
            "is_active": true
        }))
        .await;
    brand_created.assert_redirect_to("/admin/brands");
    let brand = Brand::query().first().await.unwrap().unwrap();
    assert_eq!(brand.slug, "northwind");

    let brand_updated = app
        .post(format!("/admin/brands/{}", brand.slug))
        .acting_as(&admin)
        .json(json!({
            "name": "Northwind Co",
            "slug": "northwind",
            "description": "Trail gear",
            "is_active": false
        }))
        .await;
    brand_updated.assert_redirect_to("/admin/brands");
    let brand = Brand::find(brand.id).await.unwrap().unwrap();
    assert_eq!(brand.name, "Northwind Co");
    assert!(!brand.is_active);

    app.delete(format!("/admin/brands/{}", brand.slug))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/brands");
    assert_eq!(Brand::query().count().await.unwrap(), 0);

    // Deleting the family and attribute cascades cleanly.
    app.delete(format!("/admin/families/{}", family.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/catalog-structure?tab=families");
    app.delete(format!("/admin/attributes/{}", color.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/catalog-structure?tab=attributes");
    assert_eq!(CatalogAttribute::query().count().await.unwrap(), 0);
    assert_eq!(AttributeOption::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn configurable_variant_purchase_end_to_end(app: Application) {
    let category = make_category().await;
    // Product stock is 0 on purpose: availability must come from variants.
    let product = create!(Product {
        category_id: category.id,
        brand_id: None::<i64>,
        product_type: "configurable".to_string(),
        attribute_family_id: None::<i64>,
        name: "Trail Shirt".to_string(),
        slug: "trail-shirt".to_string(),
        description: Some("A shirt".to_string()),
        price_cents: 4000_i64,
        compare_at_price_cents: None::<i64>,
        stock: 0_i64,
        sku: Some("SHIRT".to_string()),
        image_url: None::<String>,
        meta_title: None::<String>,
        meta_description: None::<String>,
        meta_keywords: None::<String>,
        weight_grams: Some(300_i64),
        is_featured: false,
        is_active: true,
    })
    .await
    .unwrap();

    let red = create!(ProductVariant {
        product_id: product.id,
        sku: Some("SHIRT-RED".to_string()),
        name: "Red".to_string(),
        price_cents: 4500_i64,
        compare_at_price_cents: None::<i64>,
        stock: 5_i64,
        image_url: None::<String>,
        options: Some(r#"{"color":"red"}"#.to_string()),
        is_active: true,
        position: 0_i64,
    })
    .await
    .unwrap();
    let blue = create!(ProductVariant {
        product_id: product.id,
        sku: Some("SHIRT-BLUE".to_string()),
        name: "Blue".to_string(),
        price_cents: 5000_i64,
        compare_at_price_cents: None::<i64>,
        stock: 3_i64,
        image_url: None::<String>,
        options: Some(r#"{"color":"blue"}"#.to_string()),
        is_active: true,
        position: 1_i64,
    })
    .await
    .unwrap();

    // Adding a configurable product without choosing a variant adds nothing.
    let no_variant = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    no_variant.assert_redirect_contains("/products/trail-shirt");
    assert_eq!(CartItem::query().count().await.unwrap(), 0);

    // Two variants of the same product become separate cart lines.
    let add_red = app
        .post("/cart")
        .with_cookies_from(&no_variant)
        .form([
            ("product_id", product.id.to_string()),
            ("variant_id", red.id.to_string()),
            ("quantity", "2".to_string()),
        ])
        .await;
    add_red.assert_redirect_contains("/products/trail-shirt");

    let add_blue = app
        .post("/cart")
        .with_cookies_from(&add_red)
        .form([
            ("product_id", product.id.to_string()),
            ("variant_id", blue.id.to_string()),
            ("quantity", "1".to_string()),
        ])
        .await;
    add_blue.assert_redirect_contains("/products/trail-shirt");

    let cart_items = CartItem::query().order_by(CartItem::id.asc()).get().await.unwrap();
    assert_eq!(cart_items.len(), 2);
    let red_line = cart_items.iter().find(|item| item.variant_id == Some(red.id)).unwrap();
    assert_eq!(red_line.variant_name.as_deref(), Some("Red"));
    assert_eq!(red_line.unit_price_cents, 4500);
    assert_eq!(red_line.quantity, 2);
    let blue_line = cart_items.iter().find(|item| item.variant_id == Some(blue.id)).unwrap();
    assert_eq!(blue_line.unit_price_cents, 5000);
    assert_eq!(blue_line.quantity, 1);

    let fake = mail::fake();
    let checkout = app
        .post("/checkout")
        .with_cookies_from(&add_blue)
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
    assert_eq!(order.subtotal_cents, 4500 * 2 + 5000);

    let order_items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .order_by(OrderItem::id.asc())
        .get()
        .await
        .unwrap();
    assert_eq!(order_items.len(), 2);
    let red_item = order_items.iter().find(|item| item.variant_id == Some(red.id)).unwrap();
    assert_eq!(red_item.variant_name.as_deref(), Some("Red"));
    assert_eq!(red_item.sku.as_deref(), Some("SHIRT-RED"));
    assert_eq!(red_item.unit_price_cents, 4500);
    assert_eq!(red_item.quantity, 2);
    let blue_item = order_items
        .iter()
        .find(|item| item.variant_id == Some(blue.id))
        .unwrap();
    assert_eq!(blue_item.sku.as_deref(), Some("SHIRT-BLUE"));
    assert_eq!(blue_item.unit_price_cents, 5000);

    // Variant stock decremented; product stock untouched.
    assert_eq!(ProductVariant::find(red.id).await.unwrap().unwrap().stock, 3);
    assert_eq!(ProductVariant::find(blue.id).await.unwrap().unwrap().stock, 2);
    assert_eq!(Product::find(product.id).await.unwrap().unwrap().stock, 0);
}
