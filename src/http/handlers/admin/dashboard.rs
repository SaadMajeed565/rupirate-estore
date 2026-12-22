use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::http::handlers::admin::ensure_admin_access;
use crate::models::{Category, Order, Product, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin_access(&user).await?;

    let product_count = Product::query().count().await.unwrap_or(0);
    let category_count = Category::query().count().await.unwrap_or(0);
    let order_count = Order::query().count().await.unwrap_or(0);
    let customer_count = User::query().count().await.unwrap_or(0);

    let revenue_cents: i64 = Order::query()
        .filter(!Order::status.eq("cancelled".to_string()))
        .sum(Order::total_cents)
        .await
        .ok()
        .flatten()
        .unwrap_or(0);
    let pending_orders = Order::query()
        .filter(Order::status.eq("pending".to_string()))
        .count()
        .await
        .unwrap_or(0);
    let low_stock_count = Product::query()
        .filter(Product::stock.le(5i64) & Product::is_active.eq(true))
        .count()
        .await
        .unwrap_or(0);

    let recent_orders = Order::query()
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc())
        .limit(8)
        .get()
        .await
        .unwrap_or_default();
    let low_stock_products = Product::query()
        .filter(Product::stock.le(5i64))
        .with(Product::category)
        .order_by(Product::stock.asc())
        .order_by(Product::id.asc())
        .limit(6)
        .get()
        .await
        .unwrap_or_default();
    let categories = Category::query()
        .with_count(Category::products)
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let recent_customers = User::query()
        .with_count(User::orders)
        .order_by(User::created_at.desc())
        .order_by(User::id.desc())
        .limit(5)
        .get()
        .await
        .unwrap_or_default();

    Ok(inertia::render(
        "Admin/Dashboard",
        props! {
            recentOrders => recent_orders,
            lowStockProducts => low_stock_products,
            categories,
            recentCustomers => recent_customers,
            "salesSeries" => crate::operations::dashboard_sales_series().await,
            "unreadNotifications" => crate::operations::unread_notification_count(user.id).await,
            "attention" => crate::http::handlers::admin::attention_counts(user.id).await,
            "stats" => serde_json::json!({
                "productCount": product_count,
                "categoryCount": category_count,
                "orderCount": order_count,
                "customerCount": customer_count,
                "revenueCents": revenue_cents,
                "pendingOrders": pending_orders,
                "lowStockCount": low_stock_count,
            }),
        },
    ))
}
