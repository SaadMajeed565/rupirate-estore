use laravel::inertia::{self, Page, props};

use crate::models::{Category, Product};

pub async fn show() -> laravel::Result<Page> {
    let featured_products = Product::query()
        .filter(Product::is_active.eq(true) & Product::is_featured.eq(true))
        .with(Product::category)
        .order_by(Product::created_at.desc())
        .limit(8)
        .get()
        .await
        .unwrap_or_default();

    let categories = Category::query()
        .filter(Category::is_active.eq(true))
        .order_by(Category::name.asc())
        .limit(6)
        .get()
        .await
        .unwrap_or_default();

    let new_arrivals = Product::query()
        .filter(Product::is_active.eq(true))
        .with(Product::category)
        .order_by(Product::created_at.desc())
        .limit(4)
        .get()
        .await
        .unwrap_or_default();

    Ok(inertia::render(
        "Home",
        props! {
            featuredProducts => featured_products,
            categories,
            newArrivals => new_arrivals,
        },
    ))
}
