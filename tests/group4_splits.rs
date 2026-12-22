//! Group 4 page-structure splits: seller sub-pages, marketplace
//! sub-pages, inventory/loyalty/bookings/subscriptions/ops tabs and
//! the companies list + detail. Same handlers and guards as the old
//! mega-pages; only the rendered section differs.

use app::models::{Category, Company, Order, Product, Seller, User};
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
async fn admin_splits_render_their_section_and_keep_permissions(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;

    for (path, component, prop, value) in [
        (
            "/admin/marketplace/sellers",
            "Admin/Extensions/Marketplace",
            "section",
            "sellers",
        ),
        (
            "/admin/marketplace/approvals",
            "Admin/Extensions/Marketplace",
            "section",
            "approvals",
        ),
        (
            "/admin/marketplace/payouts",
            "Admin/Extensions/Marketplace",
            "section",
            "payouts",
        ),
        (
            "/admin/marketplace/settings",
            "Admin/Extensions/Marketplace",
            "section",
            "settings",
        ),
        ("/admin/inventory", "Admin/Inventory/Index", "tab", "stock"),
        (
            "/admin/inventory?tab=sources",
            "Admin/Inventory/Index",
            "tab",
            "sources",
        ),
        (
            "/admin/inventory?tab=movements",
            "Admin/Inventory/Index",
            "tab",
            "movements",
        ),
        ("/admin/inventory?tab=bogus", "Admin/Inventory/Index", "tab", "stock"),
        ("/admin/loyalty", "Admin/Extensions/Loyalty", "tab", "balances"),
        (
            "/admin/loyalty?tab=settings",
            "Admin/Extensions/Loyalty",
            "tab",
            "settings",
        ),
        ("/admin/bookings", "Admin/Extensions/Bookings", "tab", "calendar"),
        (
            "/admin/bookings?tab=schedules",
            "Admin/Extensions/Bookings",
            "tab",
            "schedules",
        ),
        (
            "/admin/subscriptions",
            "Admin/Extensions/Subscriptions",
            "tab",
            "subscribers",
        ),
        (
            "/admin/subscriptions?tab=plans",
            "Admin/Extensions/Subscriptions",
            "tab",
            "plans",
        ),
        ("/admin/ops", "Admin/Ops/Index", "tab", "health"),
        ("/admin/ops?tab=backups", "Admin/Ops/Index", "tab", "backups"),
    ] {
        app.get(path)
            .acting_as(&admin)
            .await
            .assert_ok()
            .assert_inertia()
            .component(component)
            .equals(prop, value);
        app.get(path).acting_as(&customer).await.assert_forbidden();
    }

    // The old one-page marketplace URL redirects to Sellers, after
    // the same permission check (no redirect leak for customers).
    app.get("/admin/marketplace")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/marketplace/sellers");
    app.get("/admin/marketplace")
        .acting_as(&customer)
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn seller_sub_pages_keep_isolation(app: Application) {
    let category = create!(Category {
        parent_id: None::<i64>,
        name: "Cat".to_string(),
        slug: "cat".to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap();
    let owner = make_user("customer").await;
    let other = make_user("customer").await;
    let seller = create!(Seller {
        user_id: owner.id,
        store_name: "Mine".to_string(),
        slug: "mine".to_string(),
        email: Some(owner.email.clone()),
        status: "approved".to_string(),
        commission_basis_points: None::<i64>,
    })
    .await
    .unwrap();
    let other_seller = create!(Seller {
        user_id: other.id,
        store_name: "Theirs".to_string(),
        slug: "theirs".to_string(),
        email: Some(other.email.clone()),
        status: "approved".to_string(),
        commission_basis_points: None::<i64>,
    })
    .await
    .unwrap();
    for (slug, seller_id) in [("mine-1", seller.id), ("theirs-1", other_seller.id)] {
        create!(Product {
            category_id: category.id,
            brand_id: None::<i64>,
            product_type: "simple".to_string(),
            name: slug.to_string(),
            slug: slug.to_string(),
            description: None::<String>,
            price_cents: 1000_i64,
            compare_at_price_cents: None::<i64>,
            stock: 1_i64,
            sku: None::<String>,
            image_url: None::<String>,
            is_featured: false,
            is_active: true,
            seller_id: Some(seller_id),
            approval_status: "approved".to_string(),
        })
        .await
        .unwrap();
    }

    for (path, section) in [
        ("/seller", "overview"),
        ("/seller/orders", "orders"),
        ("/seller/products", "products"),
        ("/seller/earnings", "earnings"),
        ("/seller/profile", "profile"),
    ] {
        let response = app.get(path).acting_as(&owner).await;
        response.assert_ok();
        let inertia = response.assert_inertia();
        inertia.component("Seller/Dashboard");
        assert_eq!(inertia.prop("section"), Some(&serde_json::json!(section)));
        // Isolation: only the owner's product is ever in the props.
        assert_eq!(inertia.prop("products.0.slug"), Some(&serde_json::json!("mine-1")));
        assert_eq!(inertia.prop("products.1"), None);
    }

    // Non-sellers and pending sellers still land on Apply, on every
    // sub-page URL.
    let plain = make_user("customer").await;
    app.get("/seller/orders")
        .acting_as(&plain)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Seller/Apply");
}

#[laravel::test]
async fn companies_list_and_detail(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let company = create!(Company {
        name: "Detail Co".to_string(),
        code: "CO-DETAIL".to_string(),
        tax_id: None::<String>,
        email: None::<String>,
        phone: None::<String>,
        billing_address: None::<String>,
        shipping_address: None::<String>,
        credit_limit_cents: 100_000_i64,
        payment_terms_days: 30_i64,
        approval_threshold_cents: None::<i64>,
        customer_group_id: None::<i64>,
        is_active: true,
    })
    .await
    .unwrap();
    let order = create!(Order {
        number: "ORD-DETAIL-1".to_string(),
        user_id: Some(customer.id),
        customer_name: "Buyer".to_string(),
        customer_email: customer.email.clone(),
        subtotal_cents: 5000_i64,
        total_cents: 5000_i64,
        shipping_address: None::<String>,
        stripe_checkout_session_id: None::<String>,
        stripe_payment_intent_id: None::<String>,
        coupon_code: None::<String>,
        company_id: Some(company.id),
        company_name: Some("Detail Co".to_string()),
    })
    .await
    .unwrap();

    let response = app.get("/admin/companies").acting_as(&admin).await;
    response.assert_ok();
    let inertia = response.assert_inertia();
    inertia.component("Admin/Extensions/Companies");
    assert_eq!(inertia.prop("selectedCompanyId"), Some(&serde_json::Value::Null));

    let response = app
        .get(format!("/admin/companies/{}", company.id))
        .acting_as(&admin)
        .await;
    response.assert_ok();
    let inertia = response.assert_inertia();
    inertia.component("Admin/Extensions/Companies");
    assert_eq!(inertia.prop("selectedCompanyId"), Some(&serde_json::json!(company.id)));
    assert_eq!(inertia.prop("companyOrders.0.id"), Some(&serde_json::json!(order.id)));

    app.get(format!("/admin/companies/{}", company.id))
        .acting_as(&customer)
        .await
        .assert_forbidden();
}
