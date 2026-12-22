use rupirate::permission::{Permissions, Roles};

use crate::models::User;

pub mod attributes;
pub mod brands;
pub mod categories;
pub mod coupons;
pub mod customer_groups;
pub mod customers;
pub mod dashboard;
pub mod developers;
pub mod extensions;
pub mod families;
pub mod inventory;
pub mod marketing;
pub mod marketplace;
pub mod operations;
pub mod orders;
pub mod payments;
pub mod platform;
pub mod products;
pub mod sales;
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

/// Dashboard / notification center access: full admin, or any known
/// admin permission (staff accounts).
pub async fn ensure_admin_access(user: &User) -> laravel::Result<()> {
    if is_admin(user).await {
        return Ok(());
    }
    let allowed = Permissions::new("web")
        .has_any("users", user.id, ADMIN_PERMISSIONS, Some("web"))
        .await
        .unwrap_or(false);
    if allowed {
        return Ok(());
    }
    laravel::abort!(403);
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
