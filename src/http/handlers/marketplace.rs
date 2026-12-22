//! Phase 6c: seller storefront page, seller application, and the
//! seller dashboard (own products, split orders, earnings, payouts).
//! Every seller query is scoped by seller_id; other sellers' products
//! and orders are 404, never listed.

use laravel::auth::{Auth, Authenticated};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::marketplace;
use crate::models::{
    Category, CommissionTransaction, Order, OrderItem, Product, Seller, SellerNotification, SellerPayout, Shipment,
    ShipmentItem, User,
};
use crate::pricing;
use crate::store_context;

fn flash(request: &Request, message: &str) {
    if let Ok(session) = request.session() {
        session.flash("status", message.to_string());
    }
}

fn clean(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

// ------------------------------------------------------- public seller page

pub async fn seller_show(auth: Auth<User>, slug: Params<String>, request: Request) -> laravel::Result<Page> {
    let user = auth.user().await.ok().flatten();
    let Some(seller) = marketplace::seller_by_slug(&slug).await.filter(|row| row.is_approved()) else {
        laravel::abort!(404);
    };
    let context = store_context::resolve(&request).await;
    let products = Product::query()
        .filter(
            Product::seller_id.eq(Some(seller.id))
                & Product::is_active.eq(true)
                & Product::approval_status.eq("approved".to_string()),
        )
        .with(Product::category)
        .order_by(Product::created_at.desc())
        .get()
        .await
        .unwrap_or_default();
    let products = marketplace::filter_sellable(products).await;
    let mut products = store_context::translate_products(
        &context.locale_code,
        store_context::channel_visible_products(context.channel.as_ref(), products).await,
    )
    .await;
    pricing::Pricing::for_user(user.as_ref())
        .await
        .apply_to_products(&mut products);
    let ratings = crate::http::handlers::products::rating_props(&products).await;
    let rating = marketplace::seller_rating(seller.id).await;
    Ok(inertia::render(
        "Sellers/Show",
        props! {
            seller => marketplace::seller_json(&seller, rating),
            products,
            ratings,
        },
    ))
}

// ------------------------------------------------------------ application

pub async fn apply_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let settings = marketplace::settings().await;
    let seller = marketplace::seller_for_user(user.id).await;
    Ok(inertia::render(
        "Seller/Apply",
        props! {
            enabled => settings.enabled,
            commissionBasisPoints => settings.commission_basis_points,
            seller => seller.as_ref().map(|row| serde_json::json!({
                "id": row.id,
                "store_name": row.store_name,
                "slug": row.slug,
                "description": row.description,
                "email": row.email,
                "phone": row.phone,
                "status": row.status,
            })),
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct SellerApplication {
    pub store_name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub payout_email: Option<String>,
}

pub async fn apply_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<SellerApplication>,
) -> laravel::Result<Redirect> {
    let request = input.request();
    let settings = marketplace::settings().await;
    if !settings.enabled {
        flash(request, "Seller applications are currently closed.");
        return Ok(Redirect::to("/seller/apply"));
    }
    if input.store_name.trim().is_empty() {
        flash(request, "Give your store a name.");
        return Ok(Redirect::to("/seller/apply"));
    }
    if let Some(existing) = marketplace::seller_for_user(user.id).await {
        if existing.status == "rejected" {
            // Re-applying after rejection returns to the pending queue.
            let mut existing = existing;
            let slug = marketplace::unique_seller_slug(input.store_name.trim(), Some(existing.id)).await;
            update!(existing {
                store_name: input.store_name.trim().to_string(),
                slug,
                description: clean(&input.description),
                email: clean(&input.email).or_else(|| Some(user.email.clone())),
                phone: clean(&input.phone),
                payout_email: clean(&input.payout_email),
                status: "pending".to_string(),
            })
            .await?;
            flash(request, "Application resubmitted. We will review it shortly.");
        } else if existing.is_approved() {
            return Ok(Redirect::to("/seller"));
        } else {
            flash(request, "Your application is already with us.");
        }
        return Ok(Redirect::to("/seller/apply"));
    }
    let slug = marketplace::unique_seller_slug(input.store_name.trim(), None).await;
    let seller = create!(Seller {
        user_id: user.id,
        store_name: input.store_name.trim().to_string(),
        slug,
        description: clean(&input.description),
        email: clean(&input.email).or_else(|| Some(user.email.clone())),
        phone: clean(&input.phone),
        payout_email: clean(&input.payout_email),
        status: "pending".to_string(),
    })
    .await?;
    crate::operations::notify_admins(
        "seller_applied",
        &format!("New seller application: {}", seller.store_name),
        &format!("{} applied to sell. Review it in Marketplace admin.", user.email),
        Some("/admin/extensions/marketplace"),
        Some(&format!("seller_applied:{}", seller.id)),
        Some("extensions.manage"),
    )
    .await;
    flash(request, "Application received. We will review it shortly.");
    Ok(Redirect::to("/seller/apply"))
}

// -------------------------------------------------------------- dashboard

async fn require_seller(user: &User) -> laravel::Result<Seller> {
    match marketplace::approved_seller_for_user(user).await {
        Some(seller) => Ok(seller),
        None => laravel::abort!(403),
    }
}

async fn seller_order_rows(seller: &Seller) -> Vec<serde_json::Value> {
    let items = OrderItem::query()
        .filter(OrderItem::seller_id.eq(Some(seller.id)))
        .order_by(OrderItem::id.desc())
        .limit(500)
        .get()
        .await
        .unwrap_or_default();
    let mut order_ids: Vec<i64> = Vec::new();
    for item in &items {
        if !order_ids.contains(&item.order_id) {
            order_ids.push(item.order_id);
        }
    }
    let mut rows = Vec::new();
    for order_id in order_ids.into_iter().take(100) {
        let Some(order) = Order::find(order_id).await.ok().flatten() else {
            continue;
        };
        let own: Vec<&OrderItem> = items.iter().filter(|item| item.order_id == order_id).collect();
        let gross: i64 = own.iter().map(|item| item.line_total_cents).sum();
        let earning: i64 = own.iter().map(|item| item.seller_earning_cents).sum();
        let commission: i64 = own.iter().map(|item| item.commission_cents).sum();
        let shipments = Shipment::query()
            .filter(Shipment::order_id.eq(order_id) & Shipment::seller_id.eq(Some(seller.id)))
            .order_by(Shipment::id.desc())
            .get()
            .await
            .unwrap_or_default();
        // Seller fulfillment status from own shipments only.
        let ordered_qty: i64 = own.iter().map(|item| item.quantity).sum();
        let mut shipped_qty = 0_i64;
        let mut delivered_qty = 0_i64;
        for shipment in &shipments {
            if matches!(shipment.status.as_str(), "cancelled" | "pending") {
                continue;
            }
            for row in ShipmentItem::query()
                .filter(ShipmentItem::shipment_id.eq(shipment.id))
                .get()
                .await
                .unwrap_or_default()
            {
                shipped_qty += row.quantity;
                if shipment.status == "delivered" {
                    delivered_qty += row.quantity;
                }
            }
        }
        let fulfillment = if order.status == "cancelled" {
            "cancelled"
        } else if delivered_qty >= ordered_qty && ordered_qty > 0 {
            "delivered"
        } else if shipped_qty >= ordered_qty && ordered_qty > 0 {
            "shipped"
        } else if shipped_qty > 0 {
            "partially_shipped"
        } else {
            "pending"
        };
        rows.push(serde_json::json!({
            "id": order.id,
            "number": order.number,
            "customer_name": order.customer_name,
            "status": order.status,
            "payment_status": order.payment_status,
            "fulfillment_status": fulfillment,
            "currency": order.currency,
            "gross_cents": gross,
            "commission_cents": commission,
            "earning_cents": earning,
            "created_at": order.created_at,
            "items": own.iter().map(|item| serde_json::json!({
                "id": item.id,
                "product_name": item.product_name,
                "variant_name": item.variant_name,
                "sku": item.sku,
                "quantity": item.quantity,
                "unit_price_cents": item.unit_price_cents,
                "line_total_cents": item.line_total_cents,
                "commission_cents": item.commission_cents,
                "earning_cents": item.seller_earning_cents,
            })).collect::<Vec<_>>(),
            "shipments": shipments.iter().map(|shipment| serde_json::json!({
                "id": shipment.id,
                "number": shipment.number,
                "status": shipment.status,
                "carrier": shipment.carrier,
                "tracking_number": shipment.tracking_number,
                "shipped_at": shipment.shipped_at,
            })).collect::<Vec<_>>(),
        }));
    }
    rows
}

pub async fn dashboard(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    dashboard_section(user, "overview").await
}

pub async fn orders(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    dashboard_section(user, "orders").await
}

pub async fn products(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    dashboard_section(user, "products").await
}

pub async fn earnings(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    dashboard_section(user, "earnings").await
}

pub async fn profile(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    dashboard_section(user, "profile").await
}

/// One handler behind the five seller sub-pages: the same seller
/// isolation queries run for every section, only the rendered
/// section differs.
async fn dashboard_section(user: User, section: &str) -> laravel::Result<Page> {
    let Some(seller) = marketplace::seller_for_user(user.id).await else {
        return Ok(inertia::render(
            "Seller/Apply",
            props! {
                enabled => marketplace::settings().await.enabled,
                commissionBasisPoints => marketplace::settings().await.commission_basis_points,
                seller => serde_json::Value::Null,
            },
        ));
    };
    if !seller.is_approved() {
        return Ok(inertia::render(
            "Seller/Apply",
            props! {
                enabled => marketplace::settings().await.enabled,
                commissionBasisPoints => marketplace::settings().await.commission_basis_points,
                seller => serde_json::json!({
                    "id": seller.id,
                    "store_name": seller.store_name,
                    "slug": seller.slug,
                    "description": seller.description,
                    "email": seller.email,
                    "phone": seller.phone,
                    "status": seller.status,
                }),
            },
        ));
    }
    let settings = marketplace::settings().await;
    let products = Product::query()
        .filter(Product::seller_id.eq(Some(seller.id)))
        .order_by(Product::created_at.desc())
        .limit(200)
        .get()
        .await
        .unwrap_or_default();
    let categories = Category::query()
        .filter(Category::is_active.eq(true))
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let ledger = CommissionTransaction::query()
        .filter(CommissionTransaction::seller_id.eq(seller.id))
        .order_by(CommissionTransaction::id.desc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    let payouts = SellerPayout::query()
        .filter(SellerPayout::seller_id.eq(seller.id))
        .order_by(SellerPayout::id.desc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    let notifications = SellerNotification::query()
        .filter(SellerNotification::seller_id.eq(seller.id))
        .order_by(SellerNotification::id.desc())
        .limit(50)
        .get()
        .await
        .unwrap_or_default();
    let rating = marketplace::seller_rating(seller.id).await;
    let orders = seller_order_rows(&seller).await;
    Ok(inertia::render(
        "Seller/Dashboard",
        props! {
            section => section,
            seller => serde_json::json!({
                "id": seller.id,
                "store_name": seller.store_name,
                "slug": seller.slug,
                "description": seller.description,
                "email": seller.email,
                "phone": seller.phone,
                "logo_url": seller.logo_url,
                "payout_email": seller.payout_email,
                "status": seller.status,
                "commission_basis_points": seller.commission_basis_points,
                "balance_cents": seller.balance_cents,
                "available_cents": marketplace::available_balance(&seller).await,
                "lifetime_earned_cents": seller.lifetime_earned_cents,
                "lifetime_paid_cents": seller.lifetime_paid_cents,
                "rating_average": (rating.0 * 10.0).round() / 10.0,
                "rating_count": rating.1,
            }),
            settings => serde_json::json!({
                "commission_basis_points": settings.commission_basis_points,
                "product_approval_required": settings.product_approval_required,
                "min_payout_cents": settings.min_payout_cents,
            }),
            products => products.iter().map(|product| serde_json::json!({
                "id": product.id,
                "category_id": product.category_id,
                "name": product.name,
                "slug": product.slug,
                "description": product.description,
                "price_cents": product.price_cents,
                "compare_at_price_cents": product.compare_at_price_cents,
                "stock": product.stock,
                "sku": product.sku,
                "image_url": product.image_url,
                "product_type": product.product_type,
                "is_active": product.is_active,
                "approval_status": product.approval_status,
            })).collect::<Vec<_>>(),
            categories => categories.iter().map(|category| serde_json::json!({"id": category.id, "name": category.name})).collect::<Vec<_>>(),
            orders,
            ledger => ledger.iter().map(|row| serde_json::json!({
                "id": row.id,
                "kind": row.kind,
                "order_id": row.order_id,
                "gross_cents": row.gross_cents,
                "commission_basis_points": row.commission_basis_points,
                "commission_cents": row.commission_cents,
                "amount_cents": row.amount_cents,
                "balance_after": row.balance_after,
                "note": row.note,
                "created_at": row.created_at,
            })).collect::<Vec<_>>(),
            payouts => payouts.iter().map(|row| serde_json::json!({
                "id": row.id,
                "number": row.number,
                "amount_cents": row.amount_cents,
                "currency": row.currency,
                "status": row.status,
                "method": row.method,
                "reference": row.reference,
                "created_at": row.created_at,
                "paid_at": row.paid_at,
            })).collect::<Vec<_>>(),
            notifications => notifications.iter().map(|row| serde_json::json!({
                "id": row.id,
                "kind": row.kind,
                "title": row.title,
                "body": row.body,
                "order_id": row.order_id,
                "read_at": row.read_at,
                "created_at": row.created_at,
            })).collect::<Vec<_>>(),
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct SellerProfileForm {
    pub store_name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub logo_url: Option<String>,
    #[serde(default)]
    pub payout_email: Option<String>,
}

pub async fn profile_update(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<SellerProfileForm>,
) -> laravel::Result<Redirect> {
    let mut seller = require_seller(&user).await?;
    let request = input.request();
    if input.store_name.trim().is_empty() {
        flash(request, "Give your store a name.");
        return Ok(Redirect::to("/seller/profile"));
    }
    let slug = marketplace::unique_seller_slug(input.store_name.trim(), Some(seller.id)).await;
    update!(seller {
        store_name: input.store_name.trim().to_string(),
        slug,
        description: clean(&input.description),
        email: clean(&input.email),
        phone: clean(&input.phone),
        logo_url: clean(&input.logo_url),
        payout_email: clean(&input.payout_email),
    })
    .await?;
    flash(request, "Store profile updated.");
    Ok(Redirect::to("/seller/profile"))
}

// ------------------------------------------------------- seller products

#[laravel::input]
#[validate(anyone)]
pub struct SellerProductForm {
    pub name: String,
    pub category_id: i64,
    #[serde(default)]
    pub description: Option<String>,
    pub price_cents: i64,
    #[serde(default)]
    pub compare_at_price_cents: Option<i64>,
    #[serde(default)]
    pub stock: i64,
    #[serde(default)]
    pub sku: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn default_true() -> bool {
    true
}

async fn unique_product_slug(name: &str, except_id: Option<i64>) -> String {
    let base = {
        let slug = marketplace::slugify(name);
        if slug.is_empty() { "product".to_string() } else { slug }
    };
    let mut candidate = base.clone();
    let mut suffix = 2;
    loop {
        let existing = Product::query()
            .filter(Product::slug.eq(candidate.clone()))
            .first()
            .await
            .ok()
            .flatten();
        match existing {
            None => return candidate,
            Some(row) if Some(row.id) == except_id => return candidate,
            Some(_) => {
                candidate = format!("{base}-{suffix}");
                suffix += 1;
            }
        }
    }
}

fn valid_product(input: &SellerProductForm) -> bool {
    !input.name.trim().is_empty() && input.price_cents >= 0 && input.stock >= 0
}

pub async fn products_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<SellerProductForm>,
) -> laravel::Result<Redirect> {
    let seller = require_seller(&user).await?;
    let request = input.request();
    if !valid_product(&input) || Category::find(input.category_id).await?.is_none() {
        flash(
            request,
            "Check the product: name, category, price and stock are required.",
        );
        return Ok(Redirect::to("/seller/products"));
    }
    let settings = marketplace::settings().await;
    let slug = unique_product_slug(input.name.trim(), None).await;
    let product = create!(Product {
        category_id: input.category_id,
        product_type: "simple".to_string(),
        name: input.name.trim().to_string(),
        slug,
        description: clean(&input.description),
        price_cents: input.price_cents,
        compare_at_price_cents: input.compare_at_price_cents.filter(|value| *value > 0),
        stock: input.stock,
        sku: clean(&input.sku),
        image_url: clean(&input.image_url),
        is_featured: false,
        is_active: input.is_active,
        seller_id: Some(seller.id),
        approval_status: if settings.product_approval_required {
            "pending".to_string()
        } else {
            "approved".to_string()
        },
    })
    .await?;
    let _ = crate::inventory::set_available(
        crate::inventory::Pool::product(product.id),
        product.stock,
        "seller product form",
    )
    .await;
    flash(
        request,
        if settings.product_approval_required {
            "Product submitted for approval."
        } else {
            "Product published."
        },
    );
    Ok(Redirect::to("/seller/products"))
}

pub async fn products_update(
    Authenticated(user): Authenticated<User>,
    product: Product,
    input: ValidRequest<SellerProductForm>,
) -> laravel::Result<Redirect> {
    let seller = require_seller(&user).await?;
    if product.seller_id != Some(seller.id) {
        laravel::abort!(404);
    }
    let request = input.request();
    if !valid_product(&input) || Category::find(input.category_id).await?.is_none() {
        flash(
            request,
            "Check the product: name, category, price and stock are required.",
        );
        return Ok(Redirect::to("/seller/products"));
    }
    let settings = marketplace::settings().await;
    // Editing an approved product re-enters approval when required;
    // rejected products go back to pending for another look.
    let approval_status = if settings.product_approval_required {
        "pending".to_string()
    } else {
        "approved".to_string()
    };
    let slug = unique_product_slug(input.name.trim(), Some(product.id)).await;
    let mut product = product;
    update!(product {
        category_id: input.category_id,
        name: input.name.trim().to_string(),
        slug,
        description: clean(&input.description),
        price_cents: input.price_cents,
        compare_at_price_cents: input.compare_at_price_cents.filter(|value| *value > 0),
        stock: input.stock,
        sku: clean(&input.sku),
        image_url: clean(&input.image_url),
        is_active: input.is_active,
        approval_status,
    })
    .await?;
    let _ = crate::inventory::set_available(
        crate::inventory::Pool::product(product.id),
        product.stock,
        "seller product form",
    )
    .await;
    flash(request, "Product updated.");
    Ok(Redirect::to("/seller/products"))
}

pub async fn products_destroy(
    Authenticated(user): Authenticated<User>,
    product: Product,
    request: Request,
) -> laravel::Result<Redirect> {
    let seller = require_seller(&user).await?;
    if product.seller_id != Some(seller.id) {
        laravel::abort!(404);
    }
    // Soft-hide rather than delete: order history keeps its product.
    let mut product = product;
    update!(product {
        is_active: false,
        approval_status: "rejected".to_string(),
    })
    .await?;
    flash(&request, "Product removed from the storefront.");
    Ok(Redirect::to("/seller/products"))
}

// --------------------------------------------------------- seller orders

#[laravel::input]
#[validate(anyone)]
pub struct SellerShipmentForm {
    #[serde(default)]
    pub carrier: Option<String>,
    #[serde(default)]
    pub tracking_number: Option<String>,
    #[serde(default)]
    pub items: Vec<SellerShipmentItem>,
}

#[laravel::input]
#[validate(anyone)]
pub struct SellerShipmentItem {
    pub order_item_id: i64,
    #[serde(default)]
    pub quantity: i64,
}

/// Ship own items of a split order. Items belonging to other sellers
/// (or the house) are refused, so a seller can only fulfill their part;
/// the main order status rolls up from all shipments.
pub async fn orders_ship(
    Authenticated(user): Authenticated<User>,
    order: Order,
    input: ValidRequest<SellerShipmentForm>,
) -> laravel::Result<Redirect> {
    let seller = require_seller(&user).await?;
    let request = input.request();
    let own_items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id) & OrderItem::seller_id.eq(Some(seller.id)))
        .get()
        .await?;
    if own_items.is_empty() {
        laravel::abort!(404);
    }
    let mut lines: Vec<crate::sales::ItemQuantity> = Vec::new();
    for requested in &input.items {
        if requested.quantity <= 0 {
            continue;
        }
        if !own_items.iter().any(|item| item.id == requested.order_item_id) {
            flash(request, "You can only ship your own items.");
            return Ok(Redirect::to("/seller/orders"));
        }
        lines.push(crate::sales::ItemQuantity {
            order_item_id: requested.order_item_id,
            quantity: requested.quantity,
        });
    }
    if lines.is_empty() {
        // Default: ship everything of mine that remains.
        let shipped = crate::sales::shipped_quantities(order.id).await?;
        for item in &own_items {
            let already = shipped
                .iter()
                .find(|row| row.0 == item.id)
                .map(|row| row.1)
                .unwrap_or(0);
            if item.quantity > already {
                lines.push(crate::sales::ItemQuantity {
                    order_item_id: item.id,
                    quantity: item.quantity - already,
                });
            }
        }
    }
    match crate::sales::create_shipment(
        &order,
        Some(user.id),
        crate::sales::NewShipment {
            seller_id: Some(seller.id),
            carrier: clean(&input.carrier),
            tracking_number: clean(&input.tracking_number),
            notes: Some(format!("Shipped by {}", seller.store_name)),
            mark_shipped: true,
            items: lines,
        },
    )
    .await
    {
        Ok(shipment) => flash(request, &format!("Shipment {} created.", shipment.number)),
        Err(message) => flash(request, &message),
    }
    Ok(Redirect::to("/seller/orders"))
}

#[laravel::input]
#[validate(anyone)]
pub struct SellerShipmentStatusForm {
    pub status: String,
    #[serde(default)]
    pub carrier: Option<String>,
    #[serde(default)]
    pub tracking_number: Option<String>,
}

pub async fn shipments_update(
    Authenticated(user): Authenticated<User>,
    shipment: Shipment,
    input: ValidRequest<SellerShipmentStatusForm>,
) -> laravel::Result<Redirect> {
    let seller = require_seller(&user).await?;
    if shipment.seller_id != Some(seller.id) {
        laravel::abort!(404);
    }
    let request = input.request();
    let Some(order) = Order::find(shipment.order_id).await? else {
        laravel::abort!(404);
    };
    match crate::sales::update_shipment_status(
        &order,
        &shipment,
        Some(user.id),
        &input.status,
        clean(&input.carrier),
        clean(&input.tracking_number),
    )
    .await
    {
        Ok(_) => flash(request, "Shipment updated."),
        Err(message) => flash(request, &message),
    }
    Ok(Redirect::to("/seller/orders"))
}

// --------------------------------------------------------------- payouts

#[laravel::input]
#[validate(anyone)]
pub struct PayoutForm {
    pub amount_cents: i64,
    #[serde(default)]
    pub method: Option<String>,
}

pub async fn payouts_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<PayoutForm>,
) -> laravel::Result<Redirect> {
    let seller = require_seller(&user).await?;
    let request = input.request();
    match marketplace::request_payout(&seller, input.amount_cents, clean(&input.method)).await {
        Ok(payout) => {
            crate::operations::notify_admins(
                "payout_requested",
                &format!("Payout requested: {}", payout.number),
                &format!("{} requested a payout.", seller.store_name),
                Some("/admin/extensions/marketplace"),
                Some(&format!("payout_requested:{}", payout.id)),
                Some("extensions.manage"),
            )
            .await;
            flash(request, &format!("Payout {} requested.", payout.number));
        }
        Err(message) => flash(request, &message),
    }
    Ok(Redirect::to("/seller/earnings"))
}

pub async fn payouts_cancel(
    Authenticated(user): Authenticated<User>,
    payout: SellerPayout,
    request: Request,
) -> laravel::Result<Redirect> {
    let seller = require_seller(&user).await?;
    if payout.seller_id != seller.id {
        laravel::abort!(404);
    }
    if payout.status == "requested" {
        let mut payout = payout;
        update!(payout {
            status: "cancelled".to_string()
        })
        .await?;
        flash(&request, "Payout request cancelled; the hold was released.");
    }
    Ok(Redirect::to("/seller/earnings"))
}

pub async fn notifications_read_all(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    let seller = require_seller(&user).await?;
    SellerNotification::query()
        .filter(SellerNotification::seller_id.eq(seller.id) & SellerNotification::read_at.is_null())
        .update()
        .read_at(Some(laravel::now().timestamp()))
        .await?;
    flash(&request, "Notifications marked read.");
    Ok(Redirect::to("/seller"))
}
