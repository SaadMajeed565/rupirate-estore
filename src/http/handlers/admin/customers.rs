use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::admin::ensure_admin;
use crate::models::{Order, User};

#[laravel::query]
pub struct CustomerFilters {
    #[validate(max_length(100))]
    pub q: Option<String>,
    #[validate(one_of(["admin", "customer"]))]
    pub role: Option<String>,
    #[validate(one_of(["newest", "oldest", "name", "orders"]))]
    pub sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CustomerRoleUpdate {
    #[validate(required, one_of(["admin", "customer"]))]
    pub role: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CustomerFilters>,
) -> laravel::Result<Page> {
    ensure_admin(&user).await?;

    let q = filters.q.clone().unwrap_or_default().trim().to_string();
    let role = filters.role.clone().unwrap_or_default();
    let sort = filters.sort.clone().unwrap_or_else(|| "newest".to_string());

    let mut query = User::query().with_count(User::orders);

    if !q.is_empty() {
        query = query.filter(User::name.contains(q.clone()) | User::email.contains(q.clone()));
    }
    if !role.is_empty() {
        query = query.filter(User::role.eq(role.clone()));
    }
    query = match sort.as_str() {
        "oldest" => query.order_by(User::created_at.asc()).order_by(User::id.asc()),
        "name" => query.order_by(User::name.asc()).order_by(User::id.asc()),
        "orders" => query.order_by(User::orders.count().desc()).order_by(User::id.desc()),
        _ => query.order_by(User::created_at.desc()).order_by(User::id.desc()),
    };

    let customers = query.paginate(15).await?.with_query_string();

    Ok(inertia::render(
        "Admin/Customers/Index",
        props! {
            customers,
            filters => serde_json::json!({
                "q": q,
                "role": role,
                "sort": sort,
            }),
        },
    ))
}

pub async fn show(Authenticated(admin): Authenticated<User>, customer: User) -> laravel::Result<Page> {
    ensure_admin(&admin).await?;

    let orders = Order::query()
        .filter(Order::user_id.eq(customer.id) | Order::customer_email.eq(customer.email.clone()))
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc())
        .get()
        .await
        .unwrap_or_default();

    let order_count = orders.len();
    let total_spent_cents: i64 = orders
        .iter()
        .filter(|order| order.status != "cancelled")
        .map(|order| order.total_cents)
        .sum();

    Ok(inertia::render(
        "Admin/Customers/Show",
        props! {
            customer,
            orders,
            "stats" => serde_json::json!({
                "orderCount": order_count,
                "totalSpentCents": total_spent_cents,
            }),
        },
    ))
}

pub async fn update(
    Authenticated(admin): Authenticated<User>,
    mut customer: User,
    Valid(input): Valid<CustomerRoleUpdate>,
) -> laravel::Result<Redirect> {
    ensure_admin(&admin).await?;

    let id = customer.id;
    if admin.id == customer.id && input.role != "admin" {
        return Ok(
            Redirect::to(format!("/admin/customers/{id}")).with("status", "You cannot remove your own admin role.")
        );
    }

    let role = input.role;
    laravel::model::update!(customer { role }).await?;

    Ok(Redirect::to(format!("/admin/customers/{id}")).with("status", "Customer role updated."))
}
