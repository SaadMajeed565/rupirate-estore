use laravel::auth::Auth;
use laravel::head::{self, Head, OgImage, OgType};
use laravel::http::Response;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use rupirate::site_search::{Document, SiteSearch};

use crate::http::handlers::cart;
use crate::models::{
    Category, CompareItem, Product, ProductAttribute, ProductComponent, ProductDownload, ProductImage, ProductRelation,
    ProductReview, ProductVariant, User, WishlistItem,
};
use crate::pricing;
use crate::store_context;

#[laravel::query]
pub struct ProductFilters {
    pub category: Option<String>,
    pub seller: Option<String>,
    pub q: Option<String>,
    pub sort: Option<String>,
    pub page: Option<i64>,
}

pub async fn index(
    auth: Auth<User>,
    Query(filters): Query<ProductFilters>,
    request: Request,
) -> laravel::Result<Response> {
    let context = store_context::resolve(&request).await;
    shop(auth, filters, None, &context).await
}

/// Category landing: the Shop page with the category preselected, served
/// at the canonical `/categories/{slug}` URL (audit merge 1) so existing
/// links, rewrites, and the sitemap keep working unchanged.
pub async fn category(
    auth: Auth<User>,
    category: Category,
    Query(mut filters): Query<ProductFilters>,
    request: Request,
) -> laravel::Result<Response> {
    let context = store_context::resolve(&request).await;
    let visible = store_context::channel_visible_categories(context.channel.as_ref(), vec![category]).await;
    let Some(category) = visible.into_iter().next() else {
        laravel::abort!(404);
    };
    let category = store_context::translate_categories(&context.locale_code, vec![category])
        .await
        .into_iter()
        .next()
        .expect("one category");

    let mut head = Head::new().title(&category.name).canonical();
    if let Some(description) = category.description.as_deref().filter(|value| !value.trim().is_empty()) {
        head = head.description(description);
    }
    head::merge(head);

    filters.category = Some(category.slug.clone());
    shop(auth, filters, Some(category), &context).await
}

async fn shop(
    auth: Auth<User>,
    filters: ProductFilters,
    category: Option<Category>,
    context: &store_context::StoreContext,
) -> laravel::Result<Response> {
    let user = auth.user().await.ok().flatten();
    let mut query = Product::query()
        .filter(Product::is_active.eq(true) & Product::approval_status.eq("approved".to_string()))
        .with(Product::category);

    let selected_category = filters.category.clone().unwrap_or_default();
    let selected_seller = filters.seller.clone().unwrap_or_default();
    let search = filters.q.clone().unwrap_or_default();
    let sort = filters.sort.clone().unwrap_or_default();
    let page = filters.page.unwrap_or(1).max(1);
    let per_page: i64 = 12;

    if let Some(category) = &category {
        // Category landing filters by id, preserving the old category
        // page's behavior even for a category hidden from the shop rail.
        query = query.filter(Product::category_id.eq(category.id));
    } else if let Some(category_slug) = filters.category.as_deref().filter(|value| !value.trim().is_empty()) {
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

    // Synonyms/redirects are store data; matching stays with the
    // rupirate site-search index below.
    let expanded_queries = if search.trim().is_empty() {
        vec![search.clone()]
    } else {
        let expanded = crate::marketing::expand_search(&search).await;
        if let Some(target) = expanded.redirect_url {
            crate::marketing::log_search(&search, 1).await;
            return Ok(Response::new(Redirect::to(target)));
        }
        expanded.queries
    };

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
        let mut ids: std::collections::HashSet<String> = std::collections::HashSet::new();
        for query in &expanded_queries {
            for hit in index.search(query) {
                ids.insert(hit.document.id);
            }
        }
        products.retain(|p| ids.contains(&p.id.to_string()));
    }

    match sort.as_str() {
        "price_asc" => products.sort_by_key(|p| p.price_cents),
        "price_desc" => products.sort_by_key(|p| std::cmp::Reverse(p.price_cents)),
        "name" => products.sort_by_key(|a| a.name.to_lowercase()),
        _ => {} // newest already
    }

    let mut products = crate::marketplace::filter_sellable(products).await;
    if !selected_seller.trim().is_empty() {
        match crate::marketplace::seller_by_slug(selected_seller.trim()).await {
            Some(seller) if seller.is_approved() => {
                products.retain(|product| product.seller_id == Some(seller.id));
            }
            _ => products.clear(),
        }
    }
    let products = store_context::channel_visible_products(context.channel.as_ref(), products).await;
    let mut products = store_context::translate_products(&context.locale_code, products).await;
    if sort == "name" {
        products.sort_by_key(|a| a.name.to_lowercase());
    }

    let mut products = products;
    {
        let pricing = pricing::Pricing::for_user(user.as_ref()).await;
        pricing.apply_to_products(&mut products);
    }
    let total = products.len() as i64;
    if !search.trim().is_empty() {
        crate::marketing::log_search(&search, total).await;
    }
    let popular_searches = crate::marketing::popular_searches(8).await;
    let total_pages = ((total + per_page - 1) / per_page).max(1);
    let page = page.min(total_pages);
    let start = ((page - 1) * per_page) as usize;
    let paged: Vec<_> = products.into_iter().skip(start).take(per_page as usize).collect();
    let ratings = rating_props(&paged).await;
    let sellers = crate::marketplace::sellers_for_products(&paged).await;
    let seller_options: Vec<serde_json::Value> = crate::models::Seller::query()
        .filter(crate::models::Seller::status.eq("approved".to_string()))
        .order_by(crate::models::Seller::store_name.asc())
        .get()
        .await
        .unwrap_or_default()
        .iter()
        .map(|seller| serde_json::json!({"id": seller.id, "store_name": seller.store_name, "slug": seller.slug}))
        .collect();

    let categories = Category::query()
        .filter(Category::is_active.eq(true))
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let categories = store_context::channel_visible_categories(context.channel.as_ref(), categories).await;
    let categories = store_context::translate_categories(&context.locale_code, categories).await;

    // `/products?category={slug}` is the same listing as the category
    // landing; point its canonical at the category URL so the two do not
    // compete. The landing itself already merged its head above.
    if category.is_none()
        && let Some(selected) = categories.iter().find(|c| c.slug == selected_category)
    {
        let mut head = Head::new()
            .title(&selected.name)
            .canonical_url(format!("/categories/{}", selected.slug));
        if let Some(description) = selected.description.as_deref().filter(|value| !value.trim().is_empty()) {
            head = head.description(description);
        }
        head::merge(head);
    }

    Ok(Response::new(inertia::render(
        "Products/Index",
        props! {
            "products" => paged,
            ratings,
            categories,
            category,
            filters => serde_json::json!({ "category": selected_category, "seller": selected_seller, "q": search, "sort": sort, "page": page, "totalPages": total_pages, "total": total }),
            sellers,
            sellerOptions => seller_options,
            popularSearches => popular_searches,
        },
    )))
}

pub(crate) async fn rating_props(products: &[Product]) -> serde_json::Value {
    let ids: Vec<i64> = products.iter().map(|product| product.id).collect();
    let summaries = pricing::rating_summaries(&ids).await;
    let mut map = serde_json::Map::new();
    for product in products {
        map.insert(product.id.to_string(), pricing::rating_json(summaries.get(&product.id)));
    }
    serde_json::Value::Object(map)
}

async fn relation_products(product_id: i64, kind: &str) -> Vec<Product> {
    let relations = ProductRelation::query()
        .filter(ProductRelation::product_id.eq(product_id) & ProductRelation::kind.eq(kind.to_string()))
        .order_by(ProductRelation::position.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut products = Vec::new();
    for relation in relations {
        if let Ok(Some(related)) = Product::find(relation.related_product_id).await
            && related.is_sellable()
        {
            products.push(related);
        }
    }
    products
}

pub async fn show(auth: Auth<User>, product: Product, request: Request) -> laravel::Result<Page> {
    let user = auth.user().await.ok().flatten();
    let pricing = pricing::Pricing::for_user(user.as_ref()).await;
    let context = store_context::resolve(&request).await;
    if !crate::marketplace::product_sellable(&product).await {
        laravel::abort!(404);
    }
    let visible = store_context::channel_visible_products(context.channel.as_ref(), vec![product]).await;
    let Some(product) = visible.into_iter().next() else {
        laravel::abort!(404);
    };
    let mut product = store_context::translate_products(&context.locale_code, vec![product])
        .await
        .into_iter()
        .next()
        .expect("one product");
    pricing.apply_to_products(std::slice::from_mut(&mut product));
    // Server-rendered head metadata via the framework's head support.
    let mut head = Head::new()
        .title(product.meta_title.as_deref().unwrap_or(&product.name))
        .og_type(OgType::Website)
        .canonical();
    if let Some(description) = product
        .meta_description
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .or(product.description.as_deref())
    {
        head = head.description(description);
    }
    if let Some(keywords) = product
        .meta_keywords
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        head = head.meta("keywords", keywords);
    }
    let og_image = product
        .image_url
        .clone()
        .unwrap_or_else(|| format!("/og/products/{}", product.slug));
    head = head.og_image(OgImage::new(og_image).alt(&product.name));
    head::merge(head);

    let mut related = relation_products(product.id, "related").await;
    if related.is_empty() {
        related = Product::query()
            .filter(
                Product::is_active.eq(true)
                    & Product::approval_status.eq("approved".to_string())
                    & Product::category_id.eq(product.category_id)
                    & Product::id.ne(product.id),
            )
            .with(Product::category)
            .order_by(Product::created_at.desc())
            .limit(4)
            .get()
            .await
            .unwrap_or_default();
    }
    let up_sell = relation_products(product.id, "up_sell").await;

    let mut related = store_context::translate_products(
        &context.locale_code,
        store_context::channel_visible_products(context.channel.as_ref(), related).await,
    )
    .await;
    pricing.apply_to_products(&mut related);
    let up_sell = store_context::translate_products(
        &context.locale_code,
        store_context::channel_visible_products(context.channel.as_ref(), up_sell).await,
    )
    .await;
    let mut up_sell = up_sell;
    pricing.apply_to_products(&mut up_sell);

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
    let mut variants = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product.id) & ProductVariant::is_active.eq(true))
        .order_by(ProductVariant::position.asc())
        .order_by(ProductVariant::id.asc())
        .get()
        .await
        .unwrap_or_default();
    pricing.apply_to_variants(&product, &mut variants);

    let component_rows = ProductComponent::query()
        .filter(ProductComponent::product_id.eq(product.id))
        .order_by(ProductComponent::position.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut components = Vec::new();
    for component in component_rows {
        if let Ok(Some(component_product)) = Product::find(component.component_product_id).await
            && component_product.is_sellable()
        {
            let mut component_product = component_product;
            pricing.apply_to_products(std::slice::from_mut(&mut component_product));
            components.push(serde_json::json!({
                "id": component.id,
                "kind": component.kind,
                "quantity": component.quantity,
                "is_required": component.is_required,
                "product": component_product,
            }));
        }
    }

    // Download file names only; URLs are delivered through entitlements.
    let download_names: Vec<String> = if product.product_type == "downloadable" {
        ProductDownload::query()
            .filter(ProductDownload::product_id.eq(product.id))
            .order_by(ProductDownload::position.asc())
            .get()
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|download| download.name)
            .collect()
    } else {
        Vec::new()
    };

    let available_stock = cart::available_stock(&product, None).await.unwrap_or(product.stock);

    let reviews = ProductReview::query()
        .filter(ProductReview::product_id.eq(product.id) & ProductReview::status.eq("approved".to_string()))
        .order_by(ProductReview::created_at.desc())
        .order_by(ProductReview::id.desc())
        .limit(50)
        .get()
        .await
        .unwrap_or_default();
    let summaries = pricing::rating_summaries(&[product.id]).await;
    let rating = pricing::rating_json(summaries.get(&product.id));
    let session_id = request
        .session()
        .ok()
        .map(|session| session.id().to_string())
        .unwrap_or_default();
    let in_wishlist = match &user {
        Some(user) => WishlistItem::query()
            .filter(WishlistItem::user_id.eq(user.id) & WishlistItem::product_id.eq(product.id))
            .exists()
            .await
            .unwrap_or(false),
        None => false,
    };
    let in_compare = CompareItem::query()
        .filter(
            CompareItem::product_id.eq(product.id)
                & (CompareItem::session_id.eq(session_id.clone())
                    | match &user {
                        Some(user) => CompareItem::user_id.eq(Some(user.id)),
                        None => CompareItem::user_id.eq(Some(-1)),
                    }),
        )
        .exists()
        .await
        .unwrap_or(false);

    // Phase 6a: booking slots and subscription plans for this product.
    let booking_slots: Vec<serde_json::Value> = if product.product_type == "booking" {
        crate::extensions::upcoming_slots(product.id, 14)
            .await
            .iter()
            .map(|slot| slot.to_json())
            .collect()
    } else {
        Vec::new()
    };
    let subscription_plans: Vec<serde_json::Value> = crate::models::SubscriptionPlan::query()
        .filter(
            crate::models::SubscriptionPlan::product_id.eq(product.id)
                & crate::models::SubscriptionPlan::is_active.eq(true),
        )
        .order_by(crate::models::SubscriptionPlan::position.asc())
        .get()
        .await
        .unwrap_or_default()
        .iter()
        .map(|plan| {
            serde_json::json!({
                "id": plan.id,
                "name": plan.name,
                "interval_label": plan.interval_label(),
                "trial_days": plan.trial_days,
                "discount_basis_points": plan.discount_basis_points,
                "price_cents": plan.discounted_price(product.price_cents),
            })
        })
        .collect();

    let seller = match product.seller_id {
        Some(seller_id) => match crate::models::Seller::find(seller_id).await.ok().flatten() {
            Some(seller) if seller.is_approved() => {
                let rating = crate::marketplace::seller_rating(seller.id).await;
                crate::marketplace::seller_json(&seller, rating)
            }
            _ => serde_json::Value::Null,
        },
        None => serde_json::Value::Null,
    };

    Ok(inertia::render(
        "Products/Show",
        props! {
            product,
            category,
            images,
            attributes,
            variants,
            components,
            downloadNames => download_names,
            availableStock => available_stock,
            relatedProducts => related,
            upSellProducts => up_sell,
            reviews,
            rating,
            inWishlist => in_wishlist,
            inCompare => in_compare,
            signedIn => user.is_some(),
            bookingSlots => booking_slots,
            subscriptionPlans => subscription_plans,
            seller,
        },
    ))
}
