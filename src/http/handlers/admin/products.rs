use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::admin::ensure_admin;
use crate::models::{Brand, Category, Product, ProductAttribute, ProductImage, User};

fn default_true() -> bool {
    true
}

#[laravel::query]
pub struct ProductFilters {
    #[validate(max_length(100))]
    pub q: Option<String>,
    pub category: Option<i64>,
    #[validate(one_of(["active", "inactive", "featured", "low_stock", "out_of_stock"]))]
    pub status: Option<String>,
    #[validate(one_of(["newest", "oldest", "name", "price_asc", "price_desc", "stock_asc", "stock_desc"]))]
    pub sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreProduct {
    #[validate(required, exists(Category::id))]
    pub category_id: i64,
    pub brand_id: Option<i64>,
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(255), unique(Product::slug))]
    pub slug: String,
    #[validate(max_length(5000))]
    pub description: Option<String>,
    #[validate(required, min_value(0))]
    pub price_cents: i64,
    #[validate(min_value(0))]
    pub compare_at_price_cents: Option<i64>,
    #[validate(required, min_value(0))]
    pub stock: i64,
    #[validate(max_length(100))]
    pub sku: Option<String>,
    #[validate(max_length(500))]
    pub image_url: Option<String>,
    #[serde(default)]
    pub gallery_urls: Vec<String>,
    #[serde(default)]
    pub attributes: Vec<ProductAttributeInput>,
    #[serde(default)]
    pub is_featured: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProductAttributeInput {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, max_length(255))]
    pub value: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProduct {
    #[validate(required, exists(Category::id))]
    pub category_id: i64,
    pub brand_id: Option<i64>,
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(255), unique(Product::slug, ignore = route("product")))]
    pub slug: String,
    #[validate(max_length(5000))]
    pub description: Option<String>,
    #[validate(required, min_value(0))]
    pub price_cents: i64,
    #[validate(min_value(0))]
    pub compare_at_price_cents: Option<i64>,
    #[validate(required, min_value(0))]
    pub stock: i64,
    #[validate(max_length(100))]
    pub sku: Option<String>,
    #[validate(max_length(500))]
    pub image_url: Option<String>,
    #[serde(default)]
    pub gallery_urls: Vec<String>,
    #[serde(default)]
    pub attributes: Vec<ProductAttributeInput>,
    #[serde(default)]
    pub is_featured: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkProducts {
    #[validate(required, one_of(["activate", "deactivate", "feature", "unfeature", "delete"]))]
    pub action: String,
    #[validate(bail, required, max_items(100), each(exists(Product::id)))]
    pub ids: Vec<i64>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ProductFilters>,
) -> laravel::Result<Page> {
    ensure_admin(&user).await?;

    let q = filters.q.clone().unwrap_or_default().trim().to_string();
    let status = filters.status.clone().unwrap_or_default();
    let sort = filters.sort.clone().unwrap_or_else(|| "newest".to_string());
    let category = filters.category;

    let mut query = Product::query().with(Product::category);

    if let Some(category_id) = category {
        query = query.filter(Product::category_id.eq(category_id));
    }
    if !q.is_empty() {
        query = query.filter(
            Product::name.contains(q.clone()) | Product::slug.contains(q.clone()) | Product::sku.contains(q.clone()),
        );
    }
    match status.as_str() {
        "active" => query = query.filter(Product::is_active.eq(true)),
        "inactive" => query = query.filter(Product::is_active.eq(false)),
        "featured" => query = query.filter(Product::is_featured.eq(true)),
        "low_stock" => query = query.filter(Product::stock.le(10i64)),
        "out_of_stock" => query = query.filter(Product::stock.eq(0i64)),
        _ => {}
    }
    query = match sort.as_str() {
        "oldest" => query.order_by(Product::created_at.asc()).order_by(Product::id.asc()),
        "name" => query.order_by(Product::name.asc()).order_by(Product::id.asc()),
        "price_asc" => query.order_by(Product::price_cents.asc()).order_by(Product::id.asc()),
        "price_desc" => query.order_by(Product::price_cents.desc()).order_by(Product::id.asc()),
        "stock_asc" => query.order_by(Product::stock.asc()).order_by(Product::id.asc()),
        "stock_desc" => query.order_by(Product::stock.desc()).order_by(Product::id.asc()),
        _ => query.order_by(Product::created_at.desc()).order_by(Product::id.desc()),
    };

    let products = query.paginate(15).await?.with_query_string();
    let categories = Category::query()
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();

    Ok(inertia::render(
        "Admin/Products/Index",
        props! {
            products,
            categories,
            filters => serde_json::json!({
                "q": q,
                "category": category,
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
    let brands = Brand::query()
        .order_by(Brand::name.asc())
        .get()
        .await
        .unwrap_or_default();

    Ok(inertia::render("Admin/Products/Create", props! { categories, brands }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreProduct>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user).await?;

    let product = create!(Product {
        category_id: input.category_id,
        brand_id: input.brand_id,
        name: input.name,
        slug: input.slug,
        description: input.description,
        price_cents: input.price_cents,
        compare_at_price_cents: input.compare_at_price_cents,
        stock: input.stock,
        sku: input.sku,
        image_url: input.image_url,
        is_featured: input.is_featured,
        is_active: input.is_active,
    })
    .await?;

    for (i, url) in input
        .gallery_urls
        .into_iter()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .enumerate()
    {
        let _ = create!(ProductImage {
            product_id: product.id,
            url,
            position: i as i64
        })
        .await?;
    }
    for (i, attr) in input
        .attributes
        .into_iter()
        .filter(|a| !a.name.trim().is_empty() && !a.value.trim().is_empty())
        .enumerate()
    {
        let _ = create!(ProductAttribute {
            product_id: product.id,
            name: attr.name.trim().to_string(),
            value: attr.value.trim().to_string(),
            position: i as i64
        })
        .await?;
    }

    Ok(Redirect::to("/admin/products").with("status", "Product created."))
}

pub async fn edit(Authenticated(user): Authenticated<User>, product: Product) -> laravel::Result<Page> {
    ensure_admin(&user).await?;

    let categories = Category::query()
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let brands = Brand::query()
        .order_by(Brand::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let images = ProductImage::query()
        .filter(ProductImage::product_id.eq(product.id))
        .order_by(ProductImage::position.asc())
        .get()
        .await
        .unwrap_or_default();
    let attributes = ProductAttribute::query()
        .filter(ProductAttribute::product_id.eq(product.id))
        .order_by(ProductAttribute::position.asc())
        .get()
        .await
        .unwrap_or_default();

    Ok(inertia::render(
        "Admin/Products/Edit",
        props! { product, categories, brands, images, attributes },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut product: Product,
    Valid(input): Valid<UpdateProduct>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user).await?;

    let category_id = input.category_id;
    let brand_id = input.brand_id;
    let name = input.name;
    let slug = input.slug;
    let description = input.description;
    let price_cents = input.price_cents;
    let compare_at_price_cents = input.compare_at_price_cents;
    let stock = input.stock;
    let sku = input.sku;
    let image_url = input.image_url;
    let is_featured = input.is_featured;
    let is_active = input.is_active;

    laravel::model::update!(product {
        category_id,
        brand_id,
        name,
        slug,
        description,
        price_cents,
        compare_at_price_cents,
        stock,
        sku,
        image_url,
        is_featured,
        is_active
    })
    .await?;

    ProductImage::query()
        .filter(ProductImage::product_id.eq(product.id))
        .delete()
        .await?;
    for (i, url) in input
        .gallery_urls
        .into_iter()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .enumerate()
    {
        let _ = create!(ProductImage {
            product_id: product.id,
            url,
            position: i as i64
        })
        .await?;
    }
    ProductAttribute::query()
        .filter(ProductAttribute::product_id.eq(product.id))
        .delete()
        .await?;
    for (i, attr) in input
        .attributes
        .into_iter()
        .filter(|a| !a.name.trim().is_empty() && !a.value.trim().is_empty())
        .enumerate()
    {
        let _ = create!(ProductAttribute {
            product_id: product.id,
            name: attr.name.trim().to_string(),
            value: attr.value.trim().to_string(),
            position: i as i64
        })
        .await?;
    }

    Ok(Redirect::to(format!("/admin/products/{}/edit", product.slug)).with("status", "Product updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, product: Product) -> laravel::Result<Redirect> {
    ensure_admin(&user).await?;

    product.delete().await?;

    Ok(Redirect::to("/admin/products").with("status", "Product deleted."))
}

pub async fn bulk(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<BulkProducts>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user).await?;

    let action = input.action.clone();
    let ids = input.ids.clone();
    let matched = Product::query().filter(Product::id.is_in(ids));

    match action.as_str() {
        "activate" => {
            matched.update().is_active(true).await?;
        }
        "deactivate" => {
            matched.update().is_active(false).await?;
        }
        "feature" => {
            matched.update().is_featured(true).await?;
        }
        "unfeature" => {
            matched.update().is_featured(false).await?;
        }
        "delete" => {
            matched.delete().await?;
        }
        _ => {}
    }

    Ok(Redirect::back().with("status", "Products updated."))
}
