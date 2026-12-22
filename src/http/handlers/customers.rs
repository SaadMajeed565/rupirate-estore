use laravel::auth::{Auth, Authenticated};
use laravel::cookie::Cookie;
use laravel::http::Response;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::cart;
use crate::models::ProductVariant;
use crate::models::{
    AccountDeletionRequest, Address, CompareItem, CookieConsent, Order, OrderItem, Product, ProductAttribute,
    ProductReview, ReviewHelpfulVote, User, WishlistItem,
};
use crate::pricing;

fn account_props(user: &User) -> serde_json::Value {
    serde_json::json!({ "name": user.name, "email": user.email, "role": user.role })
}

pub(crate) fn session_id(request: &Request) -> String {
    request
        .session()
        .ok()
        .map(|session| session.id().to_string())
        .unwrap_or_default()
}

// ---- Wishlist ----

#[laravel::input]
#[validate(authenticated)]
pub struct WishlistForm {
    #[validate(required, exists(Product::id))]
    pub product_id: i64,
    pub variant_id: Option<i64>,
}

pub(crate) async fn wishlist_props(user: &User) -> serde_json::Value {
    let items = WishlistItem::query()
        .filter(WishlistItem::user_id.eq(user.id))
        .order_by(WishlistItem::created_at.desc())
        .get()
        .await
        .unwrap_or_default();
    let pricing = pricing::Pricing::for_user(Some(user)).await;
    let mut payload = Vec::new();
    for item in &items {
        if let Ok(Some(mut product)) = Product::find(item.product_id).await {
            pricing.apply_to_products(std::slice::from_mut(&mut product));
            let mut variant = match item.variant_id {
                Some(variant_id) => ProductVariant::find(variant_id).await.ok().flatten(),
                None => None,
            };
            if let Some(variant) = variant.as_mut() {
                pricing.apply_to_variants(&product, std::slice::from_mut(variant));
            }
            payload.push(serde_json::json!({
                "id": item.id,
                "variant_id": item.variant_id,
                "variant": variant,
                "product": product,
                "created_at": item.created_at,
            }));
        }
    }
    serde_json::json!(payload)
}

pub async fn wishlist_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<WishlistForm>,
) -> laravel::Result<Redirect> {
    let existing = WishlistItem::query()
        .filter(
            WishlistItem::user_id.eq(user.id)
                & WishlistItem::product_id.eq(input.product_id)
                & match input.variant_id {
                    Some(id) => WishlistItem::variant_id.eq(id),
                    None => WishlistItem::variant_id.is_null(),
                },
        )
        .first()
        .await?;
    if existing.is_none() {
        let _ = create!(WishlistItem {
            user_id: user.id,
            product_id: input.product_id,
            variant_id: input.variant_id,
        })
        .await?;
    }
    Ok(Redirect::back().with("status", "Saved to your wishlist."))
}

pub async fn wishlist_destroy(
    Authenticated(user): Authenticated<User>,
    item: WishlistItem,
) -> laravel::Result<Redirect> {
    if item.user_id != user.id {
        laravel::abort!(404);
    }
    item.delete().await?;
    Ok(Redirect::back().with("status", "Removed from your wishlist."))
}

pub async fn wishlist_move_to_cart(
    Authenticated(user): Authenticated<User>,
    item: WishlistItem,
    request: Request,
) -> laravel::Result<Redirect> {
    if item.user_id != user.id {
        laravel::abort!(404);
    }
    let Some(product) = Product::find(item.product_id).await? else {
        laravel::abort!(404);
    };
    let variant = cart::resolve_variant(&product, item.variant_id).await?;
    if product.is_configurable() && variant.is_none() {
        return Ok(Redirect::to(format!("/products/{}", product.slug))
            .with("status", "Choose an option before adding this product to your cart."));
    }
    let pricing = pricing::Pricing::for_user(Some(&user)).await;
    let current = cart::current_cart(&request).await?;
    let added = cart::add_line(current.id, &product, variant.as_ref(), 1, &pricing).await?;
    if added == 0 {
        return Ok(Redirect::back().with("status", "This product is currently unavailable."));
    }
    item.delete().await?;
    Ok(Redirect::to("/cart").with("status", "Moved to your cart."))
}

// ---- Compare ----

#[laravel::input]
#[validate(anyone)]
pub struct CompareForm {
    #[validate(required, exists(Product::id))]
    pub product_id: i64,
}

async fn compare_items(user: Option<&User>, session: &str) -> Vec<CompareItem> {
    let mut query = CompareItem::query().order_by(CompareItem::created_at.asc());
    query = match user {
        Some(user) => {
            query.filter(CompareItem::user_id.eq(Some(user.id)) | CompareItem::session_id.eq(session.to_string()))
        }
        None => query.filter(CompareItem::session_id.eq(session.to_string())),
    };
    query.get().await.unwrap_or_default()
}

pub(crate) async fn compare_props(user: Option<&User>, session: &str) -> serde_json::Value {
    let items = compare_items(user, session).await;
    let pricing = pricing::Pricing::for_user(user).await;

    let mut products: Vec<Product> = Vec::new();
    let mut entries: Vec<serde_json::Value> = Vec::new();
    for item in &items {
        if products.iter().any(|product| product.id == item.product_id) {
            continue;
        }
        if let Ok(Some(mut product)) = Product::find(item.product_id).await
            && product.is_active
        {
            pricing.apply_to_products(std::slice::from_mut(&mut product));
            entries.push(serde_json::json!({ "id": item.id, "product": product.clone() }));
            products.push(product);
        }
    }

    // Attribute comparison table: union of attribute names across products.
    let ids: Vec<i64> = products.iter().map(|product| product.id).collect();
    let attributes = if ids.is_empty() {
        Vec::new()
    } else {
        ProductAttribute::query()
            .filter(ProductAttribute::product_id.is_in(ids.clone()))
            .order_by(ProductAttribute::position.asc())
            .get()
            .await
            .unwrap_or_default()
    };
    let mut names: Vec<String> = Vec::new();
    for attribute in &attributes {
        if !names.contains(&attribute.name) {
            names.push(attribute.name.clone());
        }
    }
    let rows: Vec<serde_json::Value> = names
        .iter()
        .map(|name| {
            let values: Vec<serde_json::Value> = products
                .iter()
                .map(|product| {
                    let value = attributes
                        .iter()
                        .find(|attribute| attribute.product_id == product.id && &attribute.name == name)
                        .map(|attribute| attribute.value.clone());
                    serde_json::json!(value)
                })
                .collect();
            serde_json::json!({ "name": name, "values": values })
        })
        .collect();
    let summaries = pricing::rating_summaries(&ids).await;
    let entries: Vec<serde_json::Value> = entries
        .into_iter()
        .map(|mut entry| {
            let product_id = entry["product"]["id"].as_i64().unwrap_or_default();
            entry["rating"] = pricing::rating_json(summaries.get(&product_id));
            entry
        })
        .collect();

    serde_json::json!({ "entries": entries, "attributeRows": rows })
}

/// Guests keep the standalone compare page (session list); signed-in
/// customers land on the Saved hub's Compare tab.
pub async fn compare_index(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    let user = auth.user().await.ok().flatten();
    if user.is_some() {
        return Ok(Response::new(Redirect::to("/account/saved?tab=compare")));
    }
    let props = compare_props(None, &session_id(&request)).await;
    Ok(Response::new(inertia::render(
        "Products/Compare",
        props! {
            entries => props["entries"].clone(),
            attributeRows => props["attributeRows"].clone(),
        },
    )))
}

pub async fn compare_store(auth: Auth<User>, input: ValidRequest<CompareForm>) -> laravel::Result<Redirect> {
    let request = input.request();
    let user = auth.user().await.ok().flatten();
    let session = session_id(request);
    let existing = compare_items(user.as_ref(), &session)
        .await
        .into_iter()
        .any(|item| item.product_id == input.product_id);
    if !existing {
        let _ = create!(CompareItem {
            user_id: user.as_ref().map(|user| user.id),
            session_id: Some(session),
            product_id: input.product_id,
        })
        .await?;
    }
    Ok(Redirect::back().with("status", "Added to compare."))
}

pub async fn compare_destroy(auth: Auth<User>, item: CompareItem, request: Request) -> laravel::Result<Redirect> {
    let user = auth.user().await.ok().flatten();
    let owns = item.session_id.as_deref() == Some(session_id(&request).as_str())
        || (user.is_some() && item.user_id == user.as_ref().map(|user| user.id));
    if !owns {
        laravel::abort!(404);
    }
    item.delete().await?;
    Ok(Redirect::back().with("status", "Removed from compare."))
}

// ---- Reviews ----

#[laravel::input]
#[validate(authenticated)]
pub struct ReviewForm {
    #[validate(required, min_value(1), max_value(5))]
    pub rating: i64,
    #[validate(max_length(255))]
    pub title: Option<String>,
    #[validate(required, max_length(5000))]
    pub body: String,
}

pub async fn review_store(
    Authenticated(user): Authenticated<User>,
    product: Product,
    Valid(input): Valid<ReviewForm>,
) -> laravel::Result<Redirect> {
    // Verified purchase: a paid/completed order by this account (or its
    // email) containing the product.
    let orders = Order::query()
        .filter(Order::user_id.eq(Some(user.id)) | Order::customer_email.eq(user.email.clone()))
        .get()
        .await
        .unwrap_or_default();
    let order_ids: Vec<i64> = orders
        .iter()
        .filter(|order| order.payment_status == "paid" || order.status == "completed")
        .map(|order| order.id)
        .collect();
    let verified = !order_ids.is_empty()
        && OrderItem::query()
            .filter(OrderItem::order_id.is_in(order_ids) & OrderItem::product_id.eq(Some(product.id)))
            .exists()
            .await
            .unwrap_or(false);

    let _ = create!(ProductReview {
        product_id: product.id,
        user_id: Some(user.id),
        author_name: user.name.clone(),
        rating: input.rating,
        title: input
            .title
            .map(|title| title.trim().to_string())
            .filter(|title| !title.is_empty()),
        body: input.body.trim().to_string(),
        status: "pending".to_string(),
        is_verified_purchase: verified,
        helpful_count: 0_i64,
    })
    .await?;
    Ok(Redirect::back().with("status", "Thanks — your review is awaiting moderation."))
}

pub async fn review_helpful(
    auth: Auth<User>,
    mut review: ProductReview,
    request: Request,
) -> laravel::Result<Redirect> {
    if review.status != "approved" {
        laravel::abort!(404);
    }
    let user = auth.user().await.ok().flatten();
    let session = session_id(&request);
    let existing = ReviewHelpfulVote::query()
        .filter(
            ReviewHelpfulVote::product_review_id.eq(review.id)
                & (ReviewHelpfulVote::session_id.eq(session.clone())
                    | match &user {
                        Some(user) => ReviewHelpfulVote::user_id.eq(Some(user.id)),
                        None => ReviewHelpfulVote::user_id.eq(Some(-1)),
                    }),
        )
        .first()
        .await?;
    if existing.is_none() {
        let _ = create!(ReviewHelpfulVote {
            product_review_id: review.id,
            user_id: user.as_ref().map(|user| user.id),
            session_id: Some(session),
        })
        .await?;
        let helpful_count = review.helpful_count + 1;
        update!(review { helpful_count }).await?;
    }
    Ok(Redirect::back().with("status", "Thanks for your feedback."))
}

// ---- Address book ----

#[laravel::input]
#[validate(authenticated)]
pub struct AddressForm {
    #[validate(max_length(80))]
    pub label: Option<String>,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(40))]
    pub phone: Option<String>,
    #[validate(required, max_length(255))]
    pub line1: String,
    #[validate(max_length(255))]
    pub line2: Option<String>,
    #[validate(required, max_length(120))]
    pub city: String,
    #[validate(max_length(120))]
    pub state: Option<String>,
    #[validate(required, max_length(30))]
    pub postal_code: String,
    #[validate(max_length(80))]
    pub country: Option<String>,
    #[serde(default)]
    pub is_default_shipping: bool,
    #[serde(default)]
    pub is_default_billing: bool,
}

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

async fn clear_defaults(user_id: i64, shipping: bool, billing: bool, except_id: Option<i64>) {
    if !shipping && !billing {
        return;
    }
    let addresses = Address::query()
        .filter(Address::user_id.eq(user_id))
        .get()
        .await
        .unwrap_or_default();
    for mut address in addresses {
        if Some(address.id) == except_id {
            continue;
        }
        let clear_shipping = shipping && address.is_default_shipping;
        let clear_billing = billing && address.is_default_billing;
        if clear_shipping || clear_billing {
            let is_default_shipping = address.is_default_shipping && !shipping;
            let is_default_billing = address.is_default_billing && !billing;
            let _ = update!(address {
                is_default_shipping,
                is_default_billing
            })
            .await;
        }
    }
}

pub async fn addresses_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let addresses = Address::query()
        .filter(Address::user_id.eq(user.id))
        .order_by(Address::is_default_shipping.desc())
        .order_by(Address::id.asc())
        .get()
        .await
        .unwrap_or_default();
    Ok(inertia::render(
        "Account/Addresses",
        props! {
            "account.name" => user.name,
            "account.email" => user.email,
            "account.role" => user.role,
            addresses,
        },
    ))
}

pub async fn addresses_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<AddressForm>,
) -> laravel::Result<Redirect> {
    let first = Address::query()
        .filter(Address::user_id.eq(user.id))
        .count()
        .await
        .unwrap_or(0)
        == 0;
    let is_default_shipping = input.is_default_shipping || first;
    let is_default_billing = input.is_default_billing || first;
    clear_defaults(user.id, is_default_shipping, is_default_billing, None).await;
    let _ = create!(Address {
        user_id: user.id,
        label: clean(input.label),
        name: input.name.trim().to_string(),
        phone: clean(input.phone),
        line1: input.line1.trim().to_string(),
        line2: clean(input.line2),
        city: input.city.trim().to_string(),
        state: clean(input.state),
        postal_code: input.postal_code.trim().to_string(),
        country: clean(input.country).unwrap_or_else(|| "US".to_string()),
        is_default_shipping,
        is_default_billing,
    })
    .await?;
    Ok(Redirect::to("/account/addresses").with("status", "Address saved."))
}

pub async fn addresses_update(
    Authenticated(user): Authenticated<User>,
    mut address: Address,
    Valid(input): Valid<AddressForm>,
) -> laravel::Result<Redirect> {
    if address.user_id != user.id {
        laravel::abort!(404);
    }
    clear_defaults(
        user.id,
        input.is_default_shipping,
        input.is_default_billing,
        Some(address.id),
    )
    .await;
    let label = clean(input.label);
    let name = input.name.trim().to_string();
    let phone = clean(input.phone);
    let line1 = input.line1.trim().to_string();
    let line2 = clean(input.line2);
    let city = input.city.trim().to_string();
    let state = clean(input.state);
    let postal_code = input.postal_code.trim().to_string();
    let country = clean(input.country).unwrap_or_else(|| "US".to_string());
    let is_default_shipping = input.is_default_shipping;
    let is_default_billing = input.is_default_billing;
    update!(address {
        label,
        name,
        phone,
        line1,
        line2,
        city,
        state,
        postal_code,
        country,
        is_default_shipping,
        is_default_billing
    })
    .await?;
    Ok(Redirect::to("/account/addresses").with("status", "Address updated."))
}

pub async fn addresses_destroy(
    Authenticated(user): Authenticated<User>,
    address: Address,
) -> laravel::Result<Redirect> {
    if address.user_id != user.id {
        laravel::abort!(404);
    }
    address.delete().await?;
    Ok(Redirect::to("/account/addresses").with("status", "Address deleted."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DefaultAddressForm {
    #[validate(required, one_of(["shipping", "billing", "both"]))]
    pub kind: String,
}

pub async fn addresses_default(
    Authenticated(user): Authenticated<User>,
    mut address: Address,
    Valid(input): Valid<DefaultAddressForm>,
) -> laravel::Result<Redirect> {
    if address.user_id != user.id {
        laravel::abort!(404);
    }
    let shipping = matches!(input.kind.as_str(), "shipping" | "both");
    let billing = matches!(input.kind.as_str(), "billing" | "both");
    clear_defaults(user.id, shipping, billing, Some(address.id)).await;
    let is_default_shipping = address.is_default_shipping || shipping;
    let is_default_billing = address.is_default_billing || billing;
    update!(address {
        is_default_shipping,
        is_default_billing
    })
    .await?;
    Ok(Redirect::to("/account/addresses").with("status", "Default address updated."))
}

// ---- Privacy / GDPR ----

pub(crate) async fn privacy_props(user: &User) -> serde_json::Value {
    let deletion_request = AccountDeletionRequest::query()
        .filter(AccountDeletionRequest::user_id.eq(user.id) & AccountDeletionRequest::status.eq("pending".to_string()))
        .order_by(AccountDeletionRequest::id.desc())
        .first()
        .await
        .ok()
        .flatten();
    serde_json::json!({ "deletionRequest": deletion_request })
}

pub async fn privacy_export(Authenticated(user): Authenticated<User>) -> laravel::Result<laravel::http::Response> {
    let orders = Order::query()
        .filter(Order::user_id.eq(Some(user.id)) | Order::customer_email.eq(user.email.clone()))
        .order_by(Order::created_at.asc())
        .get()
        .await
        .unwrap_or_default();
    let order_ids: Vec<i64> = orders.iter().map(|order| order.id).collect();
    let items = if order_ids.is_empty() {
        Vec::new()
    } else {
        OrderItem::query()
            .filter(OrderItem::order_id.is_in(order_ids))
            .get()
            .await
            .unwrap_or_default()
    };
    let addresses = Address::query()
        .filter(Address::user_id.eq(user.id))
        .get()
        .await
        .unwrap_or_default();
    let reviews = ProductReview::query()
        .filter(ProductReview::user_id.eq(Some(user.id)))
        .get()
        .await
        .unwrap_or_default();
    let wishlist = WishlistItem::query()
        .filter(WishlistItem::user_id.eq(user.id))
        .get()
        .await
        .unwrap_or_default();

    let export = serde_json::json!({
        "exported_at": laravel::now().to_string(),
        "profile": {
            "id": user.id,
            "name": user.name,
            "email": user.email,
            "phone": user.phone,
            "role": user.role,
            "customer_group_id": user.customer_group_id,
            "email_verified_at": user.email_verified_at,
            "created_at": user.created_at,
        },
        "orders": orders,
        "order_items": items,
        "addresses": addresses,
        "reviews": reviews,
        "wishlist": wishlist,
    });
    Ok(laravel::http::Response::new(export.to_string())
        .with_header("Content-Type", "application/json")
        .with_header("Cache-Control", "private, no-store")
        .with_header("Content-Disposition", "attachment; filename=\"my-data.json\""))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeletionRequestForm {
    #[validate(max_length(2000))]
    pub reason: Option<String>,
}

pub async fn privacy_deletion_request(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<DeletionRequestForm>,
) -> laravel::Result<Redirect> {
    let pending = AccountDeletionRequest::query()
        .filter(AccountDeletionRequest::user_id.eq(user.id) & AccountDeletionRequest::status.eq("pending".to_string()))
        .exists()
        .await
        .unwrap_or(false);
    if pending {
        invalid!(reason => "A deletion request is already pending review.");
    }
    let _ = create!(AccountDeletionRequest {
        user_id: user.id,
        reason: clean(input.reason),
        status: "pending".to_string(),
        reviewed_by: None::<i64>,
        reviewed_at: None,
    })
    .await?;
    Ok(Redirect::to("/account/settings?tab=privacy")
        .with("status", "Deletion requested. We will review it and confirm by email."))
}

// ---- Cookie consent ----

pub fn consent_from_cookie(request: &Request) -> serde_json::Value {
    // Cookie value: "analytics,marketing" flags as 0/1, e.g. "1,0".
    match request.cookie("cookie_consent").as_deref() {
        Some(value) => {
            let mut parts = value.split(',');
            let analytics = parts.next() == Some("1");
            let marketing = parts.next() == Some("1");
            serde_json::json!({ "set": true, "analytics": analytics, "marketing": marketing })
        }
        None => serde_json::json!({ "set": false, "analytics": false, "marketing": false }),
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct ConsentForm {
    #[serde(default)]
    pub analytics: bool,
    #[serde(default)]
    pub marketing: bool,
    #[validate(max_length(500))]
    pub redirect_to: Option<String>,
}

pub async fn cookie_consent(auth: Auth<User>, input: ValidRequest<ConsentForm>) -> laravel::Result<Redirect> {
    let request = input.request();
    let user = auth.user().await.ok().flatten();
    let session = session_id(request);
    let _ = create!(CookieConsent {
        user_id: user.as_ref().map(|user| user.id),
        session_id: Some(session),
        analytics: input.analytics,
        marketing: input.marketing,
    })
    .await;
    let target = input
        .redirect_to
        .as_deref()
        .filter(|target| target.starts_with('/') && !target.starts_with("//"))
        .unwrap_or("/");
    let value = format!("{},{}", i64::from(input.analytics), i64::from(input.marketing));
    Ok(Redirect::to(target).with_cookie(
        Cookie::new("cookie_consent", value)
            .max_age(365_i64.days())
            .http_only(false),
    ))
}

pub fn account_json(user: &User) -> serde_json::Value {
    account_props(user)
}
