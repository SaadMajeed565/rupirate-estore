use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::admin::ensure_permission;
use crate::models::{Coupon, User};

fn default_true() -> bool {
    true
}

#[laravel::query]
pub struct CouponFilters {
    #[validate(max_length(100))]
    pub q: Option<String>,
    #[validate(one_of(["active", "inactive"]))]
    pub status: Option<String>,
    #[validate(one_of(["newest", "oldest", "code", "used"]))]
    pub sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCoupon {
    #[transform(uppercase)]
    #[validate(required, max_length(50), unique(Coupon::code))]
    pub code: String,
    #[validate(required, one_of(["percent", "fixed"]))]
    pub kind: String,
    #[validate(required, min_value(1))]
    pub value: i64,
    #[validate(min_value(0))]
    pub min_order_cents: i64,
    #[validate(min_value(1))]
    pub usage_limit: Option<i64>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateCoupon {
    #[transform(uppercase)]
    #[validate(required, max_length(50), unique(Coupon::code, ignore = route("coupon")))]
    pub code: String,
    #[validate(required, one_of(["percent", "fixed"]))]
    pub kind: String,
    #[validate(required, min_value(1))]
    pub value: i64,
    #[validate(min_value(0))]
    pub min_order_cents: i64,
    #[validate(min_value(1))]
    pub usage_limit: Option<i64>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn validate_discount(kind: &str, value: i64) -> laravel::Result<()> {
    if kind == "percent" && value > 100 {
        invalid!(value => "Percentage discounts cannot exceed 100.");
    }
    Ok(())
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CouponFilters>,
) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;

    let q = filters.q.clone().unwrap_or_default().trim().to_string();
    let status = filters.status.clone().unwrap_or_default();
    let sort = filters.sort.clone().unwrap_or_else(|| "newest".to_string());

    let mut query = Coupon::query();

    if !q.is_empty() {
        query = query.filter(Coupon::code.contains(q.clone()));
    }
    match status.as_str() {
        "active" => query = query.filter(Coupon::is_active.eq(true)),
        "inactive" => query = query.filter(Coupon::is_active.eq(false)),
        _ => {}
    }
    query = match sort.as_str() {
        "oldest" => query.order_by(Coupon::created_at.asc()).order_by(Coupon::id.asc()),
        "code" => query.order_by(Coupon::code.asc()).order_by(Coupon::id.asc()),
        "used" => query.order_by(Coupon::used_count.desc()).order_by(Coupon::id.desc()),
        _ => query.order_by(Coupon::created_at.desc()).order_by(Coupon::id.desc()),
    };

    let coupons = query.paginate(15).await?.with_query_string();

    Ok(inertia::render(
        "Admin/Coupons/Index",
        props! {
            coupons,
            filters => serde_json::json!({
                "q": q,
                "status": status,
                "sort": sort,
            }),
        },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;

    Ok(inertia::render("Admin/Coupons/Create", props! {}))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreCoupon>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    validate_discount(&input.kind, input.value)?;

    let _ = create!(Coupon {
        code: input.code,
        kind: input.kind,
        value: input.value,
        min_order_cents: input.min_order_cents,
        usage_limit: input.usage_limit,
        used_count: 0i64,
        is_active: input.is_active,
        starts_at: None::<laravel::time::Timestamp>,
        ends_at: None::<laravel::time::Timestamp>,
    })
    .await?;

    Ok(Redirect::to("/admin/promotions?tab=coupons").with("status", "Coupon created."))
}

pub async fn edit(Authenticated(user): Authenticated<User>, coupon: Coupon) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;

    Ok(inertia::render("Admin/Coupons/Edit", props! { coupon }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut coupon: Coupon,
    Valid(input): Valid<UpdateCoupon>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    validate_discount(&input.kind, input.value)?;

    let id = coupon.id;
    let code = input.code;
    let kind = input.kind;
    let value = input.value;
    let min_order_cents = input.min_order_cents;
    let usage_limit = input.usage_limit;
    let is_active = input.is_active;

    laravel::model::update!(coupon {
        code,
        kind,
        value,
        min_order_cents,
        usage_limit,
        is_active
    })
    .await?;

    Ok(Redirect::to(format!("/admin/coupons/{id}/edit")).with("status", "Coupon updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, coupon: Coupon) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;

    coupon.delete().await?;

    Ok(Redirect::to("/admin/promotions?tab=coupons").with("status", "Coupon deleted."))
}
