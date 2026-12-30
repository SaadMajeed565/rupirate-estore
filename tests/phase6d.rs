use app::models::{Category, Channel, NewsletterSubscriber, Order, Product, ProductReview, StoreSetting, User};
use laravel::auth::PersonalAccessToken;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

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

async fn make_product(slug: &str, stock: i64, threshold: i64) -> Product {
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
        price_cents: 5_000_i64,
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

#[laravel::test]
async fn themes_admin_save_channel_assignment_and_preview(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let channel = create!(Channel {
        name: "PK".to_string(),
        code: "pk".to_string(),
        hostname: Some("pk.localhost".to_string()),
        default_locale_code: None::<String>,
        default_currency_code: None::<String>,
        root_category_id: None::<i64>,
        theme_code: None::<String>,
        is_default: false,
        is_active: true,
    })
    .await
    .unwrap();

    app.get("/admin/themes").acting_as(&customer).await.assert_forbidden();
    app.get("/admin/content?tab=themes").acting_as(&admin).await.assert_ok();

    app.post("/admin/themes")
        .acting_as(&admin)
        .json(json!({
            "theme_code": "harbor",
            "store_name": "Rupirate",
            "logo_text": "Rupirate Co",
            "announcement_text": "Sale week",
            "theme_accent": "#123abc",
            "theme_ink": "",
            "theme_paper": "",
            "channels": [{ "channel_id": channel.id, "theme_code": "atelier" }],
        }))
        .await
        .assert_redirect_to("/admin/content?tab=themes");
    assert_eq!(StoreSetting::get("theme_code").await.as_deref(), Some("harbor"));
    assert_eq!(StoreSetting::get("logo_text").await.as_deref(), Some("Rupirate Co"));
    assert_eq!(StoreSetting::get("theme_accent").await.as_deref(), Some("#123abc"));
    let channel = Channel::find(channel.id).await.unwrap().unwrap();
    assert_eq!(channel.theme_code.as_deref(), Some("atelier"));

    // Bad colors and unknown themes are refused, nothing changes.
    app.post("/admin/themes")
        .acting_as(&admin)
        .json(json!({
            "theme_code": "harbor",
            "store_name": "Rupirate",
            "theme_accent": "red",
            "channels": [],
        }))
        .await
        .assert_unprocessable();
    assert_eq!(StoreSetting::get("theme_accent").await.as_deref(), Some("#123abc"));

    // Preview is an admin-session choice; customers cannot set it.
    app.post("/admin/themes/preview")
        .acting_as(&customer)
        .json(json!({ "theme_code": "harbor" }))
        .await
        .assert_forbidden();
    app.post("/admin/themes/preview")
        .acting_as(&admin)
        .json(json!({ "theme_code": "atelier" }))
        .await
        .assert_redirect_to("/");
    app.post("/admin/themes/preview")
        .acting_as(&admin)
        .json(json!({ "theme_code": "" }))
        .await
        .assert_redirect_to("/admin/content?tab=themes");
}

#[laravel::test]
async fn mcp_tools_auth_and_scoping(app: Application) {
    let admin = make_user("admin").await;
    let owner = make_user("customer").await;
    let stranger = make_user("customer").await;
    let widget = make_product("mcp-widget", 3, 5).await;
    make_product("mcp-plenty", 50, 5).await;
    let order = create!(Order {
        number: "ORD-MCP-1".to_string(),
        user_id: Some(owner.id),
        customer_name: owner.name.clone(),
        customer_email: owner.email.clone(),
        status: "processing".to_string(),
        payment_status: "paid".to_string(),
        currency: "USD".to_string(),
        subtotal_cents: 10_000_i64,
        shipping_cents: 0_i64,
        total_cents: 10_000_i64,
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

    // initialize + ping need no token; tools do.
    app.post("/api/mcp")
        .json(
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-03-26" } }),
        )
        .await
        .assert_ok()
        .assert_json_path("result.serverInfo.name", "rupirate-store");
    app.post("/api/mcp")
        .json(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }))
        .await
        .assert_ok()
        .assert_json_path("error.code", -32001);

    let owner_token = make_token(&owner, &["products:read"]).await;
    let stranger_token = make_token(&stranger, &["products:read"]).await;
    let admin_token = make_token(&admin, &["orders:read", "inventory:read"]).await;
    let call = |token: String, name: &'static str, arguments: serde_json::Value| {
        let app = app.clone();
        async move {
            app.post("/api/mcp")
                .header("Authorization", format!("Bearer {token}"))
                .json(json!({
                    "jsonrpc": "2.0",
                    "id": 3,
                    "method": "tools/call",
                    "params": { "name": name, "arguments": arguments },
                }))
                .await
        }
    };

    call(owner_token.clone(), "catalog_search", json!({ "query": "widget" }))
        .await
        .assert_ok()
        .assert_json_path("result.structuredContent.total", 1)
        .assert_json_path("result.structuredContent.products.0.slug", "mcp-widget");
    call(owner_token.clone(), "product_detail", json!({ "slug": "mcp-widget" }))
        .await
        .assert_ok()
        .assert_json_path("result.structuredContent.id", widget.id);

    // Own order visible; a stranger gets the same answer as missing.
    call(owner_token.clone(), "order_lookup", json!({ "number": "ORD-MCP-1" }))
        .await
        .assert_ok()
        .assert_json_path("result.structuredContent.id", order.id)
        .assert_json_path("result.structuredContent.total_cents", 10_000);
    call(stranger_token, "order_lookup", json!({ "number": "ORD-MCP-1" }))
        .await
        .assert_ok()
        .assert_json_path("result.isError", true);

    // Inventory/sales tools need admin + ability.
    call(owner_token, "low_stock_list", json!({}))
        .await
        .assert_ok()
        .assert_json_path("result.isError", true);
    call(admin_token.clone(), "low_stock_list", json!({}))
        .await
        .assert_ok()
        .assert_json_path("result.structuredContent.total", 1)
        .assert_json_path("result.structuredContent.products.0.slug", "mcp-widget");
    call(
        admin_token.clone(),
        "inventory_check",
        json!({ "sku": "SKU-mcp-widget" }),
    )
    .await
    .assert_ok()
    .assert_json_path("result.structuredContent.inventory.0.available", 3);
    call(admin_token, "sales_summary", json!({ "days": 30 }))
        .await
        .assert_ok()
        .assert_json_path("result.structuredContent.paid_orders", 1)
        .assert_json_path("result.structuredContent.revenue_cents", 10_000);
}

#[laravel::test]
async fn datagrid_bulk_actions(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let other_admin = make_user("admin").await;
    let product = make_product("bulk-widget", 10, 5).await;

    let mut review_ids = Vec::new();
    for _ in 0..2 {
        let review = create!(ProductReview {
            product_id: product.id,
            user_id: Some(customer.id),
            author_name: "Reviewer".to_string(),
            rating: 5_i64,
            title: None::<String>,
            body: "Good".to_string(),
            status: "pending".to_string(),
            is_verified_purchase: true,
        })
        .await
        .unwrap();
        review_ids.push(review.id);
    }
    app.post("/admin/reviews/bulk")
        .acting_as(&admin)
        .json(json!({ "action": "approve", "ids": review_ids }))
        .await
        .assert_redirect();
    assert_eq!(
        ProductReview::query()
            .filter(ProductReview::status.eq("approved".to_string()))
            .count()
            .await
            .unwrap(),
        2
    );

    // Customers: delete skips admins and the acting admin.
    app.post("/admin/customers/bulk")
        .acting_as(&admin)
        .json(json!({ "action": "delete", "ids": [customer.id, other_admin.id, admin.id] }))
        .await
        .assert_redirect();
    assert!(User::find(customer.id).await.unwrap().is_none());
    assert!(User::find(other_admin.id).await.unwrap().is_some());
    assert!(User::find(admin.id).await.unwrap().is_some());

    let subscriber = create!(NewsletterSubscriber {
        email: "bulk@example.com".to_string(),
        name: None::<String>,
        status: "subscribed".to_string(),
        confirm_token: "confirm-bulk".to_string(),
        unsubscribe_token: "unsub-bulk".to_string(),
        source: Some("test".to_string()),
    })
    .await
    .unwrap();
    let export = app
        .get(format!(
            "/admin/marketing/subscribers/bulk-export?ids={}",
            subscriber.id
        ))
        .acting_as(&admin)
        .await;
    export.assert_ok();
    app.post("/admin/marketing/subscribers/bulk")
        .acting_as(&admin)
        .json(json!({ "action": "delete", "ids": [subscriber.id] }))
        .await
        .assert_redirect();
    assert!(NewsletterSubscriber::find(subscriber.id).await.unwrap().is_none());

    // Selection exports for products/orders/customers answer 200.
    app.get(format!("/admin/products/bulk-export?ids={}", product.id))
        .acting_as(&admin)
        .await
        .assert_ok();
    app.get(format!("/admin/customers/bulk-export?ids={}", admin.id))
        .acting_as(&admin)
        .await
        .assert_ok();
    app.get("/admin/orders/bulk-export?ids=1")
        .acting_as(&admin)
        .await
        .assert_ok();
    // Non-admins cannot bulk anything.
    let plain = make_user("customer").await;
    app.post("/admin/reviews/bulk")
        .acting_as(&plain)
        .json(json!({ "action": "delete", "ids": review_ids }))
        .await
        .assert_forbidden();
}

#[test]
fn pwa_assets_exist_and_manifest_is_valid() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("public");
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("manifest.webmanifest")).unwrap()).unwrap();
    assert_eq!(manifest["display"], "standalone");
    assert_eq!(manifest["start_url"], "/");
    let icons = manifest["icons"].as_array().unwrap();
    assert!(icons.len() >= 3);
    for icon in icons {
        let path = root.join(icon["src"].as_str().unwrap().trim_start_matches('/'));
        assert!(path.exists(), "missing icon {path:?}");
    }
    let worker = std::fs::read_to_string(root.join("sw.js")).unwrap();
    assert!(worker.contains("offline.html"));
    assert!(worker.contains("NEVER_CACHE"));
    assert!(root.join("offline.html").exists());
}
