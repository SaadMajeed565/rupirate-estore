//! Admin for Phase 6c marketplace: seller approval/suspension,
//! product approvals, commission rates (global/category/per-seller),
//! payout processing. Gated by `extensions.manage`.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::admin::ensure_permission;
use crate::marketplace;
use crate::models::{
    Category, CategoryCommission, CommissionTransaction, Product, Seller, SellerPayout, StoreSetting, User,
};

async fn guard(user: &User) -> laravel::Result<()> {
    ensure_permission(user, "extensions.manage").await
}

fn flash(request: &Request, message: &str) {
    if let Ok(session) = request.session() {
        session.flash("status", message.to_string());
    }
}

/// The old one-page marketplace URL lands on Sellers, after the
/// same permission check the page itself made.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    guard(&user).await?;
    Ok(Redirect::to("/admin/marketplace/sellers"))
}

pub async fn sellers(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    section_page(user, "sellers").await
}

pub async fn approvals(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    section_page(user, "approvals").await
}

pub async fn payouts(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    section_page(user, "payouts").await
}

pub async fn settings(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    section_page(user, "settings").await
}

/// One handler behind the four marketplace sub-pages; same guard
/// and queries, only the rendered section differs.
async fn section_page(user: User, section: &str) -> laravel::Result<Page> {
    guard(&user).await?;
    let settings = marketplace::settings().await;
    let sellers = Seller::query()
        .order_by(Seller::id.desc())
        .limit(200)
        .get()
        .await
        .unwrap_or_default();
    let mut seller_rows = Vec::new();
    for seller in &sellers {
        let owner = User::find(seller.user_id).await.ok().flatten();
        let product_count = Product::query()
            .filter(Product::seller_id.eq(Some(seller.id)))
            .get()
            .await
            .unwrap_or_default()
            .len();
        let rating = marketplace::seller_rating(seller.id).await;
        seller_rows.push(serde_json::json!({
            "id": seller.id,
            "store_name": seller.store_name,
            "slug": seller.slug,
            "description": seller.description,
            "email": seller.email,
            "owner_email": owner.map(|row| row.email),
            "status": seller.status,
            "commission_basis_points": seller.commission_basis_points,
            "balance_cents": seller.balance_cents,
            "available_cents": marketplace::available_balance(seller).await,
            "lifetime_earned_cents": seller.lifetime_earned_cents,
            "lifetime_paid_cents": seller.lifetime_paid_cents,
            "product_count": product_count,
            "rating_average": (rating.0 * 10.0).round() / 10.0,
            "rating_count": rating.1,
            "created_at": seller.created_at,
        }));
    }
    let pending_products = Product::query()
        .filter(Product::approval_status.eq("pending".to_string()))
        .order_by(Product::id.desc())
        .limit(200)
        .get()
        .await
        .unwrap_or_default();
    let mut product_rows = Vec::new();
    for product in &pending_products {
        let seller_name = match product.seller_id {
            Some(seller_id) => Seller::find(seller_id).await.ok().flatten().map(|row| row.store_name),
            None => None,
        };
        product_rows.push(serde_json::json!({
            "id": product.id,
            "name": product.name,
            "slug": product.slug,
            "price_cents": product.price_cents,
            "stock": product.stock,
            "seller_id": product.seller_id,
            "seller_name": seller_name,
            "approval_status": product.approval_status,
            "is_active": product.is_active,
        }));
    }
    let categories = Category::query()
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let category_rates = CategoryCommission::query().get().await.unwrap_or_default();
    let payouts = SellerPayout::query()
        .order_by(SellerPayout::id.desc())
        .limit(200)
        .get()
        .await
        .unwrap_or_default();
    let mut payout_rows = Vec::new();
    for payout in &payouts {
        let seller_name = Seller::find(payout.seller_id)
            .await
            .ok()
            .flatten()
            .map(|row| row.store_name);
        payout_rows.push(serde_json::json!({
            "id": payout.id,
            "number": payout.number,
            "seller_id": payout.seller_id,
            "seller_name": seller_name,
            "amount_cents": payout.amount_cents,
            "currency": payout.currency,
            "status": payout.status,
            "method": payout.method,
            "reference": payout.reference,
            "created_at": payout.created_at,
            "paid_at": payout.paid_at,
        }));
    }
    let ledger = CommissionTransaction::query()
        .order_by(CommissionTransaction::id.desc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    Ok(inertia::render(
        "Admin/Extensions/Marketplace",
        props! {
            section => section,
            settings => serde_json::json!({
                "enabled": settings.enabled,
                "commission_basis_points": settings.commission_basis_points,
                "product_approval_required": settings.product_approval_required,
                "min_payout_cents": settings.min_payout_cents,
            }),
            sellers => seller_rows,
            pendingProducts => product_rows,
            categories => categories.iter().map(|category| serde_json::json!({
                "id": category.id,
                "name": category.name,
                "commission_basis_points": category_rates.iter()
                    .find(|row| row.category_id == category.id)
                    .map(|row| row.commission_basis_points),
            })).collect::<Vec<_>>(),
            payouts => payout_rows,
            ledger => ledger.iter().map(|row| serde_json::json!({
                "id": row.id,
                "seller_id": row.seller_id,
                "kind": row.kind,
                "order_id": row.order_id,
                "gross_cents": row.gross_cents,
                "commission_cents": row.commission_cents,
                "amount_cents": row.amount_cents,
                "balance_after": row.balance_after,
                "note": row.note,
                "created_at": row.created_at,
            })).collect::<Vec<_>>(),
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct MarketplaceSettingsForm {
    #[serde(default)]
    pub enabled: bool,
    pub commission_basis_points: i64,
    #[serde(default)]
    pub product_approval_required: bool,
    pub min_payout_cents: i64,
}

pub async fn settings_update(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<MarketplaceSettingsForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let request = input.request();
    StoreSetting::set("marketplace_enabled", if input.enabled { "1" } else { "0" }).await?;
    StoreSetting::set(
        "marketplace_commission_basis_points",
        &input.commission_basis_points.clamp(0, 10_000).to_string(),
    )
    .await?;
    StoreSetting::set(
        "marketplace_product_approval_required",
        if input.product_approval_required { "1" } else { "0" },
    )
    .await?;
    StoreSetting::set(
        "marketplace_min_payout_cents",
        &input.min_payout_cents.max(0).to_string(),
    )
    .await?;
    flash(request, "Marketplace settings saved.");
    Ok(Redirect::to("/admin/marketplace/settings"))
}

#[laravel::input]
#[validate(anyone)]
pub struct SellerActionForm {
    pub action: String,
    #[serde(default)]
    pub commission_basis_points: Option<i64>,
    #[serde(default)]
    pub clear_commission: bool,
}

pub async fn sellers_update(
    Authenticated(user): Authenticated<User>,
    seller: Seller,
    input: ValidRequest<SellerActionForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let request = input.request();
    let mut seller = seller;
    let message = match input.action.as_str() {
        "approve" => {
            update!(seller {
                status: "approved".to_string(),
                approved_at: Some(laravel::now().timestamp()),
            })
            .await?;
            marketplace::notify_seller(
                &seller,
                "seller_approved",
                "Your seller account is approved",
                "You can now add products and start selling.",
                None,
            )
            .await;
            "Seller approved."
        }
        "suspend" => {
            update!(seller {
                status: "suspended".to_string()
            })
            .await?;
            marketplace::notify_seller(
                &seller,
                "seller_suspended",
                "Your seller account was suspended",
                "Your products are hidden from the storefront until the store team re-approves your account.",
                None,
            )
            .await;
            "Seller suspended; their products stop selling."
        }
        "reject" => {
            update!(seller {
                status: "rejected".to_string()
            })
            .await?;
            marketplace::notify_seller(
                &seller,
                "seller_rejected",
                "Your seller application was not approved",
                "You can update your application and resubmit.",
                None,
            )
            .await;
            "Seller rejected."
        }
        "commission" => {
            let rate = if input.clear_commission {
                None
            } else {
                input.commission_basis_points.map(|value| value.clamp(0, 10_000))
            };
            update!(seller {
                commission_basis_points: rate
            })
            .await?;
            "Seller commission updated."
        }
        _ => "Unknown action.",
    };
    flash(request, message);
    Ok(Redirect::to("/admin/marketplace/sellers"))
}

#[laravel::input]
#[validate(anyone)]
pub struct ProductApprovalForm {
    pub action: String,
}

pub async fn products_update(
    Authenticated(user): Authenticated<User>,
    product: Product,
    input: ValidRequest<ProductApprovalForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let request = input.request();
    let mut product = product;
    let message = match input.action.as_str() {
        "approve" => {
            update!(product {
                approval_status: "approved".to_string()
            })
            .await?;
            if let Some(seller_id) = product.seller_id
                && let Ok(Some(seller)) = Seller::find(seller_id).await
            {
                marketplace::notify_seller(
                    &seller,
                    "product_approved",
                    &format!("Product approved: {}", product.name),
                    "Your product is now live on the storefront.",
                    None,
                )
                .await;
            }
            "Product approved."
        }
        "reject" => {
            update!(product {
                approval_status: "rejected".to_string()
            })
            .await?;
            if let Some(seller_id) = product.seller_id
                && let Ok(Some(seller)) = Seller::find(seller_id).await
            {
                marketplace::notify_seller(
                    &seller,
                    "product_rejected",
                    &format!("Product not approved: {}", product.name),
                    "Edit the product and resubmit it for approval.",
                    None,
                )
                .await;
            }
            "Product rejected."
        }
        _ => "Unknown action.",
    };
    flash(request, message);
    Ok(Redirect::to("/admin/marketplace/approvals"))
}

#[laravel::input]
#[validate(anyone)]
pub struct CategoryCommissionForm {
    pub category_id: i64,
    #[serde(default)]
    pub commission_basis_points: Option<i64>,
    #[serde(default)]
    pub clear: bool,
}

pub async fn category_commissions_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<CategoryCommissionForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let request = input.request();
    if Category::find(input.category_id).await?.is_none() {
        flash(request, "Choose an existing category.");
        return Ok(Redirect::to("/admin/marketplace/settings"));
    }
    let existing = CategoryCommission::query()
        .filter(CategoryCommission::category_id.eq(input.category_id))
        .first()
        .await?;
    if input.clear || input.commission_basis_points.is_none() {
        if let Some(row) = existing {
            CategoryCommission::query()
                .filter(CategoryCommission::id.eq(row.id))
                .delete()
                .await?;
        }
        flash(request, "Category commission cleared; the global rate applies.");
        return Ok(Redirect::to("/admin/marketplace/settings"));
    }
    let rate = input.commission_basis_points.unwrap_or(0).clamp(0, 10_000);
    match existing {
        Some(mut row) => {
            update!(row {
                commission_basis_points: rate
            })
            .await?;
        }
        None => {
            let _ = create!(CategoryCommission {
                category_id: input.category_id,
                commission_basis_points: rate,
            })
            .await?;
        }
    }
    flash(request, "Category commission saved.");
    Ok(Redirect::to("/admin/marketplace/settings"))
}

#[laravel::input]
#[validate(anyone)]
pub struct PayoutActionForm {
    pub action: String,
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default)]
    pub method: Option<String>,
}

pub async fn payouts_update(
    Authenticated(user): Authenticated<User>,
    payout: SellerPayout,
    input: ValidRequest<PayoutActionForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let request = input.request();
    let reference = input
        .reference
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let message = match input.action.as_str() {
        "approve" if payout.status == "requested" => {
            let mut payout = payout;
            update!(payout {
                status: "approved".to_string(),
                processed_by: Some(user.id),
                approved_at: Some(laravel::now().timestamp()),
            })
            .await?;
            "Payout approved."
        }
        "reject" if matches!(payout.status.as_str(), "requested" | "approved") => {
            let mut payout = payout;
            update!(payout {
                status: "rejected".to_string(),
                processed_by: Some(user.id),
            })
            .await?;
            if let Ok(Some(seller)) = Seller::find(payout.seller_id).await {
                marketplace::notify_seller(
                    &seller,
                    "payout_rejected",
                    &format!("Payout {} was not approved", payout.number),
                    "The held amount is available in your balance again.",
                    None,
                )
                .await;
            }
            "Payout rejected; the hold was released."
        }
        "pay" => match marketplace::pay_payout(&payout, user.id, reference).await {
            Ok(_) => "Payout recorded as paid.",
            Err(error) => {
                flash(request, &error);
                return Ok(Redirect::to("/admin/marketplace/payouts"));
            }
        },
        _ => "That action is not available for this payout.",
    };
    flash(request, message);
    Ok(Redirect::to("/admin/marketplace/payouts"))
}
