use rupirate_permission::Roles;

use crate::models::User;

pub mod categories;
pub mod coupons;
pub mod customers;
pub mod dashboard;
pub mod orders;
pub mod products;
pub mod settings;

pub(super) async fn ensure_admin(user: &User) -> laravel::Result<()> {
    if user.role == "admin" {
        return Ok(());
    }

    // Fallback to rupirate-permission role table.
    let roles = Roles::new("web");
    let has = roles.has("users", user.id, "admin", Some("web")).await.unwrap_or(false);
    if has {
        return Ok(());
    }

    laravel::abort!(403);
}
