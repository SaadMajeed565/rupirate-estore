use app::models::{Brand, Category, Product, StoreLocale, User};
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

#[laravel::test]
async fn admin_search_finds_products_and_customers_for_admin_only(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let category = create!(Category {
        parent_id: None::<i64>,
        name: "Gadgets".to_string(),
        slug: "gadgets".to_string(),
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
        name: "Zebra Widget".to_string(),
        slug: "zebra-widget".to_string(),
        description: None::<String>,
        price_cents: 5_000,
        compare_at_price_cents: None::<i64>,
        stock: 10,
        sku: Some("SKU-ZEBRA".to_string()),
        image_url: None::<String>,
        is_featured: false,
        is_active: true,
    })
    .await
    .unwrap();

    let response = app.get("/admin/search?q=zebra").acting_as(&admin).await;
    response.assert_ok();
    response.assert_see("Zebra Widget");
    response.assert_see("Product");

    let denied = app.get("/admin/search?q=zebra").acting_as(&customer).await;
    denied.assert_status(403);
}

#[laravel::test]
async fn dashboard_shows_attention_counts(app: Application) {
    let admin = make_user("admin").await;
    let category = create!(Category {
        parent_id: None::<i64>,
        name: "Gadgets".to_string(),
        slug: "gadgets".to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap();
    // Low stock (<= 5, active) feeds the inventory badge / queue.
    create!(Product {
        category_id: category.id,
        brand_id: None::<i64>,
        name: "Scarce Widget".to_string(),
        slug: "scarce-widget".to_string(),
        description: None::<String>,
        price_cents: 5_000,
        compare_at_price_cents: None::<i64>,
        stock: 2,
        sku: Some("SKU-SCARCE".to_string()),
        image_url: None::<String>,
        is_featured: false,
        is_active: true,
    })
    .await
    .unwrap();

    let response = app.get("/admin").acting_as(&admin).await;
    response.assert_ok();
    response.assert_see("attention");
    response.assert_see("inventory");
}

#[laravel::test]
async fn generic_bulk_endpoint_is_permissioned_and_guarded(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let brand = create!(Brand {
        name: "Bulk Brand".to_string(),
        slug: "bulk-brand".to_string(),
        description: None::<String>,
        is_active: true,
    })
    .await
    .unwrap();
    let default_locale = create!(StoreLocale {
        code: "en".to_string(),
        name: "English".to_string(),
        direction: "ltr".to_string(),
        is_default: true,
        is_active: true,
        position: 0_i64,
    })
    .await
    .unwrap();

    // Non-admins cannot bulk anything.
    app.post("/admin/bulk/brands")
        .acting_as(&customer)
        .json(serde_json::json!({ "action": "deactivate", "ids": [brand.id] }))
        .await
        .assert_status(403);

    // Unknown resources 404; unsupported actions 422.
    app.post("/admin/bulk/orders")
        .acting_as(&admin)
        .json(serde_json::json!({ "action": "delete", "ids": [1] }))
        .await
        .assert_status(404);
    app.post("/admin/bulk/categories")
        .acting_as(&admin)
        .json(serde_json::json!({ "action": "delete", "ids": [1] }))
        .await
        .assert_status(422);

    // Deactivate then delete a brand in bulk.
    app.post("/admin/bulk/brands")
        .acting_as(&admin)
        .json(serde_json::json!({ "action": "deactivate", "ids": [brand.id] }))
        .await
        .assert_redirect();
    assert!(!Brand::find(brand.id).await.unwrap().unwrap().is_active);
    app.post("/admin/bulk/brands")
        .acting_as(&admin)
        .json(serde_json::json!({ "action": "delete", "ids": [brand.id] }))
        .await
        .assert_redirect();
    assert!(Brand::find(brand.id).await.unwrap().is_none());

    // The default locale survives a bulk deactivate.
    app.post("/admin/bulk/locales")
        .acting_as(&admin)
        .json(serde_json::json!({ "action": "deactivate", "ids": [default_locale.id] }))
        .await
        .assert_redirect();
    assert!(StoreLocale::find(default_locale.id).await.unwrap().unwrap().is_active);
}
