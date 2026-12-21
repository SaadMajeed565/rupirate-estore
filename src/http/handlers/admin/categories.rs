use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::admin::ensure_admin;
use crate::models::{Category, Product, User};

fn default_true() -> bool {
    true
}

#[laravel::query]
pub struct CategoryFilters {
    #[validate(max_length(100))]
    pub q: Option<String>,
    #[validate(one_of(["active", "inactive"]))]
    pub status: Option<String>,
    #[validate(one_of(["newest", "oldest", "name", "products"]))]
    pub sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCategory {
    pub parent_id: Option<i64>,
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(255), unique(Category::slug))]
    pub slug: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    #[validate(max_length(500))]
    pub image_url: Option<String>,
    #[serde(default)]
    pub position: i64,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateCategory {
    pub parent_id: Option<i64>,
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(255), unique(Category::slug, ignore = route("category")))]
    pub slug: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    #[validate(max_length(500))]
    pub image_url: Option<String>,
    #[serde(default)]
    pub position: i64,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CategoryFilters>,
) -> laravel::Result<Page> {
    ensure_admin(&user).await?;

    let q = filters.q.clone().unwrap_or_default().trim().to_string();
    let status = filters.status.clone().unwrap_or_default();
    let sort = filters.sort.clone().unwrap_or_else(|| "name".to_string());

    let mut query = Category::query().with_count(Category::products);

    if !q.is_empty() {
        query = query.filter(
            Category::name.contains(q.clone())
                | Category::slug.contains(q.clone())
                | Category::description.contains(q.clone()),
        );
    }
    match status.as_str() {
        "active" => query = query.filter(Category::is_active.eq(true)),
        "inactive" => query = query.filter(Category::is_active.eq(false)),
        _ => {}
    }
    query = match sort.as_str() {
        "newest" => query
            .order_by(Category::created_at.desc())
            .order_by(Category::id.desc()),
        "oldest" => query.order_by(Category::created_at.asc()).order_by(Category::id.asc()),
        "products" => query
            .order_by(Category::products.count().desc())
            .order_by(Category::id.asc()),
        _ => query.order_by(Category::name.asc()).order_by(Category::id.asc()),
    };

    let categories = query.paginate(15).await?.with_query_string();

    Ok(inertia::render(
        "Admin/Categories/Index",
        props! {
            categories,
            filters => serde_json::json!({
                "q": q,
                "status": status,
                "sort": sort,
            }),
        },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin(&user).await?;
    let categories = Category::query()
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    Ok(inertia::render("Admin/Categories/Create", props! { categories }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreCategory>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user).await?;

    let _ = create!(Category {
        parent_id: input.parent_id,
        name: input.name,
        slug: input.slug,
        description: input.description,
        image_url: input.image_url,
        position: input.position,
        is_active: input.is_active,
    })
    .await?;

    Ok(Redirect::to("/admin/categories").with("status", "Category created."))
}

pub async fn edit(Authenticated(user): Authenticated<User>, category: Category) -> laravel::Result<Page> {
    ensure_admin(&user).await?;

    let product_count = Product::query()
        .filter(Product::category_id.eq(category.id))
        .count()
        .await
        .unwrap_or(0);

    let categories = Category::query()
        .filter(Category::id.ne(category.id))
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    Ok(inertia::render(
        "Admin/Categories/Edit",
        props! { category, categories, "productCount" => product_count },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut category: Category,
    Valid(input): Valid<UpdateCategory>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user).await?;

    let parent_id = input.parent_id.filter(|id| *id != category.id);
    let name = input.name;
    let slug = input.slug;
    let description = input.description;
    let image_url = input.image_url;
    let position = input.position;
    let is_active = input.is_active;

    laravel::model::update!(category {
        parent_id,
        name,
        slug,
        description,
        image_url,
        position,
        is_active
    })
    .await?;

    Ok(Redirect::to(format!("/admin/categories/{}/edit", category.slug)).with("status", "Category updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, category: Category) -> laravel::Result<Redirect> {
    ensure_admin(&user).await?;

    let product_count = Product::query()
        .filter(Product::category_id.eq(category.id))
        .count()
        .await
        .unwrap_or(0);

    if product_count > 0 {
        return Ok(Redirect::to("/admin/categories")
            .with("status", "Move or delete this category's products before deleting it."));
    }

    category.delete().await?;

    Ok(Redirect::to("/admin/categories").with("status", "Category deleted."))
}
