use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use rupirate_site_search::{Document, SiteSearch};

use crate::models::{Category, Product, ProductAttribute, ProductImage};

#[laravel::query]
pub struct ProductFilters {
    pub category: Option<String>,
    pub q: Option<String>,
    pub sort: Option<String>,
    pub page: Option<i64>,
}

pub async fn index(Query(filters): Query<ProductFilters>) -> laravel::Result<Page> {
    let mut query = Product::query()
        .filter(Product::is_active.eq(true))
        .with(Product::category);

    let selected_category = filters.category.clone().unwrap_or_default();
    let search = filters.q.clone().unwrap_or_default();
    let sort = filters.sort.clone().unwrap_or_default();
    let page = filters.page.unwrap_or(1).max(1);
    let per_page: i64 = 12;

    if let Some(category_slug) = filters.category.as_deref().filter(|value| !value.trim().is_empty()) {
        let categories = Category::query()
            .filter(Category::slug.eq(category_slug.to_string()) & Category::is_active.eq(true))
            .get()
            .await
            .unwrap_or_default();

        if let Some(category) = categories.first() {
            query = query.filter(Product::category_id.eq(category.id));
        }
    }

    let mut products = query
        .order_by(Product::created_at.desc())
        .get()
        .await
        .unwrap_or_default();

    if !search.trim().is_empty() {
        let index = SiteSearch::new();
        for p in &products {
            index.index(Document::new(
                p.id.to_string(),
                p.name.clone(),
                p.description.clone().unwrap_or_default(),
                format!("/products/{}", p.slug),
            ));
        }
        let hits = index.search(&search);
        let ids: std::collections::HashSet<String> = hits.into_iter().map(|h| h.document.id).collect();
        products.retain(|p| ids.contains(&p.id.to_string()));
    }

    match sort.as_str() {
        "price_asc" => products.sort_by_key(|p| p.price_cents),
        "price_desc" => products.sort_by_key(|p| std::cmp::Reverse(p.price_cents)),
        "name" => products.sort_by_key(|a| a.name.to_lowercase()),
        _ => {} // newest already
    }

    let total = products.len() as i64;
    let total_pages = ((total + per_page - 1) / per_page).max(1);
    let page = page.min(total_pages);
    let start = ((page - 1) * per_page) as usize;
    let paged: Vec<_> = products.into_iter().skip(start).take(per_page as usize).collect();

    let categories = Category::query()
        .filter(Category::is_active.eq(true))
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();

    Ok(inertia::render(
        "Products/Index",
        props! {
            "products" => paged,
            categories,
            filters => serde_json::json!({ "category": selected_category, "q": search, "sort": sort, "page": page, "totalPages": total_pages, "total": total }),
        },
    ))
}

pub async fn show(product: Product) -> laravel::Result<Page> {
    let related = Product::query()
        .filter(Product::is_active.eq(true) & Product::category_id.eq(product.category_id) & Product::id.ne(product.id))
        .with(Product::category)
        .order_by(Product::created_at.desc())
        .limit(4)
        .get()
        .await
        .unwrap_or_default();

    let category = Category::query()
        .filter(Category::id.eq(product.category_id))
        .first()
        .await
        .ok()
        .flatten();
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
        "Products/Show",
        props! {
            product,
            category,
            images,
            attributes,
            relatedProducts => related,
        },
    ))
}

pub async fn category(category: Category) -> laravel::Result<Page> {
    let products = Product::query()
        .filter(Product::is_active.eq(true) & Product::category_id.eq(category.id))
        .with(Product::category)
        .order_by(Product::created_at.desc())
        .get()
        .await
        .unwrap_or_default();

    let categories = Category::query()
        .filter(Category::is_active.eq(true))
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();

    Ok(inertia::render(
        "Products/Category",
        props! {
            category,
            products,
            categories,
        },
    ))
}
