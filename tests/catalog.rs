use app::models::{
    AttributeFamily, AttributeFamilyAttribute, AttributeOption, CatalogAttribute, Category, Product, ProductComponent,
    ProductDownload, ProductRelation, ProductVariant,
};
use laravel::model::create;
use laravel::testing::prelude::*;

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

async fn make_product(category_id: i64, slug: &str, product_type: &str) -> Product {
    create!(Product {
        category_id,
        brand_id: None::<i64>,
        product_type: product_type.to_string(),
        attribute_family_id: None::<i64>,
        name: format!("Product {slug}"),
        slug: slug.to_string(),
        description: Some("Catalog test product".to_string()),
        price_cents: 5000_i64,
        compare_at_price_cents: None::<i64>,
        stock: 10_i64,
        sku: Some(format!("SKU-{slug}")),
        image_url: None::<String>,
        meta_title: Some(format!("{slug} meta title")),
        meta_description: None::<String>,
        meta_keywords: None::<String>,
        weight_grams: Some(250_i64),
        is_featured: false,
        is_active: true,
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn catalog_attributes_families_and_variants_persist(app: Application) {
    let category = make_category().await;

    let family = create!(AttributeFamily {
        name: "Clothing".to_string(),
        code: "clothing".to_string(),
        position: 0_i64,
    })
    .await
    .unwrap();

    let color = create!(CatalogAttribute {
        code: "color".to_string(),
        name: "Color".to_string(),
        kind: "select".to_string(),
        is_configurable: true,
        is_filterable: true,
        is_required: true,
        position: 0_i64,
    })
    .await
    .unwrap();

    let red = create!(AttributeOption {
        catalog_attribute_id: color.id,
        label: "Red".to_string(),
        value: "red".to_string(),
        swatch: Some("#c0392b".to_string()),
        position: 0_i64,
    })
    .await
    .unwrap();
    assert_eq!(red.catalog_attribute_id, color.id);

    let link = create!(AttributeFamilyAttribute {
        attribute_family_id: family.id,
        catalog_attribute_id: color.id,
        group_name: "General".to_string(),
        position: 0_i64,
    })
    .await
    .unwrap();
    assert_eq!(link.attribute_family_id, family.id);

    let shirt = make_product(category.id, "shirt", "configurable").await;
    assert!(shirt.is_configurable());
    assert!(shirt.needs_shipping());
    assert_eq!(shirt.meta_title.as_deref(), Some("shirt meta title"));

    let variant = create!(ProductVariant {
        product_id: shirt.id,
        sku: Some("SHIRT-RED-L".to_string()),
        name: "Red / Large".to_string(),
        price_cents: 5500_i64,
        compare_at_price_cents: Some(6500_i64),
        stock: 4_i64,
        image_url: None::<String>,
        options: Some(r#"{"color":"red","size":"l"}"#.to_string()),
        is_active: true,
        position: 0_i64,
    })
    .await
    .unwrap();
    assert!(variant.is_available());
    assert_eq!(variant.product_id, shirt.id);

    let _ = app;
}

#[laravel::test]
async fn grouped_bundle_downloadable_and_relations_persist(app: Application) {
    let category = make_category().await;
    let bundle = make_product(category.id, "starter-bundle", "bundle").await;
    let ebook = make_product(category.id, "ebook", "downloadable").await;
    assert!(!ebook.needs_shipping());

    let component = create!(ProductComponent {
        product_id: bundle.id,
        component_product_id: ebook.id,
        kind: "bundle".to_string(),
        quantity: 1_i64,
        is_required: true,
        position: 0_i64,
    })
    .await
    .unwrap();
    assert_eq!(component.component_product_id, ebook.id);

    let download = create!(ProductDownload {
        product_id: ebook.id,
        name: "PDF".to_string(),
        url: "/storage/downloads/ebook.pdf".to_string(),
        downloads_limit: Some(5_i64),
        position: 0_i64,
    })
    .await
    .unwrap();
    assert_eq!(download.downloads_limit, Some(5));

    let relation = create!(ProductRelation {
        product_id: bundle.id,
        related_product_id: ebook.id,
        kind: "cross_sell".to_string(),
        position: 0_i64,
    })
    .await
    .unwrap();
    assert_eq!(relation.kind, "cross_sell");

    let _ = app;
}

#[laravel::test]
async fn sitemap_route_is_served(app: Application) {
    let category = make_category().await;
    let _product = make_product(category.id, "sitemap-product", "simple").await;

    // Served by the rupirate-sitemap provider; populating it with product
    // URLs is part of the SEO phase.
    app.get("/sitemap.xml").await.assert_ok();
}

#[laravel::test]
async fn category_landing_renders_shop_with_category_preselected(app: Application) {
    let shoes = create!(Category {
        parent_id: None::<i64>,
        name: "Shoes".to_string(),
        slug: "shoes".to_string(),
        description: Some("Footwear for every day.".to_string()),
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap();
    let other = make_category().await;
    let _b = make_product(shoes.id, "b-runner", "simple").await;
    let _a = make_product(shoes.id, "a-runner", "simple").await;
    let _outside = make_product(other.id, "outside", "simple").await;

    // The canonical category URL renders Shop (filters/sort/chips/drawer)
    // with the category preselected; sort rides along as a query filter.
    let response = app.get("/categories/shoes?sort=name").await;
    response
        .assert_ok()
        .assert_inertia()
        .component("Products/Index")
        .equals("category.slug", "shoes")
        .equals("category.description", "Footwear for every day.")
        .equals("filters.category", "shoes")
        .equals("filters.sort", "name")
        .equals("filters.total", 2)
        .equals("products.0.slug", "a-runner")
        .equals("products.1.slug", "b-runner");
    response
        .assert_head()
        .title("Shoes · Rupirate E-Store")
        .meta("description", "Footwear for every day.")
        .link("canonical", "http://localhost:8000/categories/shoes");

    // The query form still works and canonicalizes to the category URL.
    let response = app.get("/products?category=shoes").await;
    response
        .assert_ok()
        .assert_inertia()
        .component("Products/Index")
        .equals("filters.category", "shoes")
        .equals("filters.total", 2);
    response
        .assert_head()
        .title("Shoes · Rupirate E-Store")
        .link("canonical", "http://localhost:8000/categories/shoes");
}
