//! REST API v1 (Phase 5a): storefront + admin.
//!
//! Built-ins/packages first: bearer tokens and abilities are
//! rupirate-sanctum, rate limiting is the framework `Throttle`
//! middleware (routes/api.rs), request validation is the framework
//! validator, search matching is rupirate site-search, pricing is the
//! shared store pricing (group -> catalog rules -> cart rules ->
//! coupon). Only the JSON resources and store-domain glue live here.
//!
//! Contract: success is `{ "data": ... }` (lists add `meta`
//! pagination); handler errors are
//! `{ "error": { "code": ..., "message": ... } }`; validation errors
//! keep the framework 422 shape `{ "message": ..., "errors": {...} }`.
//! Money is integer cents in the base currency, with display-currency
//! conversions alongside where the storefront shows them.

use laravel::auth::Authenticated;
use laravel::http::{Response, StatusCode};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use rupirate::site_search::{Document, SiteSearch};
use serde_json::{Value, json};

use crate::checkout_methods::{self, CartMeasure, Destination};
use crate::http::handlers::admin::ensure_admin;
use crate::http::handlers::{cart, checkout};
use crate::inventory::{self, Pool};
use crate::models::{
    Cart, CartItem, Category, Coupon, InventoryItem, InventorySource, Order, OrderItem, Product, ProductComponent,
    ProductVariant, User,
};
use crate::pricing;
use crate::store_context::{self, StoreContext};

pub const API_ABILITIES: &[&str] = &[
    "products:read",
    "products:write",
    "categories:read",
    "categories:write",
    "orders:read",
    "orders:write",
    "customers:read",
    "customers:write",
    "inventory:read",
    "inventory:write",
];

// ---------------------------------------------------------------- helpers

fn data(value: Value) -> Response {
    Response::new(Json(json!({ "data": value })))
}

fn created(value: Value) -> Response {
    Response::new(Json(json!({ "data": value }))).with_status(StatusCode::CREATED)
}

fn error(status: StatusCode, code: &str, message: &str) -> Response {
    Response::new(Json(json!({
        "error": { "code": code, "message": message }
    })))
    .with_status(status)
}

fn not_found(what: &str) -> Response {
    error(StatusCode::NOT_FOUND, "not_found", &format!("{what} not found."))
}

fn unprocessable(code: &str, message: &str) -> Response {
    error(StatusCode::UNPROCESSABLE_ENTITY, code, message)
}

#[laravel::query]
pub struct PageQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

fn page_params(page: Option<i64>, per_page: Option<i64>) -> (i64, i64) {
    (page.unwrap_or(1).max(1), per_page.unwrap_or(20).clamp(1, 100))
}

fn paginate<T>(items: Vec<T>, page: i64, per_page: i64) -> (Vec<T>, Value) {
    let total = items.len() as i64;
    let last_page = ((total + per_page - 1) / per_page).max(1);
    let page = page.min(last_page);
    let start = ((page - 1) * per_page) as usize;
    let slice: Vec<T> = items.into_iter().skip(start).take(per_page as usize).collect();
    let meta = json!({
        "current_page": page,
        "per_page": per_page,
        "total": total,
        "last_page": last_page,
    });
    (slice, meta)
}

fn list(items: Vec<Value>, page: i64, per_page: i64) -> Response {
    let (slice, meta) = paginate(items, page, per_page);
    Response::new(Json(json!({ "data": slice, "meta": meta })))
}

/// The bearer-token user when a valid token is presented. A presented
/// but invalid token is a 401, never a silent guest downgrade (group
/// pricing must not quietly change under a client).
async fn optional_user(request: &Request) -> Result<Option<User>, Response> {
    let Some(token) = request.bearer_token() else {
        return Ok(None);
    };
    let invalid = || {
        error(
            StatusCode::UNAUTHORIZED,
            "invalid_token",
            "The bearer token is invalid or expired.",
        )
    };
    let sanctum = laravel::resolve::<rupirate::sanctum::Sanctum>()
        .await
        .map_err(|_| invalid())?;
    let Some(token) = sanctum.find_token(token).await.map_err(|_| invalid())? else {
        return Err(invalid());
    };
    if token.tokenable_type != std::any::type_name::<User>() {
        return Err(invalid());
    }
    let Ok(id) = token.tokenable_id.parse::<i64>() else {
        return Err(invalid());
    };
    match User::find(id).await {
        Ok(Some(user)) => Ok(Some(user)),
        _ => Err(invalid()),
    }
}

/// Admin API additionally requires the token's user to be an admin;
/// abilities alone never grant admin access.
async fn require_admin(user: &User) -> Result<(), Response> {
    ensure_admin(user).await.map_err(|_| {
        error(
            StatusCode::FORBIDDEN,
            "admin_required",
            "This endpoint requires an admin account.",
        )
    })
}

// -------------------------------------------------------------- resources

fn variant_json(variant: &ProductVariant, context: &StoreContext) -> Value {
    json!({
        "id": variant.id,
        "product_id": variant.product_id,
        "sku": variant.sku,
        "name": variant.name,
        "price_cents": variant.price_cents,
        "compare_at_price_cents": variant.compare_at_price_cents,
        "display_price_cents": context.convert(variant.price_cents),
        "stock": variant.stock,
        "image_url": variant.image_url,
        "options": variant.options.as_deref()
            .and_then(|options| serde_json::from_str::<Value>(options).ok()),
        "is_active": variant.is_active,
        "position": variant.position,
    })
}

fn product_json(product: &Product, context: &StoreContext) -> Value {
    json!({
        "id": product.id,
        "category_id": product.category_id,
        "brand_id": product.brand_id,
        "product_type": product.product_type,
        "attribute_family_id": product.attribute_family_id,
        "tax_category_id": product.tax_category_id,
        "name": product.name,
        "slug": product.slug,
        "description": product.description,
        "price_cents": product.price_cents,
        "compare_at_price_cents": product.compare_at_price_cents,
        "display_price_cents": context.convert(product.price_cents),
        "stock": product.stock,
        "sku": product.sku,
        "image_url": product.image_url,
        "meta_title": product.meta_title,
        "meta_description": product.meta_description,
        "meta_keywords": product.meta_keywords,
        "weight_grams": product.weight_grams,
        "low_stock_threshold": product.low_stock_threshold,
        "backorder_policy": product.backorder_policy,
        "is_featured": product.is_featured,
        "is_active": product.is_active,
        "seller_id": product.seller_id,
        "currency": context.base_currency.code,
        "display_currency": context.currency.code,
        "created_at": product.created_at.to_string(),
        "updated_at": product.updated_at.to_string(),
    })
}

async fn product_detail_json(
    product: &Product,
    context: &StoreContext,
    pricing: &pricing::Pricing,
    include_inactive_variants: bool,
) -> Value {
    let mut variants = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product.id))
        .order_by(ProductVariant::position.asc())
        .order_by(ProductVariant::id.asc())
        .get()
        .await
        .unwrap_or_default();
    if !include_inactive_variants {
        variants.retain(|variant| variant.is_active);
    }
    pricing.apply_to_variants(product, &mut variants);
    let mut value = product_json(product, context);
    if let Some(object) = value.as_object_mut() {
        object.insert(
            "variants".to_string(),
            Value::Array(variants.iter().map(|variant| variant_json(variant, context)).collect()),
        );
    }
    value
}

fn category_json(category: &Category) -> Value {
    json!({
        "id": category.id,
        "parent_id": category.parent_id,
        "name": category.name,
        "slug": category.slug,
        "description": category.description,
        "image_url": category.image_url,
        "position": category.position,
        "is_active": category.is_active,
        "created_at": category.created_at.to_string(),
        "updated_at": category.updated_at.to_string(),
    })
}

fn order_json(order: &Order, items: Option<&[OrderItem]>) -> Value {
    let mut value = json!({
        "id": order.id,
        "number": order.number,
        "user_id": order.user_id,
        "customer_name": order.customer_name,
        "customer_email": order.customer_email,
        "status": order.status,
        "payment_status": order.payment_status,
        "currency": order.currency,
        "subtotal_cents": order.subtotal_cents,
        "shipping_cents": order.shipping_cents,
        "discount_cents": order.discount_cents,
        "rule_discount_cents": order.rule_discount_cents,
        "tax_cents": order.tax_cents,
        "tax_inclusive": order.tax_inclusive,
        "total_cents": order.total_cents,
        "display_currency": order.display_currency,
        "exchange_rate": order.exchange_rate,
        "display_total_cents": order.display_total_cents,
        "shipping_address": order.shipping_address,
        "coupon_code": order.coupon_code,
        "shipping_method_code": order.shipping_method_code,
        "shipping_method_title": order.shipping_method_title,
        "payment_method_code": order.payment_method_code,
        "payment_method_title": order.payment_method_title,
        "customer_group_code": order.customer_group_code,
        "paid_at": order.paid_at.as_ref().map(|at| at.to_string()),
        "notes": order.notes,
        "created_at": order.created_at.to_string(),
        "updated_at": order.updated_at.to_string(),
    });
    if let Some(items) = items
        && let Some(object) = value.as_object_mut()
    {
        object.insert(
            "items".to_string(),
            Value::Array(
                items
                    .iter()
                    .map(|item| {
                        json!({
                            "id": item.id,
                            "product_id": item.product_id,
                            "product_name": item.product_name,
                            "variant_id": item.variant_id,
                            "variant_name": item.variant_name,
                            "sku": item.sku,
                            "quantity": item.quantity,
                            "unit_price_cents": item.unit_price_cents,
                            "original_unit_price_cents": item.original_unit_price_cents,
                            "line_total_cents": item.line_total_cents,
                            "tax_cents": item.tax_cents,
                        })
                    })
                    .collect(),
            ),
        );
    }
    value
}

async fn order_items(order_id: i64) -> Vec<OrderItem> {
    OrderItem::query()
        .filter(OrderItem::order_id.eq(order_id))
        .order_by(OrderItem::id.asc())
        .get()
        .await
        .unwrap_or_default()
}

fn customer_json(user: &User) -> Value {
    json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "phone": user.phone,
        "role": user.role,
        "customer_group_id": user.customer_group_id,
        "email_verified_at": user.email_verified_at.as_ref().map(|at| at.to_string()),
        "anonymized_at": user.anonymized_at.as_ref().map(|at| at.to_string()),
        "created_at": user.created_at.to_string(),
        "updated_at": user.updated_at.to_string(),
    })
}

// ------------------------------------------------------- storefront: catalog

#[laravel::query]
pub struct ProductListQuery {
    pub q: Option<String>,
    pub category: Option<String>,
    pub category_id: Option<i64>,
    pub brand_id: Option<i64>,
    pub product_type: Option<String>,
    pub featured: Option<bool>,
    pub sort: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

pub async fn products_index(Query(query): Query<ProductListQuery>, request: Request) -> laravel::Result<Response> {
    let user = match optional_user(&request).await {
        Ok(user) => user,
        Err(response) => return Ok(response),
    };
    let context = store_context::resolve(&request).await;

    let mut products = Product::query()
        .filter(Product::is_active.eq(true) & Product::approval_status.eq("approved".to_string()))
        .order_by(Product::created_at.desc())
        .order_by(Product::id.desc())
        .get()
        .await
        .unwrap_or_default();

    if let Some(slug) = query.category.as_deref().filter(|value| !value.trim().is_empty()) {
        let category = Category::query()
            .filter(Category::slug.eq(slug.to_string()) & Category::is_active.eq(true))
            .first()
            .await
            .ok()
            .flatten();
        match category {
            Some(category) => products.retain(|product| product.category_id == category.id),
            None => products.clear(),
        }
    }
    if let Some(category_id) = query.category_id {
        products.retain(|product| product.category_id == category_id);
    }
    if let Some(brand_id) = query.brand_id {
        products.retain(|product| product.brand_id == Some(brand_id));
    }
    if let Some(product_type) = query.product_type.as_deref().filter(|value| !value.is_empty()) {
        products.retain(|product| product.product_type == product_type);
    }
    if query.featured == Some(true) {
        products.retain(|product| product.is_featured);
    }

    let search = query.q.clone().unwrap_or_default();
    if !search.trim().is_empty() {
        let expanded = crate::marketing::expand_search(&search).await;
        let index = SiteSearch::new();
        for product in &products {
            index.index(Document::new(
                product.id.to_string(),
                product.name.clone(),
                product.description.clone().unwrap_or_default(),
                format!("/products/{}", product.slug),
            ));
        }
        let mut ids = std::collections::HashSet::new();
        for term in &expanded.queries {
            for hit in index.search(term) {
                ids.insert(hit.document.id);
            }
        }
        products.retain(|product| ids.contains(&product.id.to_string()));
        crate::marketing::log_search(&search, products.len() as i64).await;
    }

    let products = crate::marketplace::filter_sellable(products).await;
    let mut products = store_context::channel_visible_products(context.channel.as_ref(), products).await;
    products = store_context::translate_products(&context.locale_code, products).await;
    match query.sort.as_deref() {
        Some("price_asc") => products.sort_by_key(|product| product.price_cents),
        Some("price_desc") => products.sort_by_key(|product| std::cmp::Reverse(product.price_cents)),
        Some("name") => products.sort_by_key(|product| product.name.to_lowercase()),
        _ => {}
    }
    pricing::Pricing::for_user(user.as_ref())
        .await
        .apply_to_products(&mut products);
    if matches!(query.sort.as_deref(), Some("price_asc")) {
        products.sort_by_key(|product| product.price_cents);
    } else if matches!(query.sort.as_deref(), Some("price_desc")) {
        products.sort_by_key(|product| std::cmp::Reverse(product.price_cents));
    }

    let (page, per_page) = page_params(query.page, query.per_page);
    Ok(list(
        products.iter().map(|product| product_json(product, &context)).collect(),
        page,
        per_page,
    ))
}

pub async fn products_show(Params(slug): Params<String>, request: Request) -> laravel::Result<Response> {
    let user = match optional_user(&request).await {
        Ok(user) => user,
        Err(response) => return Ok(response),
    };
    let context = store_context::resolve(&request).await;
    let product = if let Ok(id) = slug.parse::<i64>() {
        Product::find(id).await.ok().flatten()
    } else {
        Product::query()
            .filter(Product::slug.eq(slug))
            .first()
            .await
            .ok()
            .flatten()
    };
    let Some(product) = product else {
        return Ok(not_found("Product"));
    };
    if !crate::marketplace::product_sellable(&product).await {
        return Ok(not_found("Product"));
    }
    let visible = store_context::channel_visible_products(context.channel.as_ref(), vec![product]).await;
    let Some(product) = visible.into_iter().next() else {
        return Ok(not_found("Product"));
    };
    let mut product = store_context::translate_products(&context.locale_code, vec![product])
        .await
        .into_iter()
        .next()
        .expect("one product");
    let pricing = pricing::Pricing::for_user(user.as_ref()).await;
    pricing.apply_to_products(std::slice::from_mut(&mut product));
    Ok(data(product_detail_json(&product, &context, &pricing, false).await))
}

pub async fn categories_index(Query(query): Query<PageQuery>, request: Request) -> laravel::Result<Response> {
    if let Err(response) = optional_user(&request).await {
        return Ok(response);
    }
    let context = store_context::resolve(&request).await;
    let categories = Category::query()
        .filter(Category::is_active.eq(true))
        .order_by(Category::position.asc())
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let categories = store_context::channel_visible_categories(context.channel.as_ref(), categories).await;
    let categories = store_context::translate_categories(&context.locale_code, categories).await;
    let (page, per_page) = page_params(query.page, query.per_page);
    Ok(list(categories.iter().map(category_json).collect(), page, per_page))
}

pub async fn categories_show(Params(slug): Params<String>, request: Request) -> laravel::Result<Response> {
    if let Err(response) = optional_user(&request).await {
        return Ok(response);
    }
    let context = store_context::resolve(&request).await;
    let category = if let Ok(id) = slug.parse::<i64>() {
        Category::find(id).await.ok().flatten()
    } else {
        Category::query()
            .filter(Category::slug.eq(slug))
            .first()
            .await
            .ok()
            .flatten()
    };
    let Some(category) = category.filter(|category| category.is_active) else {
        return Ok(not_found("Category"));
    };
    let visible = store_context::channel_visible_categories(context.channel.as_ref(), vec![category]).await;
    let Some(category) = visible.into_iter().next() else {
        return Ok(not_found("Category"));
    };
    let category = store_context::translate_categories(&context.locale_code, vec![category])
        .await
        .into_iter()
        .next()
        .expect("one category");
    Ok(data(category_json(&category)))
}

// ---------------------------------------------------------- storefront: cart

/// Resolve the caller's cart: bearer token -> the customer's cart
/// (created on first use); `X-Cart-Token` header -> that guest cart.
async fn resolve_cart(request: &Request) -> Result<(Cart, Option<User>), Response> {
    let user = optional_user(request).await?;
    if let Some(user) = &user {
        let existing = Cart::query()
            .filter(Cart::user_id.eq(user.id))
            .order_by(Cart::id.desc())
            .first()
            .await
            .ok()
            .flatten();
        let cart = match existing {
            Some(cart) => cart,
            None => create!(Cart {
                user_id: Some(user.id),
                session_id: None::<String>,
                currency: "USD".to_string(),
            })
            .await
            .map_err(|_| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "cart_failed",
                    "Could not create a cart.",
                )
            })?,
        };
        return Ok((cart, Some(user.clone())));
    }
    let Some(token) = request
        .header("x-cart-token")
        .map(str::trim)
        .filter(|token| !token.is_empty())
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "cart_token_required",
            "Create a cart with POST /api/v1/cart and send its token as X-Cart-Token, or authenticate.",
        ));
    };
    let cart = Cart::query()
        .filter(Cart::api_token.eq(token.to_string()))
        .first()
        .await
        .ok()
        .flatten();
    match cart {
        Some(cart) => Ok((cart, None)),
        None => Err(not_found("Cart")),
    }
}

async fn cart_json(cart: &Cart, user: Option<&User>, context: &StoreContext) -> Value {
    let validated = cart::validated_cart(cart.id, user)
        .await
        .unwrap_or(cart::ValidatedCart {
            lines: Vec::new(),
            adjusted: false,
            subtotal_cents: 0,
        });
    let outcome = cart::rule_outcome(&validated.lines, user).await;
    json!({
        "id": cart.id,
        "user_id": cart.user_id,
        "currency": context.base_currency.code,
        "display_currency": context.currency.code,
        "items": validated.lines.iter().map(|line| json!({
            "id": line.item.id,
            "product_id": line.product.id,
            "product_name": line.product.name,
            "product_slug": line.product.slug,
            "variant_id": line.item.variant_id,
            "variant_name": line.item.variant_name,
            "quantity": line.item.quantity,
            "unit_price_cents": line.item.unit_price_cents,
            "display_unit_price_cents": context.convert(line.item.unit_price_cents),
            "line_total_cents": line.item.unit_price_cents * line.item.quantity,
        })).collect::<Vec<_>>(),
        "item_count": validated.lines.iter().map(|line| line.item.quantity).sum::<i64>(),
        "subtotal_cents": validated.subtotal_cents,
        "display_subtotal_cents": context.convert(validated.subtotal_cents),
        "rule_discount_cents": outcome.discount_cents,
        "applied_rules": outcome.applied.iter().map(|rule| rule.to_json()).collect::<Vec<_>>(),
        "free_shipping": outcome.free_shipping,
        "adjusted": validated.adjusted,
    })
}

pub async fn cart_create(request: Request) -> laravel::Result<Response> {
    let user = match optional_user(&request).await {
        Ok(user) => user,
        Err(response) => return Ok(response),
    };
    let context = store_context::resolve(&request).await;
    if user.is_some() {
        let (cart, user) = match resolve_cart(&request).await {
            Ok(pair) => pair,
            Err(response) => return Ok(response),
        };
        return Ok(created(cart_json(&cart, user.as_ref(), &context).await));
    }
    let token = laravel::str::random(48);
    let cart = create!(Cart {
        user_id: None::<i64>,
        session_id: None::<String>,
        api_token: Some(token.clone()),
        currency: context.base_currency.code.clone(),
    })
    .await?;
    let mut value = cart_json(&cart, None, &context).await;
    if let Some(object) = value.as_object_mut() {
        // Shown once; send it back as the X-Cart-Token header.
        object.insert("cart_token".to_string(), json!(token));
    }
    Ok(created(value))
}

pub async fn cart_show(request: Request) -> laravel::Result<Response> {
    let (cart, user) = match resolve_cart(&request).await {
        Ok(pair) => pair,
        Err(response) => return Ok(response),
    };
    let context = store_context::resolve(&request).await;
    Ok(data(cart_json(&cart, user.as_ref(), &context).await))
}

#[laravel::input]
#[validate(anyone)]
pub struct AddCartItem {
    pub product_id: i64,
    pub variant_id: Option<i64>,
    #[serde(default = "one")]
    #[validate(min_value(1), max_value(999))]
    pub quantity: i64,
    #[serde(default)]
    pub components: Vec<CartComponentInput>,
}

#[laravel::input]
#[validate(anyone)]
pub struct CartComponentInput {
    pub product_id: i64,
    #[serde(default)]
    pub quantity: i64,
}

fn one() -> i64 {
    1
}

pub async fn cart_add_item(input: ValidRequest<AddCartItem>) -> laravel::Result<Response> {
    let request = input.request();
    let (cart, user) = match resolve_cart(request).await {
        Ok(pair) => pair,
        Err(response) => return Ok(response),
    };
    let Some(product) = Product::find(input.product_id).await? else {
        return Ok(not_found("Product"));
    };
    if !product.is_active {
        return Ok(unprocessable("product_unavailable", "This product is unavailable."));
    }
    let pricing = pricing::Pricing::for_user(user.as_ref()).await;

    if product.product_type == "grouped" {
        let defined = ProductComponent::query()
            .filter(ProductComponent::product_id.eq(product.id) & ProductComponent::kind.eq("grouped".to_string()))
            .order_by(ProductComponent::position.asc())
            .get()
            .await?;
        let mut added = 0;
        for component in &defined {
            let requested = input
                .components
                .iter()
                .find(|choice| choice.product_id == component.component_product_id)
                .map(|choice| choice.quantity)
                .unwrap_or(if input.components.is_empty() {
                    component.quantity
                } else {
                    0
                });
            if requested <= 0 {
                continue;
            }
            if let Some(component_product) = Product::find(component.component_product_id).await?
                && cart::add_line(cart.id, &component_product, None, requested, &pricing).await? > 0
            {
                added += 1;
            }
        }
        if added == 0 {
            return Ok(unprocessable(
                "product_unavailable",
                "Choose at least one available item to add.",
            ));
        }
    } else {
        let variant = cart::resolve_variant(&product, input.variant_id).await?;
        if product.is_configurable() && variant.is_none() {
            return Ok(unprocessable(
                "variant_required",
                "Choose a variant before adding this product.",
            ));
        }
        if input.variant_id.is_some() && variant.is_none() {
            return Ok(not_found("Variant"));
        }
        let quantity = cart::add_line(cart.id, &product, variant.as_ref(), input.quantity, &pricing).await?;
        if quantity == 0 {
            return Ok(unprocessable(
                "product_unavailable",
                "This product is unavailable or out of stock.",
            ));
        }
    }

    let context = store_context::resolve(request).await;
    Ok(data(cart_json(&cart, user.as_ref(), &context).await))
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateCartItem {
    #[validate(min_value(0), max_value(999))]
    pub quantity: i64,
}

pub async fn cart_update_item(
    Params(item_id): Params<i64>,
    input: ValidRequest<UpdateCartItem>,
) -> laravel::Result<Response> {
    let request = input.request();
    let (cart, user) = match resolve_cart(request).await {
        Ok(pair) => pair,
        Err(response) => return Ok(response),
    };
    let item = CartItem::query()
        .filter(CartItem::id.eq(item_id) & CartItem::cart_id.eq(cart.id))
        .first()
        .await?;
    let Some(mut item) = item else {
        return Ok(not_found("Cart item"));
    };
    if input.quantity == 0 {
        item.delete().await?;
    } else {
        update!(item {
            quantity: input.quantity
        })
        .await?;
    }
    // validated_cart caps to stock and reprices on read.
    let context = store_context::resolve(request).await;
    Ok(data(cart_json(&cart, user.as_ref(), &context).await))
}

pub async fn cart_remove_item(Params(item_id): Params<i64>, request: Request) -> laravel::Result<Response> {
    let (cart, user) = match resolve_cart(&request).await {
        Ok(pair) => pair,
        Err(response) => return Ok(response),
    };
    let item = CartItem::query()
        .filter(CartItem::id.eq(item_id) & CartItem::cart_id.eq(cart.id))
        .first()
        .await?;
    let Some(item) = item else {
        return Ok(not_found("Cart item"));
    };
    item.delete().await?;
    let context = store_context::resolve(&request).await;
    Ok(data(cart_json(&cart, user.as_ref(), &context).await))
}

pub async fn cart_clear(request: Request) -> laravel::Result<Response> {
    let (cart, user) = match resolve_cart(&request).await {
        Ok(pair) => pair,
        Err(response) => return Ok(response),
    };
    CartItem::query().filter(CartItem::cart_id.eq(cart.id)).delete().await?;
    let context = store_context::resolve(&request).await;
    Ok(data(cart_json(&cart, user.as_ref(), &context).await))
}

// -------------------------------------------------- storefront: checkout quote

#[laravel::input]
#[validate(anyone)]
pub struct CheckoutQuote {
    pub country: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub shipping_method_code: Option<String>,
    pub coupon_code: Option<String>,
}

/// Price the caller's cart for a destination without placing an order:
/// group/catalog pricing, cart rules, coupon, shipping quotes, tax and
/// the payment methods checkout would offer. Same stacking order as
/// checkout: group -> catalog rules -> cart rules -> coupon.
pub async fn checkout_quote(input: ValidRequest<CheckoutQuote>) -> laravel::Result<Response> {
    let request = input.request();
    let (cart, user) = match resolve_cart(request).await {
        Ok(pair) => pair,
        Err(response) => return Ok(response),
    };
    let context = store_context::resolve(request).await;
    let validated = cart::validated_cart(cart.id, user.as_ref()).await?;
    if validated.lines.is_empty() {
        return Ok(unprocessable("cart_empty", "Your cart is empty."));
    }
    let subtotal = validated.subtotal_cents;
    let outcome = cart::rule_outcome(&validated.lines, user.as_ref()).await;
    let rule_discount = outcome.discount_cents;

    let (coupon_code, coupon_discount) = match input
        .coupon_code
        .as_deref()
        .map(|code| code.trim().to_uppercase())
        .filter(|code| !code.is_empty())
    {
        Some(code) => {
            let coupon = Coupon::query().filter(Coupon::code.eq(code.clone())).first().await?;
            let Some(coupon) = coupon else {
                return Ok(unprocessable("coupon_invalid", "Coupon not found."));
            };
            if let Some(reason) = coupon.ineligibility_reason((subtotal - rule_discount).max(0)) {
                return Ok(unprocessable("coupon_invalid", reason));
            }
            (
                Some(coupon.code.clone()),
                coupon.discount_cents((subtotal - rule_discount).max(0)),
            )
        }
        None => (None, 0),
    };

    let country = input
        .country
        .clone()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(store_context::store_country().await);
    let destination = Destination::new(
        Some(country.as_str()),
        input.state.as_deref(),
        input.postal_code.as_deref(),
    );
    let measure = CartMeasure::from_lines(
        validated
            .lines
            .iter()
            .map(|line| (&line.product, line.item.quantity, line.item.unit_price_cents)),
    );
    let quotes = checkout_methods::shipping_quotes(&measure, &destination).await;
    let selected = match input
        .shipping_method_code
        .as_deref()
        .filter(|code| !code.trim().is_empty())
    {
        Some(code) => match quotes.iter().find(|quote| quote.code == code) {
            Some(quote) => Some(quote.clone()),
            None => {
                return Ok(unprocessable(
                    "shipping_unavailable",
                    "That shipping method is not available for this destination.",
                ));
            }
        },
        None => checkout_methods::default_quote(&quotes).cloned(),
    };
    let shipping = if outcome.free_shipping || !measure.needs_shipping {
        0
    } else {
        selected.as_ref().map(|quote| quote.amount_cents).unwrap_or(0)
    };

    let tax_inclusive = store_context::tax_inclusive_prices().await;
    let line_totals: Vec<i64> = validated
        .lines
        .iter()
        .map(|line| line.item.unit_price_cents * line.item.quantity)
        .collect();
    let discounted_totals = store_context::discounted_line_totals(&line_totals, rule_discount + coupon_discount);
    let mut tax = 0;
    for (line, discounted_total) in validated.lines.iter().zip(discounted_totals) {
        tax += store_context::tax_for_line(
            &line.product,
            discounted_total,
            &country,
            input.state.as_deref(),
            input.postal_code.as_deref(),
            tax_inclusive,
        )
        .await
        .tax_cents;
    }

    let total = (subtotal - rule_discount - coupon_discount + shipping + if tax_inclusive { 0 } else { tax }).max(0);
    let payment_methods = checkout::available_payment_methods(user.as_ref()).await;

    Ok(data(json!({
        "currency": context.base_currency.code,
        "display_currency": context.currency.code,
        "items": validated.lines.iter().map(|line| json!({
            "id": line.item.id,
            "product_id": line.product.id,
            "product_name": line.product.name,
            "variant_id": line.item.variant_id,
            "variant_name": line.item.variant_name,
            "quantity": line.item.quantity,
            "unit_price_cents": line.item.unit_price_cents,
            "line_total_cents": line.item.unit_price_cents * line.item.quantity,
        })).collect::<Vec<_>>(),
        "subtotal_cents": subtotal,
        "rule_discount_cents": rule_discount,
        "applied_rules": outcome.applied.iter().map(|rule| rule.to_json()).collect::<Vec<_>>(),
        "coupon_code": coupon_code,
        "coupon_discount_cents": coupon_discount,
        "shipping_cents": shipping,
        "free_shipping": outcome.free_shipping,
        "needs_shipping": measure.needs_shipping,
        "shipping_methods": quotes.iter().map(|quote| quote.to_json()).collect::<Vec<_>>(),
        "selected_shipping_method": selected.as_ref().map(|quote| quote.code.clone()),
        "tax_cents": tax,
        "tax_inclusive": tax_inclusive,
        "total_cents": total,
        "display_subtotal_cents": context.convert(subtotal),
        "display_tax_cents": context.convert(tax),
        "display_total_cents": context.convert(total),
        "payment_methods": payment_methods.iter().map(|method| json!({
            "code": method.code,
            "title": method.title,
            "description": method.description,
            "kind": method.kind,
        })).collect::<Vec<_>>(),
    })))
}

// -------------------------------------------------- storefront: checkout order

#[laravel::input]
#[validate(anyone)]
pub struct CheckoutOrder {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(max_length(40))]
    pub phone: Option<String>,
    #[validate(max_length(255))]
    pub line1: Option<String>,
    #[validate(max_length(255))]
    pub line2: Option<String>,
    #[validate(max_length(120))]
    pub city: Option<String>,
    #[validate(max_length(120))]
    pub state: Option<String>,
    #[validate(max_length(30))]
    pub postal_code: Option<String>,
    #[validate(max_length(80))]
    pub country: Option<String>,
    #[validate(max_length(100))]
    pub shipping_method_code: Option<String>,
    #[validate(max_length(60))]
    pub payment_method: Option<String>,
    #[validate(max_length(64))]
    pub coupon_code: Option<String>,
    #[validate(max_length(64))]
    pub gift_card_code: Option<String>,
    #[serde(default)]
    pub loyalty_points: i64,
    #[validate(max_length(80))]
    pub purchase_order_number: Option<String>,
}

/// Place an order from the caller's cart (bearer customer or guest
/// `X-Cart-Token`). Uses the same pricing, stock reservation and
/// side-effect engine as the storefront checkout. Returns the created
/// order with `requires_payment` and `checkout_url` (Stripe Checkout)
/// when online payment is due; offline methods return the order as
/// pending/unpaid with instructions available from the quote.
pub async fn checkout_store(input: ValidRequest<CheckoutOrder>) -> laravel::Result<Response> {
    let request = input.request();
    let (cart, user) = match resolve_cart(request).await {
        Ok(pair) => pair,
        Err(response) => return Ok(response),
    };
    let context = store_context::resolve(request).await;
    let outcome = checkout::api_checkout(checkout::ApiCheckoutInput {
        cart_id: cart.id,
        user,
        name: input.name.clone(),
        email: input.email.clone(),
        phone: input.phone.clone(),
        line1: input.line1.clone(),
        line2: input.line2.clone(),
        city: input.city.clone(),
        state: input.state.clone(),
        postal_code: input.postal_code.clone(),
        country: input.country.clone(),
        shipping_method_code: input.shipping_method_code.clone(),
        payment_method: input.payment_method.clone(),
        coupon_code: input.coupon_code.clone(),
        gift_card_code: input.gift_card_code.clone(),
        loyalty_points: input.loyalty_points,
        purchase_order_number: input.purchase_order_number.clone(),
        currency: context.base_currency.code.clone(),
        display_currency: context.currency.code.clone(),
        exchange_rate: context.exchange_rate(),
        channel_id: context.channel.as_ref().map(|channel| channel.id),
        locale_code: context.locale_code.clone(),
    })
    .await?;
    match outcome {
        checkout::ApiCheckoutOutcome::Placed(placed) => {
            let mut body = order_json(&placed.order, Some(&placed.items));
            if let Some(object) = body.as_object_mut() {
                object.insert("payment_method_kind".to_string(), json!(&placed.payment_kind));
                object.insert("requires_payment".to_string(), json!(placed.checkout_url.is_some()));
                object.insert("checkout_url".to_string(), json!(&placed.checkout_url));
            }
            Ok(created(body))
        }
        checkout::ApiCheckoutOutcome::Failed(failure) => Ok(error(failure.status, failure.code, &failure.message)),
    }
}

// ----------------------------------------------------- storefront: own orders

pub async fn orders_index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<PageQuery>,
) -> laravel::Result<Response> {
    let orders = Order::query()
        .filter(Order::user_id.eq(user.id))
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc())
        .get()
        .await
        .unwrap_or_default();
    let (page, per_page) = page_params(query.page, query.per_page);
    Ok(list(
        orders.iter().map(|order| order_json(order, None)).collect(),
        page,
        per_page,
    ))
}

pub async fn orders_show(
    Authenticated(user): Authenticated<User>,
    Params(order_id): Params<i64>,
) -> laravel::Result<Response> {
    let order = Order::query()
        .filter(Order::id.eq(order_id) & Order::user_id.eq(user.id))
        .first()
        .await?;
    let Some(order) = order else {
        return Ok(not_found("Order"));
    };
    let items = order_items(order.id).await;
    Ok(data(order_json(&order, Some(&items))))
}

// ------------------------------------------------------------------ admin

#[laravel::query]
pub struct AdminProductListQuery {
    pub q: Option<String>,
    pub category_id: Option<i64>,
    pub status: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

pub async fn admin_products_index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<AdminProductListQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let context = store_context::resolve(&request).await;
    let mut products = Product::query()
        .order_by(Product::created_at.desc())
        .order_by(Product::id.desc())
        .get()
        .await
        .unwrap_or_default();
    if let Some(q) = query.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        let q = q.to_lowercase();
        products.retain(|product| {
            product.name.to_lowercase().contains(&q)
                || product.slug.to_lowercase().contains(&q)
                || product
                    .sku
                    .as_deref()
                    .map(|sku| sku.to_lowercase().contains(&q))
                    .unwrap_or(false)
        });
    }
    if let Some(category_id) = query.category_id {
        products.retain(|product| product.category_id == category_id);
    }
    match query.status.as_deref() {
        Some("active") => products.retain(|product| product.is_active),
        Some("inactive") => products.retain(|product| !product.is_active),
        _ => {}
    }
    let (page, per_page) = page_params(query.page, query.per_page);
    Ok(list(
        products.iter().map(|product| product_json(product, &context)).collect(),
        page,
        per_page,
    ))
}

pub async fn admin_products_show(
    Authenticated(user): Authenticated<User>,
    Params(product_id): Params<i64>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let Some(product) = Product::find(product_id).await? else {
        return Ok(not_found("Product"));
    };
    let context = store_context::resolve(&request).await;
    // Admin sees catalogue prices, not group/rule pricing.
    let pricing = pricing::Pricing {
        group_id: None,
        group_rules: Default::default(),
        catalog_rules: Vec::new(),
        tier_prices: Default::default(),
        company_id: None,
    };
    Ok(data(product_detail_json(&product, &context, &pricing, true).await))
}

#[laravel::input]
#[validate(anyone)]
pub struct CreateProduct {
    pub category_id: i64,
    pub brand_id: Option<i64>,
    #[serde(default = "simple_type")]
    pub product_type: String,
    pub attribute_family_id: Option<i64>,
    pub tax_category_id: Option<i64>,
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(255))]
    pub slug: String,
    pub description: Option<String>,
    #[validate(min_value(0))]
    pub price_cents: i64,
    pub compare_at_price_cents: Option<i64>,
    #[serde(default)]
    #[validate(min_value(0))]
    pub stock: i64,
    pub sku: Option<String>,
    pub image_url: Option<String>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub meta_keywords: Option<String>,
    pub weight_grams: Option<i64>,
    #[serde(default = "five")]
    pub low_stock_threshold: i64,
    #[serde(default = "deny")]
    pub backorder_policy: String,
    #[serde(default)]
    pub is_featured: bool,
    #[serde(default = "yes")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateProduct {
    pub category_id: Option<i64>,
    pub brand_id: Option<i64>,
    pub product_type: Option<String>,
    pub attribute_family_id: Option<i64>,
    pub tax_category_id: Option<i64>,
    #[validate(max_length(255))]
    pub name: Option<String>,
    #[transform(lowercase)]
    #[validate(max_length(255))]
    pub slug: Option<String>,
    pub description: Option<String>,
    #[validate(min_value(0))]
    pub price_cents: Option<i64>,
    pub compare_at_price_cents: Option<i64>,
    #[validate(min_value(0))]
    pub stock: Option<i64>,
    pub sku: Option<String>,
    pub image_url: Option<String>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub meta_keywords: Option<String>,
    pub weight_grams: Option<i64>,
    pub low_stock_threshold: Option<i64>,
    pub backorder_policy: Option<String>,
    pub is_featured: Option<bool>,
    pub is_active: Option<bool>,
}

fn simple_type() -> String {
    "simple".to_string()
}
fn five() -> i64 {
    5
}
fn deny() -> String {
    "deny".to_string()
}
fn yes() -> bool {
    true
}

async fn slug_taken(slug: &str, ignore_id: Option<i64>) -> bool {
    Product::query()
        .filter(Product::slug.eq(slug.to_string()))
        .get()
        .await
        .unwrap_or_default()
        .iter()
        .any(|product| Some(product.id) != ignore_id)
}

fn valid_product_fields(product_type: &str, backorder_policy: &str) -> Result<(), Response> {
    if !crate::models::PRODUCT_TYPES.contains(&product_type) {
        return Err(unprocessable("invalid_product_type", "Unknown product type."));
    }
    if !crate::models::BACKORDER_POLICIES.contains(&backorder_policy) {
        return Err(unprocessable(
            "invalid_backorder_policy",
            "Backorder policy must be deny, allow or notify.",
        ));
    }
    Ok(())
}

pub async fn admin_products_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<CreateProduct>,
) -> laravel::Result<Response> {
    let request = input.request();
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    if let Err(response) = valid_product_fields(&input.product_type, &input.backorder_policy) {
        return Ok(response);
    }
    if Category::find(input.category_id).await?.is_none() {
        return Ok(unprocessable("category_not_found", "That category does not exist."));
    }
    if slug_taken(&input.slug, None).await {
        return Ok(unprocessable("slug_taken", "That slug is already in use."));
    }
    let stock = input.stock;
    let product = create!(Product {
        category_id: input.category_id,
        brand_id: input.brand_id,
        product_type: input.product_type.clone(),
        attribute_family_id: input.attribute_family_id,
        tax_category_id: input.tax_category_id,
        name: input.name.clone(),
        slug: input.slug.clone(),
        description: input.description.clone(),
        price_cents: input.price_cents,
        compare_at_price_cents: input.compare_at_price_cents,
        stock,
        sku: input.sku.clone(),
        image_url: input.image_url.clone(),
        meta_title: input.meta_title.clone(),
        meta_description: input.meta_description.clone(),
        meta_keywords: input.meta_keywords.clone(),
        weight_grams: input.weight_grams,
        low_stock_threshold: input.low_stock_threshold,
        backorder_policy: input.backorder_policy.clone(),
        is_featured: input.is_featured,
        is_active: input.is_active,
    })
    .await?;
    inventory::set_available(Pool::product(product.id), stock, "api product create").await?;
    let product = Product::find(product.id).await?.unwrap_or(product);
    let context = store_context::resolve(request).await;
    Ok(created(product_json(&product, &context)))
}

pub async fn admin_products_update(
    Authenticated(user): Authenticated<User>,
    Params(product_id): Params<i64>,
    input: ValidRequest<UpdateProduct>,
) -> laravel::Result<Response> {
    let request = input.request();
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let Some(mut product) = Product::find(product_id).await? else {
        return Ok(not_found("Product"));
    };
    let product_type = input
        .product_type
        .clone()
        .unwrap_or_else(|| product.product_type.clone());
    let backorder_policy = input
        .backorder_policy
        .clone()
        .unwrap_or_else(|| product.backorder_policy.clone());
    if let Err(response) = valid_product_fields(&product_type, &backorder_policy) {
        return Ok(response);
    }
    if let Some(category_id) = input.category_id
        && Category::find(category_id).await?.is_none()
    {
        return Ok(unprocessable("category_not_found", "That category does not exist."));
    }
    let old_slug = product.slug.clone();
    let slug = input.slug.clone().unwrap_or_else(|| product.slug.clone());
    if slug_taken(&slug, Some(product.id)).await {
        return Ok(unprocessable("slug_taken", "That slug is already in use."));
    }

    let category_id = input.category_id.unwrap_or(product.category_id);
    let brand_id = input.brand_id.or(product.brand_id);
    let attribute_family_id = input.attribute_family_id.or(product.attribute_family_id);
    let tax_category_id = input.tax_category_id.or(product.tax_category_id);
    let name = input.name.clone().unwrap_or_else(|| product.name.clone());
    let description = input.description.clone().or_else(|| product.description.clone());
    let price_cents = input.price_cents.unwrap_or(product.price_cents);
    let compare_at_price_cents = input.compare_at_price_cents.or(product.compare_at_price_cents);
    let stock = input.stock.unwrap_or(product.stock);
    let sku = input.sku.clone().or_else(|| product.sku.clone());
    let image_url = input.image_url.clone().or_else(|| product.image_url.clone());
    let meta_title = input.meta_title.clone().or_else(|| product.meta_title.clone());
    let meta_description = input
        .meta_description
        .clone()
        .or_else(|| product.meta_description.clone());
    let meta_keywords = input.meta_keywords.clone().or_else(|| product.meta_keywords.clone());
    let weight_grams = input.weight_grams.or(product.weight_grams);
    let low_stock_threshold = input.low_stock_threshold.unwrap_or(product.low_stock_threshold);
    let is_featured = input.is_featured.unwrap_or(product.is_featured);
    let is_active = input.is_active.unwrap_or(product.is_active);

    update!(product {
        category_id,
        brand_id,
        product_type,
        attribute_family_id,
        tax_category_id,
        name,
        slug,
        description,
        price_cents,
        compare_at_price_cents,
        stock,
        sku,
        image_url,
        meta_title,
        meta_description,
        meta_keywords,
        weight_grams,
        low_stock_threshold,
        backorder_policy,
        is_featured,
        is_active
    })
    .await?;
    if old_slug != product.slug {
        crate::marketing::record_slug_redirect(
            &format!("/products/{old_slug}"),
            &format!("/products/{}", product.slug),
        )
        .await;
    }
    if input.stock.is_some() {
        inventory::set_available(Pool::product(product.id), stock, "api product update").await?;
        product = Product::find(product.id).await?.unwrap_or(product);
    }
    crate::webhooks::dispatch_event("product.updated", crate::webhooks::product_payload(&product)).await;
    let context = store_context::resolve(request).await;
    Ok(data(product_json(&product, &context)))
}

pub async fn admin_products_destroy(
    Authenticated(user): Authenticated<User>,
    Params(product_id): Params<i64>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let Some(product) = Product::find(product_id).await? else {
        return Ok(not_found("Product"));
    };
    product.delete().await?;
    Ok(Response::new("").with_status(StatusCode::NO_CONTENT))
}

pub async fn admin_categories_index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<PageQuery>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let categories = Category::query()
        .order_by(Category::position.asc())
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let (page, per_page) = page_params(query.page, query.per_page);
    Ok(list(categories.iter().map(category_json).collect(), page, per_page))
}

pub async fn admin_categories_show(
    Authenticated(user): Authenticated<User>,
    Params(category_id): Params<i64>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let Some(category) = Category::find(category_id).await? else {
        return Ok(not_found("Category"));
    };
    Ok(data(category_json(&category)))
}

#[laravel::input]
#[validate(anyone)]
pub struct CreateCategory {
    pub parent_id: Option<i64>,
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(255))]
    pub slug: String,
    pub description: Option<String>,
    pub image_url: Option<String>,
    #[serde(default)]
    pub position: i64,
    #[serde(default = "yes")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateCategory {
    pub parent_id: Option<i64>,
    #[validate(max_length(255))]
    pub name: Option<String>,
    #[transform(lowercase)]
    #[validate(max_length(255))]
    pub slug: Option<String>,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub position: Option<i64>,
    pub is_active: Option<bool>,
}

async fn category_slug_taken(slug: &str, ignore_id: Option<i64>) -> bool {
    Category::query()
        .filter(Category::slug.eq(slug.to_string()))
        .get()
        .await
        .unwrap_or_default()
        .iter()
        .any(|category| Some(category.id) != ignore_id)
}

async fn valid_parent(parent_id: Option<i64>, own_id: Option<i64>) -> Result<(), Response> {
    let Some(parent_id) = parent_id else {
        return Ok(());
    };
    if Some(parent_id) == own_id {
        return Err(unprocessable("invalid_parent", "A category cannot be its own parent."));
    }
    if Category::find(parent_id).await.ok().flatten().is_none() {
        return Err(unprocessable(
            "parent_not_found",
            "That parent category does not exist.",
        ));
    }
    // Walk up: a descendant as parent would create a cycle.
    let mut cursor = Some(parent_id);
    let mut hops = 0;
    while let Some(id) = cursor {
        if Some(id) == own_id {
            return Err(unprocessable(
                "invalid_parent",
                "That parent would create a category cycle.",
            ));
        }
        hops += 1;
        if hops > 100 {
            break;
        }
        cursor = Category::find(id)
            .await
            .ok()
            .flatten()
            .and_then(|category| category.parent_id);
    }
    Ok(())
}

pub async fn admin_categories_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CreateCategory>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    if let Err(response) = valid_parent(input.parent_id, None).await {
        return Ok(response);
    }
    if category_slug_taken(&input.slug, None).await {
        return Ok(unprocessable("slug_taken", "That slug is already in use."));
    }
    let category = create!(Category {
        parent_id: input.parent_id,
        name: input.name.clone(),
        slug: input.slug.clone(),
        description: input.description.clone(),
        image_url: input.image_url.clone(),
        position: input.position,
        is_active: input.is_active,
    })
    .await?;
    Ok(created(category_json(&category)))
}

pub async fn admin_categories_update(
    Authenticated(user): Authenticated<User>,
    Params(category_id): Params<i64>,
    Valid(input): Valid<UpdateCategory>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let Some(mut category) = Category::find(category_id).await? else {
        return Ok(not_found("Category"));
    };
    let parent_id = input.parent_id.or(category.parent_id);
    if let Err(response) = valid_parent(parent_id, Some(category.id)).await {
        return Ok(response);
    }
    let old_slug = category.slug.clone();
    let slug = input.slug.clone().unwrap_or_else(|| category.slug.clone());
    if category_slug_taken(&slug, Some(category.id)).await {
        return Ok(unprocessable("slug_taken", "That slug is already in use."));
    }
    let name = input.name.clone().unwrap_or_else(|| category.name.clone());
    let description = input.description.clone().or_else(|| category.description.clone());
    let image_url = input.image_url.clone().or_else(|| category.image_url.clone());
    let position = input.position.unwrap_or(category.position);
    let is_active = input.is_active.unwrap_or(category.is_active);
    update!(category {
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
            &format!("/products?category={old_slug}"),
            &format!("/products?category={}", category.slug),
        )
        .await;
    }
    Ok(data(category_json(&category)))
}

pub async fn admin_categories_destroy(
    Authenticated(user): Authenticated<User>,
    Params(category_id): Params<i64>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let Some(category) = Category::find(category_id).await? else {
        return Ok(not_found("Category"));
    };
    let product_count = Product::query()
        .filter(Product::category_id.eq(category.id))
        .count()
        .await
        .unwrap_or(0);
    if product_count > 0 {
        return Ok(unprocessable(
            "category_in_use",
            "Move or delete this category's products first.",
        ));
    }
    category.delete().await?;
    Ok(Response::new("").with_status(StatusCode::NO_CONTENT))
}

#[laravel::query]
pub struct AdminOrderListQuery {
    pub status: Option<String>,
    pub payment_status: Option<String>,
    pub q: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

pub async fn admin_orders_index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<AdminOrderListQuery>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let mut orders = Order::query()
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc())
        .get()
        .await
        .unwrap_or_default();
    if let Some(status) = query.status.as_deref().filter(|value| !value.is_empty()) {
        orders.retain(|order| order.status == status);
    }
    if let Some(payment_status) = query.payment_status.as_deref().filter(|value| !value.is_empty()) {
        orders.retain(|order| order.payment_status == payment_status);
    }
    if let Some(q) = query.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        let q = q.to_lowercase();
        orders.retain(|order| {
            order.number.to_lowercase().contains(&q)
                || order.customer_email.to_lowercase().contains(&q)
                || order.customer_name.to_lowercase().contains(&q)
        });
    }
    let (page, per_page) = page_params(query.page, query.per_page);
    Ok(list(
        orders.iter().map(|order| order_json(order, None)).collect(),
        page,
        per_page,
    ))
}

pub async fn admin_orders_show(
    Authenticated(user): Authenticated<User>,
    Params(order_id): Params<i64>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let Some(order) = Order::find(order_id).await? else {
        return Ok(not_found("Order"));
    };
    let items = order_items(order.id).await;
    Ok(data(order_json(&order, Some(&items))))
}

pub const ORDER_STATUSES: &[&str] = &[
    "pending",
    "processing",
    "partially_shipped",
    "shipped",
    "completed",
    "cancelled",
];
pub const PAYMENT_STATUSES: &[&str] = &["unpaid", "pending", "paid", "failed", "partially_refunded", "refunded"];

#[laravel::input]
#[validate(anyone)]
pub struct UpdateOrderStatus {
    pub status: Option<String>,
    pub payment_status: Option<String>,
    pub notes: Option<String>,
}

/// Status changes go through the same invariants as the admin panel:
/// marking paid deducts stock/grants downloads/invoices via
/// `mark_order_paid`; cancelling an unpaid order releases its
/// reservation. Shipment-derived statuses stay shipment-driven.
pub async fn admin_orders_update(
    Authenticated(user): Authenticated<User>,
    Params(order_id): Params<i64>,
    Valid(input): Valid<UpdateOrderStatus>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let Some(mut order) = Order::find(order_id).await? else {
        return Ok(not_found("Order"));
    };
    let status = input.status.clone().unwrap_or_else(|| order.status.clone());
    let payment_status = input
        .payment_status
        .clone()
        .unwrap_or_else(|| order.payment_status.clone());
    if !ORDER_STATUSES.contains(&status.as_str()) {
        return Ok(unprocessable("invalid_status", "Unknown order status."));
    }
    if !PAYMENT_STATUSES.contains(&payment_status.as_str()) {
        return Ok(unprocessable("invalid_payment_status", "Unknown payment status."));
    }
    if matches!(status.as_str(), "partially_shipped" | "shipped" | "completed") && status != order.status {
        return Ok(unprocessable(
            "status_is_derived",
            "Shipped and completed statuses come from shipments, not direct updates.",
        ));
    }
    if payment_status == "paid" && order.payment_status == "refunded" {
        return Ok(unprocessable(
            "invalid_payment_status",
            "A refunded order cannot be marked paid again.",
        ));
    }
    let old_status = order.status.clone();
    let old_payment = order.payment_status.clone();
    let notes = input.notes.clone().or_else(|| order.notes.clone());
    update!(order {
        status: status.clone(),
        payment_status: payment_status.clone(),
        notes
    })
    .await?;

    if payment_status == "paid" {
        crate::orders::mark_order_paid(order.id, None).await?;
    } else if status == "cancelled" && old_payment != "paid" {
        crate::orders::release_order_reservation(order.id, "cancelled", &payment_status).await?;
    }
    if old_status != status || old_payment != payment_status {
        let _ = crate::sales::record_history(
            order.id,
            Some(user.id),
            "status",
            Some(status.clone()),
            Some(payment_status.clone()),
            Some(format!(
                "Order updated via API: status {old_status} → {status}, payment {old_payment} → {payment_status}."
            )),
            true,
        )
        .await;
    }
    let order = Order::find(order.id).await?.unwrap_or(order);
    let items = order_items(order.id).await;
    Ok(data(order_json(&order, Some(&items))))
}

#[laravel::query]
pub struct AdminCustomerListQuery {
    pub q: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

pub async fn admin_customers_index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<AdminCustomerListQuery>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let mut customers = User::query()
        .order_by(User::created_at.desc())
        .order_by(User::id.desc())
        .get()
        .await
        .unwrap_or_default();
    if let Some(q) = query.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        let q = q.to_lowercase();
        customers
            .retain(|customer| customer.name.to_lowercase().contains(&q) || customer.email.to_lowercase().contains(&q));
    }
    let (page, per_page) = page_params(query.page, query.per_page);
    Ok(list(customers.iter().map(customer_json).collect(), page, per_page))
}

pub async fn admin_customers_show(
    Authenticated(user): Authenticated<User>,
    Params(customer_id): Params<i64>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let Some(customer) = User::find(customer_id).await? else {
        return Ok(not_found("Customer"));
    };
    Ok(data(customer_json(&customer)))
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateCustomer {
    #[validate(max_length(255))]
    pub name: Option<String>,
    #[validate(max_length(40))]
    pub phone: Option<String>,
    pub customer_group_id: Option<i64>,
}

/// Safe fields only: role, email and password are never API-writable.
pub async fn admin_customers_update(
    Authenticated(user): Authenticated<User>,
    Params(customer_id): Params<i64>,
    Valid(input): Valid<UpdateCustomer>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    let Some(mut customer) = User::find(customer_id).await? else {
        return Ok(not_found("Customer"));
    };
    if let Some(group_id) = input.customer_group_id
        && crate::models::CustomerGroup::find(group_id).await?.is_none()
    {
        return Ok(unprocessable("group_not_found", "That customer group does not exist."));
    }
    let name = input.name.clone().unwrap_or_else(|| customer.name.clone());
    let phone = input.phone.clone().or_else(|| customer.phone.clone());
    let customer_group_id = input.customer_group_id.or(customer.customer_group_id);
    update!(customer {
        name,
        phone,
        customer_group_id
    })
    .await?;
    Ok(data(customer_json(&customer)))
}

fn inventory_item_json(item: &InventoryItem, source: Option<&InventorySource>) -> Value {
    json!({
        "id": item.id,
        "inventory_source_id": item.inventory_source_id,
        "source_code": source.map(|source| source.code.clone()),
        "source_name": source.map(|source| source.name.clone()),
        "product_id": item.product_id,
        "variant_id": item.variant_id,
        "quantity": item.quantity,
        "reserved": item.reserved,
        "available": item.available(),
    })
}

#[laravel::query]
pub struct AdminInventoryQuery {
    pub product_id: Option<i64>,
    pub variant_id: Option<i64>,
    pub source_id: Option<i64>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

pub async fn admin_inventory_index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<AdminInventoryQuery>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    inventory::ensure_default_source().await?;
    let mut items = InventoryItem::query()
        .order_by(InventoryItem::product_id.asc())
        .order_by(InventoryItem::id.asc())
        .get()
        .await
        .unwrap_or_default();
    if let Some(product_id) = query.product_id {
        items.retain(|item| item.product_id == product_id);
    }
    if let Some(variant_id) = query.variant_id {
        items.retain(|item| item.variant_id == Some(variant_id));
    }
    if let Some(source_id) = query.source_id {
        items.retain(|item| item.inventory_source_id == source_id);
    }
    let sources = InventorySource::query().get().await.unwrap_or_default();
    let (page, per_page) = page_params(query.page, query.per_page);
    Ok(list(
        items
            .iter()
            .map(|item| {
                inventory_item_json(
                    item,
                    sources.iter().find(|source| source.id == item.inventory_source_id),
                )
            })
            .collect(),
        page,
        per_page,
    ))
}

pub async fn admin_inventory_sources(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    inventory::ensure_default_source().await?;
    let sources = InventorySource::query()
        .order_by(InventorySource::priority.asc())
        .order_by(InventorySource::id.asc())
        .get()
        .await
        .unwrap_or_default();
    Ok(data(Value::Array(
        sources
            .iter()
            .map(|source| {
                json!({
                    "id": source.id,
                    "name": source.name,
                    "code": source.code,
                    "country": source.country,
                    "priority": source.priority,
                    "is_default": source.is_default,
                    "is_active": source.is_active,
                })
            })
            .collect(),
    )))
}

#[laravel::input]
#[validate(anyone)]
pub struct AdjustInventory {
    pub product_id: i64,
    pub variant_id: Option<i64>,
    pub source_id: Option<i64>,
    pub delta: Option<i64>,
    pub quantity: Option<i64>,
    #[validate(max_length(255))]
    pub reason: Option<String>,
}

/// Adjust on-hand stock in one source (default source when omitted),
/// through the inventory ledger so movements and the mirrored
/// product/variant stock stay correct.
pub async fn admin_inventory_adjust(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<AdjustInventory>,
) -> laravel::Result<Response> {
    if let Err(response) = require_admin(&user).await {
        return Ok(response);
    }
    if input.delta.is_some() == input.quantity.is_some() {
        return Ok(unprocessable(
            "invalid_adjustment",
            "Send exactly one of delta or quantity.",
        ));
    }
    let Some(product) = Product::find(input.product_id).await? else {
        return Ok(not_found("Product"));
    };
    let pool = match input.variant_id {
        Some(variant_id) => {
            let variant = ProductVariant::query()
                .filter(ProductVariant::id.eq(variant_id) & ProductVariant::product_id.eq(product.id))
                .first()
                .await?;
            if variant.is_none() {
                return Ok(not_found("Variant"));
            }
            Pool::variant(product.id, variant_id)
        }
        None => Pool::product(product.id),
    };
    let source = match input.source_id {
        Some(source_id) => match InventorySource::find(source_id).await? {
            Some(source) => source,
            None => return Ok(not_found("Inventory source")),
        },
        None => inventory::ensure_default_source().await?,
    };
    let current = inventory::item_for(source.id, pool).await?;
    let target_quantity = match (input.delta, input.quantity) {
        (Some(delta), None) => current.quantity + delta,
        (None, Some(quantity)) => quantity,
        _ => unreachable!("checked above"),
    };
    if target_quantity < 0 || target_quantity < current.reserved {
        return Ok(unprocessable(
            "invalid_adjustment",
            "On-hand quantity cannot go below zero or below the reserved quantity.",
        ));
    }
    let item = inventory::set_quantity(
        source.id,
        pool,
        target_quantity,
        input
            .reason
            .clone()
            .or_else(|| Some("api inventory adjust".to_string())),
    )
    .await?;
    let available = inventory::available(pool).await?;
    let mut value = inventory_item_json(&item, Some(&source));
    if let Some(object) = value.as_object_mut() {
        object.insert("pool_available".to_string(), json!(available));
    }
    Ok(data(value))
}
