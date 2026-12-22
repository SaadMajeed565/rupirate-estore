use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::handlers::admin::{ensure_admin_access, has_permission};
use crate::models::{Order, Product, User};

#[laravel::query]
pub struct SearchQuery {
    pub q: Option<String>,
}

/// Admin global search: orders, products, customers. Each group is
/// included only when the user holds that section's permission (full
/// admins hold all), so results never leak across staff roles.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<SearchQuery>,
) -> laravel::Result<Json<serde_json::Value>> {
    ensure_admin_access(&user).await?;
    let q = query.q.unwrap_or_default().trim().to_string();
    if q.chars().count() < 2 {
        return Ok(Json(serde_json::json!({ "results": [] })));
    }

    let mut results = Vec::new();

    if has_permission(&user, "orders.manage").await {
        let orders = Order::query()
            .filter(
                Order::number.contains(q.clone())
                    | Order::customer_name.contains(q.clone())
                    | Order::customer_email.contains(q.clone()),
            )
            .order_by(Order::id.desc())
            .limit(6)
            .get()
            .await
            .unwrap_or_default();
        for order in orders {
            results.push(serde_json::json!({
                "kind": "Order",
                "label": order.number,
                "detail": format!("{} · {}", order.customer_name, order.status),
                "href": format!("/admin/orders/{}", order.id),
            }));
        }
    }

    if has_permission(&user, "catalog.manage").await {
        let products = Product::query()
            .filter(
                Product::name.contains(q.clone())
                    | Product::slug.contains(q.clone())
                    | Product::sku.contains(q.clone()),
            )
            .order_by(Product::id.desc())
            .limit(6)
            .get()
            .await
            .unwrap_or_default();
        for product in products {
            results.push(serde_json::json!({
                "kind": "Product",
                "label": product.name,
                "detail": format!("{} · {}", product.sku.as_deref().unwrap_or(&product.slug), product.approval_status),
                "href": format!("/admin/products/{}/edit", product.slug),
            }));
        }
    }

    if has_permission(&user, "customers.manage").await {
        let customers = User::query()
            .filter(User::name.contains(q.clone()) | User::email.contains(q.clone()))
            .order_by(User::id.desc())
            .limit(6)
            .get()
            .await
            .unwrap_or_default();
        for customer in customers {
            results.push(serde_json::json!({
                "kind": "Customer",
                "label": customer.name,
                "detail": customer.email,
                "href": format!("/admin/customers/{}", customer.id),
            }));
        }
    }

    Ok(Json(serde_json::json!({ "results": results })))
}
