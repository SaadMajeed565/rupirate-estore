use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::admin::{ensure_admin, ensure_permission};
use crate::models::{CustomerGroup, Order, User};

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
    pub customer_group_id: Option<i64>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CustomerFilters>,
) -> laravel::Result<Page> {
    ensure_permission(&user, "customers.manage").await?;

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
    ensure_permission(&admin, "customers.manage").await?;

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

    let groups = CustomerGroup::query()
        .order_by(CustomerGroup::position.asc())
        .order_by(CustomerGroup::id.asc())
        .get()
        .await
        .unwrap_or_default();
    Ok(inertia::render(
        "Admin/Customers/Show",
        props! {
            customer,
            groups,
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
    let customer_group_id = match input.customer_group_id {
        Some(group_id) if group_id > 0 => {
            if CustomerGroup::find(group_id).await?.is_none() {
                return Ok(Redirect::to(format!("/admin/customers/{id}"))
                    .with("status", "That customer group no longer exists."));
            }
            Some(group_id)
        }
        _ => None,
    };
    laravel::model::update!(customer {
        role,
        customer_group_id
    })
    .await?;

    Ok(Redirect::to(format!("/admin/customers/{id}")).with("status", "Customer updated."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkCustomers {
    #[validate(required, one_of(["delete"]))]
    pub action: String,
    #[validate(bail, required, max_items(100))]
    pub ids: Vec<i64>,
}

/// Mass delete from the customers datagrid (Phase 6d). Admin accounts
/// and the acting admin are never deleted this way.
pub async fn bulk(
    Authenticated(admin): Authenticated<User>,
    Valid(input): Valid<BulkCustomers>,
) -> laravel::Result<Redirect> {
    ensure_permission(&admin, "customers.manage").await?;
    let mut deleted = 0;
    for id in &input.ids {
        if *id == admin.id {
            continue;
        }
        if let Ok(Some(customer)) = User::find(*id).await
            && customer.role != "admin"
        {
            customer.delete().await?;
            deleted += 1;
        }
    }
    Ok(Redirect::back().with(
        "status",
        format!("Deleted {deleted} customer(s). Admin accounts are kept."),
    ))
}

#[laravel::query]
pub struct ExportIds {
    #[validate(max_length(2000))]
    pub ids: Option<String>,
}

fn parse_ids(ids: &Option<String>) -> Vec<i64> {
    ids.as_deref()
        .unwrap_or_default()
        .split(',')
        .filter_map(|part| part.trim().parse::<i64>().ok())
        .take(500)
        .collect()
}

/// CSV export of the datagrid selection (Phase 6d).
pub async fn bulk_export(
    Authenticated(admin): Authenticated<User>,
    Query(query): Query<ExportIds>,
) -> laravel::Result<laravel::http::Response> {
    ensure_permission(&admin, "customers.manage").await?;
    let ids = parse_ids(&query.ids);
    let customers = User::query()
        .filter(User::id.is_in(ids))
        .order_by(User::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut csv = String::from("ID,Name,Email,Role,Joined\n");
    for customer in &customers {
        csv.push_str(&format!(
            "{},{},{},{},{}\n",
            customer.id,
            customer.name.replace(',', " "),
            customer.email,
            customer.role,
            customer.created_at,
        ));
    }
    Ok(laravel::http::Response::new(csv)
        .with_header("Content-Type", "text/csv; charset=utf-8")
        .with_header("Content-Disposition", "attachment; filename=\"customers.csv\""))
}
