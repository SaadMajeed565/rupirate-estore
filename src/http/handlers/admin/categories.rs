use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::admin::ensure_permission;
use crate::models::{Category, CategoryTranslation, Channel, ChannelCategory, Product, User};
use crate::store_context;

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
    #[serde(default)]
    pub channel_ids: Vec<i64>,
    #[serde(default)]
    pub translations: Vec<CategoryTranslationInput>,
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
    #[serde(default)]
    pub channel_ids: Vec<i64>,
    #[serde(default)]
    pub translations: Vec<CategoryTranslationInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CategoryTranslationInput {
    #[validate(required, max_length(35))]
    pub locale_code: String,
    #[validate(max_length(255))]
    pub name: Option<String>,
    #[validate(max_length(5000))]
    pub description: Option<String>,
}

async fn sync_category_platform(
    category_id: i64,
    channel_ids: Vec<i64>,
    translations: Vec<CategoryTranslationInput>,
) -> laravel::Result<()> {
    ChannelCategory::query()
        .filter(ChannelCategory::category_id.eq(category_id))
        .delete()
        .await?;
    let mut seen = std::collections::HashSet::new();
    for channel_id in channel_ids {
        if seen.insert(channel_id) && Channel::find(channel_id).await?.is_some() {
            let _ = create!(ChannelCategory {
                channel_id,
                category_id
            })
            .await?;
        }
    }
    CategoryTranslation::query()
        .filter(CategoryTranslation::category_id.eq(category_id))
        .delete()
        .await?;
    for translation in translations {
        let name = translation.name.filter(|value| !value.trim().is_empty());
        let description = translation.description.filter(|value| !value.trim().is_empty());
        if name.is_none() && description.is_none() {
            continue;
        }
        let _ = create!(CategoryTranslation {
            category_id,
            locale_code: translation.locale_code.trim().to_string(),
            name,
            description,
        })
        .await?;
    }
    Ok(())
}

async fn platform_props() -> (Vec<Channel>, Vec<crate::models::StoreLocale>) {
    store_context::ensure_defaults().await;
    let channels = Channel::query()
        .order_by(Channel::name.asc())
        .get()
        .await
        .unwrap_or_default();
    (channels, store_context::active_locales().await)
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CategoryFilters>,
) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;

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
    ensure_permission(&user, "catalog.manage").await?;
    let categories = Category::query()
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let (channels, locales) = platform_props().await;
    Ok(inertia::render(
        "Admin/Categories/Create",
        props! { categories, channels, locales },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreCategory>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;

    let channel_ids = input.channel_ids.clone();
    let translations = input.translations;
    let category = create!(Category {
        parent_id: input.parent_id,
        name: input.name,
        slug: input.slug,
        description: input.description,
        image_url: input.image_url,
        position: input.position,
        is_active: input.is_active,
    })
    .await?;
    sync_category_platform(category.id, channel_ids, translations).await?;

    Ok(Redirect::to("/admin/categories").with("status", "Category created."))
}

pub async fn edit(Authenticated(user): Authenticated<User>, category: Category) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;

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
    let (channels, locales) = platform_props().await;
    let channel_ids: Vec<i64> = ChannelCategory::query()
        .filter(ChannelCategory::category_id.eq(category.id))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| row.channel_id)
        .collect();
    let translations = CategoryTranslation::query()
        .filter(CategoryTranslation::category_id.eq(category.id))
        .get()
        .await
        .unwrap_or_default();
    Ok(inertia::render(
        "Admin/Categories/Edit",
        props! { category, categories, channels, locales, translations, "channelIds" => channel_ids, "productCount" => product_count },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut category: Category,
    Valid(input): Valid<UpdateCategory>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;

    let channel_ids = input.channel_ids.clone();
    let translations = input.translations;
    let parent_id = input.parent_id.filter(|id| *id != category.id);
    let name = input.name;
    let old_slug = category.slug.clone();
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
    if old_slug != category.slug {
        crate::marketing::record_slug_redirect(
            &format!("/categories/{old_slug}"),
            &format!("/categories/{}", category.slug),
        )
        .await;
    }
    sync_category_platform(category.id, channel_ids, translations).await?;

    Ok(Redirect::to(format!("/admin/categories/{}/edit", category.slug)).with("status", "Category updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, category: Category) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;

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
