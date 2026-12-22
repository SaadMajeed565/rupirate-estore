use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::admin::ensure_permission;
use crate::models::{Brand, Product, User};

fn default_true() -> bool {
    true
}

#[laravel::query]
pub struct BrandFilters {
    #[validate(max_length(100))]
    pub q: Option<String>,
    #[validate(one_of(["active", "inactive"]))]
    pub status: Option<String>,
    #[validate(one_of(["name", "newest", "oldest", "products"]))]
    pub sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreBrand {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(255), unique(Brand::slug))]
    pub slug: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateBrand {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(255), unique(Brand::slug, ignore = route("brand")))]
    pub slug: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<BrandFilters>,
) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;
    let q = filters.q.clone().unwrap_or_default().trim().to_string();
    let status = filters.status.clone().unwrap_or_default();
    let sort = filters.sort.clone().unwrap_or_else(|| "name".to_string());
    let mut query = Brand::query().with_count(Brand::products);
    if !q.is_empty() {
        query = query.filter(Brand::name.contains(q.clone()) | Brand::slug.contains(q.clone()));
    }
    match status.as_str() {
        "active" => query = query.filter(Brand::is_active.eq(true)),
        "inactive" => query = query.filter(Brand::is_active.eq(false)),
        _ => {}
    }
    query = match sort.as_str() {
        "newest" => query.order_by(Brand::created_at.desc()).order_by(Brand::id.desc()),
        "oldest" => query.order_by(Brand::created_at.asc()).order_by(Brand::id.asc()),
        "products" => query.order_by(Brand::products.count().desc()).order_by(Brand::id.asc()),
        _ => query.order_by(Brand::name.asc()).order_by(Brand::id.asc()),
    };
    let brands = query.paginate(15).await?.with_query_string();
    Ok(inertia::render(
        "Admin/Brands/Index",
        props! {
            brands,
            filters => serde_json::json!({ "q": q, "status": status, "sort": sort }),
        },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;
    Ok(inertia::render("Admin/Brands/Create", props! {}))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreBrand>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;
    let _ = create!(Brand {
        name: input.name,
        slug: input.slug,
        description: input.description,
        is_active: input.is_active,
    })
    .await?;
    Ok(Redirect::to("/admin/brands").with("status", "Brand created."))
}

pub async fn edit(Authenticated(user): Authenticated<User>, brand: Brand) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;
    let product_count = Product::query()
        .filter(Product::brand_id.eq(brand.id))
        .count()
        .await
        .unwrap_or(0);
    Ok(inertia::render(
        "Admin/Brands/Edit",
        props! { brand, "productCount" => product_count },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut brand: Brand,
    Valid(input): Valid<UpdateBrand>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;
    let name = input.name;
    let slug = input.slug;
    let description = input.description;
    let is_active = input.is_active;
    laravel::model::update!(brand {
        name,
        slug,
        description,
        is_active
    })
    .await?;
    Ok(Redirect::to(format!("/admin/brands/{}/edit", brand.slug)).with("status", "Brand updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, brand: Brand) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;
    Product::query()
        .filter(Product::brand_id.eq(brand.id))
        .update()
        .brand_id(None::<i64>)
        .await?;
    brand.delete().await?;
    Ok(Redirect::to("/admin/brands").with("status", "Brand deleted."))
}
