use rupirate::permission::{Permissions, Roles};

use crate::models::User;

pub mod attributes;
pub mod brands;
pub mod bulk;
pub mod categories;
pub mod coupons;
pub mod customer_groups;
pub mod customers;
pub mod dashboard;
pub mod developers;
pub mod extensions;
pub mod families;
pub mod hubs;
pub mod inventory;
pub mod marketing;
pub mod marketplace;
pub mod operations;
pub mod orders;
pub mod payments;
pub mod platform;
pub mod products;
pub mod sales;
pub mod search;
pub mod settings;
pub mod shipping;
pub mod themes;

/// Permission names the store understands. Roles group these; the
/// built-in `admin` role (users.role or the permission role table)
/// always passes every check.
pub const ADMIN_PERMISSIONS: &[&str] = &[
    "catalog.manage",
    "orders.manage",
    "customers.manage",
    "marketing.manage",
    "inventory.manage",
    "reports.view",
    "import_export.manage",
    "roles.manage",
    "audit.view",
    "ops.manage",
    "settings.manage",
    "extensions.manage",
];

pub async fn is_admin(user: &User) -> bool {
    if user.role == "admin" {
        return true;
    }
    Roles::new("web")
        .has("users", user.id, "admin", Some("web"))
        .await
        .unwrap_or(false)
}

pub(super) async fn ensure_admin(user: &User) -> laravel::Result<()> {
    if is_admin(user).await {
        return Ok(());
    }
    laravel::abort!(403);
}

/// Full admins pass; otherwise the user needs the named permission
/// (directly or through a role) from the facade permission package.
pub async fn ensure_permission(user: &User, permission: &str) -> laravel::Result<()> {
    if is_admin(user).await {
        return Ok(());
    }
    let allowed = Permissions::new("web")
        .can("users", user.id, permission, Some("web"))
        .await
        .unwrap_or(false);
    if allowed {
        return Ok(());
    }
    laravel::abort!(403);
}

pub async fn has_permission(user: &User, permission: &str) -> bool {
    if is_admin(user).await {
        return true;
    }
    Permissions::new("web")
        .can("users", user.id, permission, Some("web"))
        .await
        .unwrap_or(false)
}

pub async fn has_admin_access(user: &User) -> bool {
    if is_admin(user).await {
        return true;
    }
    Permissions::new("web")
        .has_any("users", user.id, ADMIN_PERMISSIONS, Some("web"))
        .await
        .unwrap_or(false)
}

/// Dashboard / notification center access: full admin, or any known
/// admin permission (staff accounts).
pub async fn ensure_admin_access(user: &User) -> laravel::Result<()> {
    if has_admin_access(user).await {
        return Ok(());
    }
    laravel::abort!(403);
}

/// Pending-work counts keyed by admin nav item key, for nav badges and
/// the dashboard attention queue. Only signals backed by real data.
pub async fn attention_counts(user_id: i64) -> serde_json::Value {
    use crate::models::{
        AccountDeletionRequest, Order, Product, ProductReview, Quote, ReturnRequest, Seller, SellerPayout,
    };

    let pending_products = Product::query()
        .filter(Product::approval_status.eq("pending".to_string()))
        .count()
        .await
        .unwrap_or(0);
    let pending_orders = Order::query()
        .filter(Order::status.eq("pending".to_string()))
        .count()
        .await
        .unwrap_or(0);
    let requested_returns = ReturnRequest::query()
        .filter(ReturnRequest::status.eq("requested".to_string()))
        .count()
        .await
        .unwrap_or(0);
    let low_stock = Product::query()
        .filter(Product::stock.le(5i64) & Product::is_active.eq(true))
        .count()
        .await
        .unwrap_or(0);
    let pending_sellers = Seller::query()
        .filter(Seller::status.eq("pending".to_string()))
        .count()
        .await
        .unwrap_or(0);
    let requested_payouts = SellerPayout::query()
        .filter(SellerPayout::status.eq("requested".to_string()))
        .count()
        .await
        .unwrap_or(0);
    let requested_quotes = Quote::query()
        .filter(Quote::status.eq("requested".to_string()))
        .count()
        .await
        .unwrap_or(0);
    let pending_reviews = ProductReview::query()
        .filter(ProductReview::status.eq("pending".to_string()))
        .count()
        .await
        .unwrap_or(0);
    let pending_deletions = AccountDeletionRequest::query()
        .filter(AccountDeletionRequest::status.eq("pending".to_string()))
        .count()
        .await
        .unwrap_or(0);

    serde_json::json!({
        "products": pending_products,
        "orders": pending_orders + requested_returns,
        "pendingOrders": pending_orders,
        "returns": requested_returns,
        "inventory": low_stock,
        "extensions-marketplace": pending_sellers + requested_payouts,
        "marketplace": pending_sellers + requested_payouts,
        "marketplace-sellers": pending_sellers,
        "marketplace-approvals": pending_products,
        "marketplace-payouts": requested_payouts,
        "sellerApplications": pending_sellers,
        "payouts": requested_payouts,
        "extensions-quotes": requested_quotes,
        "quotes": requested_quotes,
        "reviews": pending_reviews,
        "deletion-requests": pending_deletions,
        // Deletion requests are a Customers tab now; the badge rides
        // on the Customers nav item.
        "customers": pending_deletions,
        "notifications": crate::operations::unread_notification_count(user_id).await,
    })
}

/// Seed the known permissions (and the admin role) so the roles UI has
/// something to assign on a fresh store. Idempotent.
pub async fn seed_permissions() {
    let permissions = Permissions::new("web");
    for name in ADMIN_PERMISSIONS {
        let _ = permissions.create(name, Some("web")).await;
    }
    let _ = Roles::new("web").create("admin", Some("web")).await;
}
