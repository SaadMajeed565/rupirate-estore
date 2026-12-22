use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::products::rating_props;
use crate::models::{Category, Product, User};
use crate::pricing;
use crate::store_context;

pub async fn show(auth: Auth<User>, request: Request) -> laravel::Result<Page> {
    let user = auth.user().await.ok().flatten();
    let context = store_context::resolve(&request).await;
    let featured_products = Product::query()
        .filter(
            Product::is_active.eq(true)
                & Product::approval_status.eq("approved".to_string())
                & Product::is_featured.eq(true),
        )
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
        .filter(Product::is_active.eq(true) & Product::approval_status.eq("approved".to_string()))
        .with(Product::category)
        .order_by(Product::created_at.desc())
        .limit(4)
        .get()
        .await
        .unwrap_or_default();

    let featured_products = crate::marketplace::filter_sellable(featured_products).await;
    let new_arrivals = crate::marketplace::filter_sellable(new_arrivals).await;
    let mut featured_products = store_context::translate_products(
        &context.locale_code,
        store_context::channel_visible_products(context.channel.as_ref(), featured_products).await,
    )
    .await;
    let categories = store_context::translate_categories(
        &context.locale_code,
        store_context::channel_visible_categories(context.channel.as_ref(), categories).await,
    )
    .await;
    let mut new_arrivals = store_context::translate_products(
        &context.locale_code,
        store_context::channel_visible_products(context.channel.as_ref(), new_arrivals).await,
    )
    .await;

    {
        let pricing = pricing::Pricing::for_user(user.as_ref()).await;
        pricing.apply_to_products(&mut featured_products);
        pricing.apply_to_products(&mut new_arrivals);
    }
    let mut all: Vec<Product> = featured_products.clone();
    all.extend(new_arrivals.iter().cloned());
    let ratings = rating_props(&all).await;
    let sellers = crate::marketplace::sellers_for_products(&all).await;
    // Live product counts per category for the home category tiles.
    let catalog = Product::query()
        .filter(Product::is_active.eq(true) & Product::approval_status.eq("approved".to_string()))
        .get()
        .await
        .unwrap_or_default();
    let catalog = crate::marketplace::filter_sellable(catalog).await;
    let catalog = store_context::channel_visible_products(context.channel.as_ref(), catalog).await;
    let mut category_counts = serde_json::Map::new();
    for category in &categories {
        let count = catalog.iter().filter(|p| p.category_id == category.id).count();
        category_counts.insert(category.id.to_string(), serde_json::json!(count));
    }
    let category_counts = serde_json::Value::Object(category_counts);

    let banners =
        crate::marketing::active_banners(context.channel.as_ref().map(|channel| channel.id), &context.locale_code)
            .await;
    let blocks =
        crate::marketing::active_blocks(context.channel.as_ref().map(|channel| channel.id), &context.locale_code).await;

    Ok(inertia::render(
        "Home",
        props! {
            featuredProducts => featured_products,
            categories,
            categoryCounts => category_counts,
            newArrivals => new_arrivals,
            ratings,
            sellers,
            banners,
            blocks,
        },
    ))
}
