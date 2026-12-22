use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::admin::ensure_permission;
use crate::models::{
    AccountDeletionRequest, Address, CompareItem, CustomerGroup, DownloadEntitlement, GroupPrice, Order, Product,
    ProductReview, User, WishlistItem,
};
use crate::pricing;

#[laravel::input]
#[validate(authenticated)]
pub struct GroupPriceInput {
    pub product_id: i64,
    #[validate(one_of(["percent", "fixed"]))]
    pub kind: String,
    /// Percent off as a whole percent (10 = 10% off), stored as basis points.
    #[serde(default)]
    pub percent_off: i64,
    #[serde(default)]
    pub price_cents: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreGroup {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(80), unique(CustomerGroup::code))]
    pub code: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default)]
    pub position: i64,
    #[serde(default)]
    pub prices: Vec<GroupPriceInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateGroup {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(80), unique(CustomerGroup::code, ignore = route("customer_group")))]
    pub code: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default)]
    pub position: i64,
    #[serde(default)]
    pub prices: Vec<GroupPriceInput>,
}

async fn sync_prices(group_id: i64, prices: &[GroupPriceInput]) -> laravel::Result<()> {
    let existing = GroupPrice::query()
        .filter(GroupPrice::customer_group_id.eq(group_id))
        .get()
        .await
        .unwrap_or_default();
    let mut seen: Vec<i64> = Vec::new();
    for input in prices {
        if input.product_id <= 0 || seen.contains(&input.product_id) {
            continue;
        }
        if Product::find(input.product_id).await?.is_none() {
            continue;
        }
        seen.push(input.product_id);
        let percent_basis_points = (input.kind == "percent").then_some(input.percent_off.clamp(0, 100) * 100);
        let price_cents = (input.kind == "fixed").then_some(input.price_cents.max(0));
        if let Some(mut rule) = existing
            .iter()
            .find(|rule| rule.product_id == input.product_id)
            .cloned()
        {
            let kind = input.kind.clone();
            update!(rule {
                kind,
                percent_basis_points,
                price_cents
            })
            .await?;
        } else {
            let _ = create!(GroupPrice {
                customer_group_id: group_id,
                product_id: input.product_id,
                kind: input.kind.clone(),
                percent_basis_points,
                price_cents,
            })
            .await?;
        }
    }
    for rule in existing {
        if !seen.contains(&rule.product_id) {
            rule.delete().await?;
        }
    }
    Ok(())
}

async fn clear_other_defaults(except_id: Option<i64>) {
    let groups = CustomerGroup::query()
        .filter(CustomerGroup::is_default.eq(true))
        .get()
        .await
        .unwrap_or_default();
    for mut group in groups {
        if Some(group.id) != except_id {
            let _ = update!(group { is_default: false }).await;
        }
    }
}

async fn group_payload(group: &CustomerGroup) -> serde_json::Value {
    let members = User::query()
        .filter(User::customer_group_id.eq(Some(group.id)))
        .count()
        .await
        .unwrap_or(0);
    let prices = GroupPrice::query()
        .filter(GroupPrice::customer_group_id.eq(group.id))
        .get()
        .await
        .unwrap_or_default();
    serde_json::json!({
        "id": group.id,
        "name": group.name,
        "code": group.code,
        "description": group.description,
        "is_default": group.is_default,
        "position": group.position,
        "members_count": members,
        "prices_count": prices.len(),
        "created_at": group.created_at,
    })
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "customers.manage").await?;
    pricing::default_group().await;
    let groups = CustomerGroup::query()
        .order_by(CustomerGroup::position.asc())
        .order_by(CustomerGroup::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut payload = Vec::new();
    for group in &groups {
        payload.push(group_payload(group).await);
    }
    Ok(inertia::render(
        "Admin/CustomerGroups/Index",
        props! { groups => payload },
    ))
}

async fn product_options() -> Vec<serde_json::Value> {
    Product::query()
        .order_by(Product::name.asc())
        .limit(500)
        .get()
        .await
        .unwrap_or_default()
        .iter()
        .map(|product| {
            serde_json::json!({
                "id": product.id,
                "name": product.name,
                "slug": product.slug,
                "price_cents": product.price_cents,
            })
        })
        .collect()
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "customers.manage").await?;
    Ok(inertia::render(
        "Admin/CustomerGroups/Create",
        props! { products => product_options().await },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreGroup>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "customers.manage").await?;
    if input.is_default {
        clear_other_defaults(None).await;
    }
    let group = create!(CustomerGroup {
        name: input.name.trim().to_string(),
        code: input.code,
        description: input.description,
        is_default: input.is_default,
        position: input.position,
    })
    .await?;
    sync_prices(group.id, &input.prices).await?;
    Ok(Redirect::to("/admin/customer-groups").with("status", "Customer group created."))
}

pub async fn edit(Authenticated(user): Authenticated<User>, group: CustomerGroup) -> laravel::Result<Page> {
    ensure_permission(&user, "customers.manage").await?;
    let prices = GroupPrice::query()
        .filter(GroupPrice::customer_group_id.eq(group.id))
        .get()
        .await
        .unwrap_or_default();
    let price_payload: Vec<serde_json::Value> = prices
        .iter()
        .map(|rule| {
            serde_json::json!({
                "product_id": rule.product_id,
                "kind": rule.kind,
                "percent_off": rule.percent_basis_points.unwrap_or(0) / 100,
                "price_cents": rule.price_cents.unwrap_or(0),
            })
        })
        .collect();
    Ok(inertia::render(
        "Admin/CustomerGroups/Edit",
        props! {
            group,
            prices => price_payload,
            products => product_options().await,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut group: CustomerGroup,
    Valid(input): Valid<UpdateGroup>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "customers.manage").await?;
    if input.is_default {
        clear_other_defaults(Some(group.id)).await;
    }
    let id = group.id;
    let name = input.name.trim().to_string();
    let code = input.code;
    let description = input.description;
    let is_default = input.is_default;
    let position = input.position;
    update!(group {
        name,
        code,
        description,
        is_default,
        position
    })
    .await?;
    sync_prices(id, &input.prices).await?;
    Ok(Redirect::to(format!("/admin/customer-groups/{id}/edit")).with("status", "Customer group updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, group: CustomerGroup) -> laravel::Result<Redirect> {
    ensure_permission(&user, "customers.manage").await?;
    if group.is_default {
        return Ok(Redirect::to("/admin/customer-groups").with(
            "status",
            "The default group cannot be deleted. Make another group default first.",
        ));
    }
    // Members fall back to the default group.
    let members = User::query()
        .filter(User::customer_group_id.eq(Some(group.id)))
        .get()
        .await
        .unwrap_or_default();
    for mut member in members {
        let _ = update!(member {
            customer_group_id: None::<i64>
        })
        .await;
    }
    group.delete().await?;
    Ok(Redirect::to("/admin/customer-groups").with("status", "Customer group deleted."))
}

// ---- Review moderation ----

#[laravel::query]
pub struct ReviewFilters {
    #[validate(one_of(["pending", "approved", "rejected"]))]
    pub status: Option<String>,
}

pub async fn reviews_index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ReviewFilters>,
) -> laravel::Result<Page> {
    ensure_permission(&user, "customers.manage").await?;
    let status = filters.status.clone().unwrap_or_else(|| "pending".to_string());
    let reviews = ProductReview::query()
        .filter(ProductReview::status.eq(status.clone()))
        .order_by(ProductReview::created_at.desc())
        .order_by(ProductReview::id.desc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    let mut payload = Vec::new();
    for review in &reviews {
        let product = Product::find(review.product_id).await.ok().flatten();
        payload.push(serde_json::json!({
            "id": review.id,
            "product_id": review.product_id,
            "product_name": product.as_ref().map(|p| p.name.clone()),
            "product_slug": product.as_ref().map(|p| p.slug.clone()),
            "author_name": review.author_name,
            "rating": review.rating,
            "title": review.title,
            "body": review.body,
            "status": review.status,
            "is_verified_purchase": review.is_verified_purchase,
            "helpful_count": review.helpful_count,
            "created_at": review.created_at,
        }));
    }
    Ok(inertia::render(
        "Admin/Reviews/Index",
        props! {
            reviews => payload,
            filters => serde_json::json!({ "status": status }),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReviewModeration {
    #[validate(required, one_of(["approved", "rejected", "pending"]))]
    pub status: String,
}

pub async fn reviews_update(
    Authenticated(user): Authenticated<User>,
    mut review: ProductReview,
    Valid(input): Valid<ReviewModeration>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "customers.manage").await?;
    let status = input.status;
    update!(review { status }).await?;
    Ok(Redirect::back().with("status", "Review updated."))
}

pub async fn reviews_destroy(
    Authenticated(user): Authenticated<User>,
    review: ProductReview,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "customers.manage").await?;
    review.delete().await?;
    Ok(Redirect::back().with("status", "Review deleted."))
}

// ---- Account deletion requests ----

pub async fn deletions_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "customers.manage").await?;
    let requests = AccountDeletionRequest::query()
        .order_by(AccountDeletionRequest::created_at.desc())
        .order_by(AccountDeletionRequest::id.desc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    let mut payload = Vec::new();
    for request in &requests {
        let customer = User::find(request.user_id).await.ok().flatten();
        payload.push(serde_json::json!({
            "id": request.id,
            "user_id": request.user_id,
            "customer_name": customer.as_ref().map(|c| c.name.clone()),
            "customer_email": customer.as_ref().map(|c| c.email.clone()),
            "reason": request.reason,
            "status": request.status,
            "created_at": request.created_at,
            "reviewed_at": request.reviewed_at,
        }));
    }
    Ok(inertia::render(
        "Admin/DeletionRequests/Index",
        props! { requests => payload },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeletionReview {
    #[validate(required, one_of(["approved", "rejected"]))]
    pub status: String,
}

pub async fn deletions_update(
    Authenticated(admin): Authenticated<User>,
    mut request: AccountDeletionRequest,
    Valid(input): Valid<DeletionReview>,
) -> laravel::Result<Redirect> {
    ensure_permission(&admin, "customers.manage").await?;
    if request.status != "pending" {
        invalid!(status => "This request has already been reviewed.");
    }
    if input.status == "approved" {
        if request.user_id == admin.id {
            invalid!(status => "You cannot approve your own deletion request.");
        }
        anonymize_customer(request.user_id).await?;
    }
    let status = input.status;
    let reviewed_by = Some(admin.id);
    let reviewed_at = Some(laravel::now().timestamp());
    update!(request {
        status,
        reviewed_by,
        reviewed_at
    })
    .await?;
    Ok(Redirect::back().with("status", "Deletion request reviewed."))
}

/// Erase personal data while keeping order totals for accounting:
/// profile and order contact fields are anonymized, addresses and
/// wishlist/compare rows are deleted, reviews keep their text under an
/// anonymous author.
async fn anonymize_customer(user_id: i64) -> laravel::Result<()> {
    let Some(mut user) = User::find(user_id).await? else {
        return Ok(());
    };
    let anonymous_email = format!("deleted-{user_id}@example.invalid");
    let old_email = user.email.clone();

    let orders = Order::query()
        .filter(Order::user_id.eq(Some(user_id)) | Order::customer_email.eq(old_email.clone()))
        .get()
        .await
        .unwrap_or_default();
    for mut order in orders {
        let customer_name = "Deleted customer".to_string();
        let customer_email = anonymous_email.clone();
        update!(order {
            customer_name,
            customer_email,
            shipping_address: None::<String>,
            notes: None::<String>
        })
        .await?;
    }

    let entitlements = DownloadEntitlement::query()
        .filter(DownloadEntitlement::user_id.eq(Some(user_id)) | DownloadEntitlement::customer_email.eq(old_email))
        .get()
        .await
        .unwrap_or_default();
    for mut entitlement in entitlements {
        let customer_email = anonymous_email.clone();
        update!(entitlement {
            customer_email,
            user_id: None::<i64>
        })
        .await?;
    }

    Address::query().filter(Address::user_id.eq(user_id)).delete().await?;
    WishlistItem::query()
        .filter(WishlistItem::user_id.eq(user_id))
        .delete()
        .await?;
    CompareItem::query()
        .filter(CompareItem::user_id.eq(Some(user_id)))
        .delete()
        .await?;

    let reviews = ProductReview::query()
        .filter(ProductReview::user_id.eq(Some(user_id)))
        .get()
        .await
        .unwrap_or_default();
    for mut review in reviews {
        let author_name = "Anonymous".to_string();
        update!(review {
            author_name,
            user_id: None::<i64>
        })
        .await?;
    }

    let name = "Deleted customer".to_string();
    let email = anonymous_email;
    let anonymized_at = Some(laravel::now().timestamp());
    update!(user {
        name,
        email,
        phone: None::<String>,
        password: None::<laravel::hash::PasswordHash>,
        provider: None,
        provider_id: None::<String>,
        two_factor: None::<String>,
        anonymized_at
    })
    .await?;
    Ok(())
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkReviews {
    #[validate(required, one_of(["approve", "reject", "delete"]))]
    pub action: String,
    #[validate(bail, required, max_items(100))]
    pub ids: Vec<i64>,
}

/// Mass moderation from the reviews datagrid (Phase 6d).
pub async fn reviews_bulk(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<BulkReviews>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "customers.manage").await?;
    let matched = ProductReview::query().filter(ProductReview::id.is_in(input.ids.clone()));
    match input.action.as_str() {
        "approve" => {
            matched.update().status("approved".to_string()).await?;
        }
        "reject" => {
            matched.update().status("rejected".to_string()).await?;
        }
        "delete" => {
            matched.delete().await?;
        }
        _ => {}
    }
    Ok(Redirect::back().with("status", "Reviews updated."))
}
