use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::admin::ensure_admin;
use crate::models::{Order, OrderItem, User};

pub const ORDER_STATUSES: &[&str] = &["pending", "processing", "shipped", "delivered", "cancelled"];
pub const PAYMENT_STATUSES: &[&str] = &["unpaid", "paid", "refunded", "failed"];

#[laravel::query]
pub struct OrderFilters {
    #[validate(max_length(100))]
    pub q: Option<String>,
    #[validate(one_of(["pending", "processing", "shipped", "delivered", "cancelled"]))]
    pub status: Option<String>,
    #[validate(one_of(["unpaid", "paid", "refunded", "failed"]))]
    pub payment_status: Option<String>,
    #[validate(one_of(["newest", "oldest", "total_desc", "total_asc"]))]
    pub sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct OrderUpdate {
    #[validate(required, one_of(["pending", "processing", "shipped", "delivered", "cancelled"]))]
    pub status: String,
    #[validate(required, one_of(["unpaid", "paid", "refunded", "failed"]))]
    pub payment_status: String,
    #[validate(max_length(2000))]
    pub notes: Option<String>,
}

fn filtered_orders(filters: &OrderFilters) -> laravel::db::Builder<Order> {
    let mut query = Order::query();

    let q = filters.q.clone().unwrap_or_default().trim().to_string();
    if !q.is_empty() {
        query = query.filter(
            Order::number.contains(q.clone())
                | Order::customer_name.contains(q.clone())
                | Order::customer_email.contains(q),
        );
    }
    if let Some(status) = filters.status.as_deref().filter(|value| !value.is_empty()) {
        query = query.filter(Order::status.eq(status.to_string()));
    }
    if let Some(payment) = filters.payment_status.as_deref().filter(|value| !value.is_empty()) {
        query = query.filter(Order::payment_status.eq(payment.to_string()));
    }

    match filters.sort.as_deref().unwrap_or("newest") {
        "oldest" => query.order_by(Order::created_at.asc()).order_by(Order::id.asc()),
        "total_desc" => query.order_by(Order::total_cents.desc()).order_by(Order::id.desc()),
        "total_asc" => query.order_by(Order::total_cents.asc()).order_by(Order::id.asc()),
        _ => query.order_by(Order::created_at.desc()).order_by(Order::id.desc()),
    }
}

async fn status_counts() -> serde_json::Value {
    let mut map = serde_json::Map::new();
    map.insert("all".to_string(), json!(Order::query().count().await.unwrap_or(0)));
    for status in ORDER_STATUSES {
        let count = Order::query()
            .filter(Order::status.eq(status.to_string()))
            .count()
            .await
            .unwrap_or(0);
        map.insert(status.to_string(), json!(count));
    }
    serde_json::Value::Object(map)
}

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<OrderFilters>,
) -> laravel::Result<Page> {
    ensure_admin(&user).await?;

    let q = filters.q.clone().unwrap_or_default().trim().to_string();
    let status = filters.status.clone().unwrap_or_default();
    let payment_status = filters.payment_status.clone().unwrap_or_default();
    let sort = filters.sort.clone().unwrap_or_else(|| "newest".to_string());

    let orders = filtered_orders(&filters).paginate(15).await?.with_query_string();

    let mut export_params = Vec::new();
    if !q.is_empty() {
        export_params.push(format!("q={}", urlencode(&q)));
    }
    if !status.is_empty() {
        export_params.push(format!("status={}", urlencode(&status)));
    }
    if !payment_status.is_empty() {
        export_params.push(format!("payment_status={}", urlencode(&payment_status)));
    }
    let export_url = if export_params.is_empty() {
        "/admin/orders/export".to_string()
    } else {
        format!("/admin/orders/export?{}", export_params.join("&"))
    };

    Ok(inertia::render(
        "Admin/Orders/Index",
        props! {
            orders,
            statusCounts => status_counts().await,
            exportUrl => export_url,
            orderStatuses => ORDER_STATUSES,
            paymentStatuses => PAYMENT_STATUSES,
            filters => json!({
                "q": q,
                "status": status,
                "payment_status": payment_status,
                "sort": sort,
            }),
        },
    ))
}

fn urlencode(value: &str) -> String {
    value.bytes().fold(String::new(), |mut out, byte| {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
        out
    })
}

pub async fn export(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<OrderFilters>,
) -> laravel::Result<laravel::http::Response> {
    ensure_admin(&user).await?;

    let orders = filtered_orders(&filters).get().await.unwrap_or_default();

    let mut csv = String::from("Number,Customer,Email,Status,Payment,Currency,Subtotal,Shipping,Total,Created At\n");
    for order in &orders {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{}\n",
            csv_field(&order.number),
            csv_field(&order.customer_name),
            csv_field(&order.customer_email),
            csv_field(&order.status),
            csv_field(&order.payment_status),
            csv_field(&order.currency),
            order.subtotal_cents,
            order.shipping_cents,
            order.total_cents,
            order.created_at,
        ));
    }

    Ok(laravel::http::Response::new(csv)
        .with_header("Content-Type", "text/csv; charset=utf-8")
        .with_header("Content-Disposition", "attachment; filename=\"orders.csv\""))
}

pub async fn show(Authenticated(user): Authenticated<User>, order: Order) -> laravel::Result<Page> {
    ensure_admin(&user).await?;

    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .order_by(OrderItem::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let customer = User::query()
        .filter(User::email.eq(order.customer_email.clone()))
        .first()
        .await
        .ok()
        .flatten();

    Ok(inertia::render(
        "Admin/Orders/Show",
        props! {
            order,
            items,
            customer,
            orderStatuses => ORDER_STATUSES,
            paymentStatuses => PAYMENT_STATUSES,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
    Valid(input): Valid<OrderUpdate>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user).await?;

    let old_status = order.status.clone();
    let old_payment = order.payment_status.clone();
    let old_notes = order.notes.clone();
    let status = input.status.clone();
    let payment_status = input.payment_status.clone();
    let notes = input.notes.clone();
    let id = order.id;

    laravel::model::update!(order {
        status: status.clone(),
        payment_status: payment_status.clone(),
        notes: notes.clone(),
    })
    .await?;

    let logger = rupirate_activitylog::ActivityLogger::new("admin", 90, true);
    let _ = logger
        .log("Updated order")
        .caused_by("user", user.id)
        .performed_on("order", id)
        .event("updated")
        .with_properties(json!({
            "old": {"status": old_status, "payment_status": old_payment, "notes": old_notes},
            "attributes": {"status": status, "payment_status": payment_status, "notes": notes}
        }))
        .save()
        .await;

    Ok(Redirect::to(format!("/admin/orders/{id}")).with("status", "Order updated."))
}
