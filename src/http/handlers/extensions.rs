//! Account pages for Phase 6a: bookings, subscriptions, gift cards.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::models::{Booking, GiftCard, Product, Subscription, SubscriptionPlan, User};

async fn product_name(product_id: i64) -> String {
    Product::find(product_id)
        .await
        .ok()
        .flatten()
        .map(|product| product.name)
        .unwrap_or_else(|| "Product".to_string())
}

pub async fn bookings_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let rows = Booking::query()
        .filter(Booking::user_id.eq(Some(user.id)) | Booking::customer_email.eq(user.email.clone()))
        .order_by(Booking::slot_date.desc())
        .order_by(Booking::start_time.asc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    let mut bookings = Vec::new();
    for booking in rows {
        bookings.push(serde_json::json!({
            "id": booking.id,
            "product_name": product_name(booking.product_id).await,
            "slot_date": booking.slot_date,
            "start_time": booking.start_time,
            "end_time": booking.end_time,
            "quantity": booking.quantity,
            "status": booking.status,
            "order_id": booking.order_id,
        }));
    }
    Ok(inertia::render("Account/Bookings", props! { bookings }))
}

pub async fn bookings_cancel(
    Authenticated(user): Authenticated<User>,
    booking: Booking,
    request: Request,
) -> laravel::Result<Redirect> {
    let owns = booking.user_id == Some(user.id) || booking.customer_email == user.email;
    if !owns {
        laravel::abort!(404);
    }
    if matches!(booking.status.as_str(), "reserved" | "confirmed") {
        let mut booking = booking;
        update!(booking {
            status: "cancelled".to_string()
        })
        .await?;
        if let Ok(session) = request.session() {
            session.flash("status", "Booking cancelled. The seats were released.");
        }
    }
    Ok(Redirect::to("/account/bookings"))
}

pub async fn subscriptions_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let rows = Subscription::query()
        .filter(Subscription::user_id.eq(user.id))
        .order_by(Subscription::created_at.desc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    let mut subscriptions = Vec::new();
    for subscription in rows {
        let plan = SubscriptionPlan::find(subscription.plan_id).await.ok().flatten();
        subscriptions.push(serde_json::json!({
            "id": subscription.id,
            "product_name": product_name(subscription.product_id).await,
            "plan_name": plan.as_ref().map(|plan| plan.name.clone()),
            "interval_label": plan.as_ref().map(|plan| plan.interval_label()),
            "status": subscription.status,
            "quantity": subscription.quantity,
            "unit_price_cents": subscription.unit_price_cents,
            "currency": subscription.currency,
            "payment_method_code": subscription.payment_method_code,
            "next_billing_at": subscription.next_billing_at,
            "trial_ends_at": subscription.trial_ends_at,
            "skip_next": subscription.skip_next,
            "last_order_id": subscription.last_order_id,
        }));
    }
    Ok(inertia::render("Account/Subscriptions", props! { subscriptions }))
}

#[laravel::input]
#[validate(anyone)]
pub struct SubscriptionAction {
    pub action: String,
}

pub async fn subscriptions_update(
    Authenticated(user): Authenticated<User>,
    subscription: Subscription,
    input: ValidRequest<SubscriptionAction>,
) -> laravel::Result<Redirect> {
    if subscription.user_id != user.id {
        laravel::abort!(404);
    }
    let request = input.request();
    let mut subscription = subscription;
    let message = match input.action.as_str() {
        "pause" if matches!(subscription.status.as_str(), "active" | "trialing" | "past_due") => {
            update!(subscription {
                status: "paused".to_string()
            })
            .await?;
            "Subscription paused."
        }
        "resume" if subscription.status == "paused" => {
            update!(subscription {
                status: "active".to_string()
            })
            .await?;
            "Subscription resumed."
        }
        "skip" if matches!(subscription.status.as_str(), "active" | "trialing") => {
            let skip = !subscription.skip_next;
            update!(subscription { skip_next: skip }).await?;
            if skip {
                "Your next renewal will be skipped."
            } else {
                "Skip removed; your next renewal will run."
            }
        }
        "cancel" if subscription.status != "cancelled" => {
            update!(subscription {
                status: "cancelled".to_string(),
                cancelled_at: Some(laravel::now().timestamp()),
            })
            .await?;
            "Subscription cancelled."
        }
        _ => "That action is not available for this subscription.",
    };
    if let Ok(session) = request.session() {
        session.flash("status", message);
    }
    Ok(Redirect::to("/account/subscriptions"))
}

pub async fn gift_cards_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let rows = GiftCard::query()
        .filter(GiftCard::purchaser_user_id.eq(Some(user.id)) | GiftCard::recipient_email.eq(Some(user.email.clone())))
        .order_by(GiftCard::created_at.desc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    let gift_cards: Vec<serde_json::Value> = rows
        .iter()
        .map(|card| {
            serde_json::json!({
                "id": card.id,
                "code": card.code,
                "initial_amount_cents": card.initial_amount_cents,
                "balance_cents": card.balance_cents,
                "currency": card.currency,
                "status": card.status,
                "recipient_email": card.recipient_email,
                "deliver_at": card.deliver_at,
                "delivered_at": card.delivered_at,
                "expires_at": card.expires_at,
                "purchased_by_you": card.purchaser_user_id == Some(user.id),
            })
        })
        .collect();
    Ok(inertia::render(
        "Account/GiftCards",
        props! {
            giftCards => gift_cards,
            checkedCard => serde_json::Value::Null,
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct GiftCardCheck {
    pub code: String,
}

/// Balance check by code. Only balance/status/expiry are shown.
pub async fn gift_cards_check(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<GiftCardCheck>,
) -> laravel::Result<Page> {
    let _ = &user;
    let checked = match crate::extensions::find_gift_card(&input.code).await {
        Some(card) => serde_json::json!({
            "found": true,
            "balance_cents": card.balance_cents,
            "currency": card.currency,
            "status": card.status,
            "expires_at": card.expires_at,
        }),
        None => serde_json::json!({ "found": false }),
    };
    Ok(inertia::render(
        "Account/GiftCards",
        props! {
            giftCards => Vec::<serde_json::Value>::new(),
            checkedCard => checked,
        },
    ))
}

// ------------------------------------------------- Phase 6b: loyalty

pub async fn loyalty_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let settings = crate::b2b::loyalty_settings().await;
    let account = crate::b2b::loyalty_account(user.id).await?;
    let transactions = crate::models::LoyaltyTransaction::query()
        .filter(crate::models::LoyaltyTransaction::user_id.eq(user.id))
        .order_by(crate::models::LoyaltyTransaction::id.desc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    let expiring: i64 = transactions
        .iter()
        .filter(|row| {
            row.remaining_points > 0
                && row.expires_at.as_ref().is_some_and(|expires| {
                    *expires <= crate::extensions::add_interval(laravel::now().timestamp(), "day", 30)
                })
        })
        .map(|row| row.remaining_points)
        .sum();
    Ok(inertia::render(
        "Account/Loyalty",
        props! {
            account => serde_json::json!({
                "points_balance": account.points_balance,
                "lifetime_earned": account.lifetime_earned,
                "lifetime_redeemed": account.lifetime_redeemed,
                "expiring_soon": expiring,
            }),
            settings => serde_json::json!({
                "enabled": settings.enabled,
                "earn_points_per_100_cents": settings.earn_points_per_100_cents,
                "point_value_cents": settings.point_value_cents,
                "min_redeem_points": settings.min_redeem_points,
                "max_redeem_percent": settings.max_redeem_percent,
                "expiry_days": settings.expiry_days,
            }),
            transactions => transactions.iter().map(|row| serde_json::json!({
                "id": row.id,
                "kind": row.kind,
                "points": row.points,
                "balance_after": row.balance_after,
                "order_id": row.order_id,
                "expires_at": row.expires_at,
                "remaining_points": row.remaining_points,
                "note": row.note,
                "created_at": row.created_at,
            })).collect::<Vec<_>>(),
        },
    ))
}

// --------------------------------------------------- Phase 6b: company

async fn company_page_props(user: &User) -> serde_json::Value {
    let Some(context) = crate::b2b::company_for_user(user.id).await else {
        return serde_json::json!({ "company": null, "members": [], "pending_approvals": [], "credit_orders": [] });
    };
    let company = &context.company;
    let members = crate::b2b::company_members(company.id).await;
    let orders = crate::models::Order::query()
        .filter(crate::models::Order::company_id.eq(Some(company.id)))
        .order_by(crate::models::Order::id.desc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    let order_json = |order: &crate::models::Order| {
        serde_json::json!({
            "id": order.id,
            "number": order.number,
            "customer_name": order.customer_name,
            "customer_email": order.customer_email,
            "status": order.status,
            "payment_status": order.payment_status,
            "approval_status": order.approval_status,
            "total_cents": order.total_cents,
            "currency": order.currency,
            "purchase_order_number": order.purchase_order_number,
            "payment_method_code": order.payment_method_code,
            "payment_due_at": order.payment_due_at,
            "overdue": crate::b2b::is_overdue(order),
            "placed_by_you": order.user_id == Some(user.id),
            "created_at": order.created_at,
        })
    };
    serde_json::json!({
        "company": {
            "id": company.id,
            "name": company.name,
            "code": company.code,
            "tax_id": company.tax_id,
            "email": company.email,
            "phone": company.phone,
            "billing_address": company.billing_address,
            "shipping_address": company.shipping_address,
            "credit_limit_cents": company.credit_limit_cents,
            "credit_outstanding_cents": crate::b2b::credit_outstanding_cents(company.id).await,
            "credit_available_cents": crate::b2b::credit_available_cents(company).await,
            "payment_terms_days": company.payment_terms_days,
            "approval_threshold_cents": company.approval_threshold_cents,
            "your_role": context.member.role,
        },
        "members": members.iter().map(|(member, member_user)| serde_json::json!({
            "id": member.id,
            "user_id": member.user_id,
            "name": member_user.as_ref().map(|u| u.name.clone()),
            "email": member_user.as_ref().map(|u| u.email.clone()),
            "role": member.role,
            "is_active": member.is_active,
            "is_you": member.user_id == user.id,
        })).collect::<Vec<_>>(),
        "pending_approvals": orders.iter().filter(|o| o.approval_status == "pending").map(order_json).collect::<Vec<_>>(),
        "credit_orders": orders.iter().filter(|o| o.payment_method_code.as_deref() == Some("company_credit")).map(order_json).collect::<Vec<_>>(),
        "orders": orders.iter().map(order_json).collect::<Vec<_>>(),
    })
}

pub async fn company_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let data = company_page_props(&user).await;
    Ok(inertia::render("Account/Company", props! { data => data }))
}

#[laravel::input]
#[validate(anyone)]
pub struct CompanyForm {
    pub name: String,
    #[serde(default)]
    pub tax_id: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub billing_address: Option<String>,
    #[serde(default)]
    pub shipping_address: Option<String>,
}

fn clean(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

pub async fn company_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<CompanyForm>,
) -> laravel::Result<Redirect> {
    let request = input.request();
    let flash = |message: &str| {
        if let Ok(session) = request.session() {
            session.flash("status", message.to_string());
        }
    };
    if crate::b2b::company_for_user(user.id).await.is_some() {
        flash("You already belong to a company account.");
        return Ok(Redirect::to("/account/company"));
    }
    if input.name.trim().is_empty() {
        flash("Give your company a name.");
        return Ok(Redirect::to("/account/company"));
    }
    let code = format!(
        "CO-{}",
        laravel::str::random(8)
            .to_uppercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
    );
    let company = laravel::model::create!(crate::models::Company {
        name: input.name.trim().to_string(),
        code,
        tax_id: clean(&input.tax_id),
        email: clean(&input.email),
        phone: clean(&input.phone),
        billing_address: clean(&input.billing_address),
        shipping_address: clean(&input.shipping_address),
        credit_limit_cents: 0_i64,
        payment_terms_days: 30_i64,
        approval_threshold_cents: None::<i64>,
        customer_group_id: None::<i64>,
        is_active: true,
    })
    .await?;
    let _ = laravel::model::create!(crate::models::CompanyMember {
        company_id: company.id,
        user_id: user.id,
        role: "admin".to_string(),
        is_active: true,
    })
    .await?;
    crate::operations::notify_admins(
        "company_created",
        &format!("New company account: {}", company.name),
        &format!(
            "{} created a company account. Set its credit limit and terms in admin.",
            user.email
        ),
        Some("/admin/extensions/companies"),
        Some(&format!("company_created:{}", company.id)),
        Some("extensions.manage"),
    )
    .await;
    flash("Company account created. Ask the store team to set your credit limit and terms.");
    Ok(Redirect::to("/account/company"))
}

#[laravel::input]
#[validate(anyone)]
pub struct CompanyMemberForm {
    pub email: String,
    #[serde(default = "buyer_role")]
    pub role: String,
}

fn buyer_role() -> String {
    "buyer".to_string()
}

pub async fn company_members_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<CompanyMemberForm>,
) -> laravel::Result<Redirect> {
    let request = input.request();
    let flash = |message: &str| {
        if let Ok(session) = request.session() {
            session.flash("status", message.to_string());
        }
    };
    let Some(context) = crate::b2b::company_for_user(user.id).await else {
        laravel::abort!(404);
    };
    if !context.member.is_admin() {
        laravel::abort!(403);
    }
    if !crate::models::COMPANY_ROLES.contains(&input.role.as_str()) {
        flash("Choose a valid role: buyer, approver or admin.");
        return Ok(Redirect::to("/account/company"));
    }
    let email = input.email.trim().to_lowercase();
    let Some(member_user) = User::query().filter(User::email.eq(email.clone())).first().await? else {
        flash("No account with that email yet — ask them to register first, then add them.");
        return Ok(Redirect::to("/account/company"));
    };
    if crate::b2b::company_for_user(member_user.id).await.is_some() {
        flash("That person already belongs to a company account.");
        return Ok(Redirect::to("/account/company"));
    }
    let _ = laravel::model::create!(crate::models::CompanyMember {
        company_id: context.company.id,
        user_id: member_user.id,
        role: input.role.clone(),
        is_active: true,
    })
    .await?;
    flash("Member added.");
    Ok(Redirect::to("/account/company"))
}

#[laravel::input]
#[validate(anyone)]
pub struct CompanyMemberAction {
    pub action: String,
    #[serde(default)]
    pub role: Option<String>,
}

pub async fn company_members_update(
    Authenticated(user): Authenticated<User>,
    member: crate::models::CompanyMember,
    input: ValidRequest<CompanyMemberAction>,
) -> laravel::Result<Redirect> {
    let request = input.request();
    let flash = |message: &str| {
        if let Ok(session) = request.session() {
            session.flash("status", message.to_string());
        }
    };
    let Some(context) = crate::b2b::company_for_user(user.id).await else {
        laravel::abort!(404);
    };
    if member.company_id != context.company.id {
        laravel::abort!(404);
    }
    if !context.member.is_admin() {
        laravel::abort!(403);
    }
    let mut member = member;
    match input.action.as_str() {
        "role" => {
            let role = input.role.clone().unwrap_or_default();
            if !crate::models::COMPANY_ROLES.contains(&role.as_str()) {
                flash("Choose a valid role.");
            } else if member.user_id == user.id && role != "admin" {
                flash("You cannot demote yourself — ask another company admin.");
            } else {
                update!(member { role }).await?;
                flash("Member role updated.");
            }
        }
        "remove" => {
            if member.user_id == user.id {
                flash("You cannot remove yourself.");
            } else {
                member.delete().await?;
                flash("Member removed.");
            }
        }
        "toggle" => {
            if member.user_id == user.id {
                flash("You cannot deactivate yourself.");
            } else {
                let next = !member.is_active;
                update!(member { is_active: next }).await?;
                flash(if next {
                    "Member reactivated."
                } else {
                    "Member deactivated."
                });
            }
        }
        _ => flash("Unknown action."),
    }
    Ok(Redirect::to("/account/company"))
}

#[laravel::input]
#[validate(anyone)]
pub struct ApprovalForm {
    pub action: String,
}

pub async fn company_approval(
    Authenticated(user): Authenticated<User>,
    order: crate::models::Order,
    input: ValidRequest<ApprovalForm>,
) -> laravel::Result<Redirect> {
    let request = input.request();
    let Some(context) = crate::b2b::company_for_user(user.id).await else {
        laravel::abort!(404);
    };
    if order.company_id != Some(context.company.id) {
        laravel::abort!(404);
    }
    if !context.member.can_approve() {
        laravel::abort!(403);
    }
    if order.user_id == Some(user.id) {
        if let Ok(session) = request.session() {
            session.flash(
                "status",
                "You cannot approve your own order — another approver must decide.",
            );
        }
        return Ok(Redirect::to("/account/company"));
    }
    let approve = input.action == "approve";
    let done = crate::b2b::decide_approval(&order, &user, approve).await?;
    if let Ok(session) = request.session() {
        session.flash(
            "status",
            if done && approve {
                "Order approved."
            } else if done {
                "Order rejected and cancelled."
            } else {
                "That order is not awaiting approval."
            },
        );
    }
    Ok(Redirect::to("/account/company"))
}

// ---------------------------------------------------- Phase 6b: quotes

pub async fn quotes_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let rows = crate::models::Quote::query()
        .filter(crate::models::Quote::user_id.eq(user.id))
        .order_by(crate::models::Quote::id.desc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    let mut quotes = Vec::new();
    for quote in rows {
        let items = crate::b2b::quote_items(quote.id).await;
        quotes.push(serde_json::json!({
            "id": quote.id,
            "number": quote.number,
            "status": if quote.is_expired() && quote.status == "quoted" { "expired" } else { quote.status.as_str() },
            "message": quote.message,
            "admin_note": quote.admin_note,
            "currency": quote.currency,
            "subtotal_cents": quote.subtotal_cents,
            "discount_cents": quote.discount_cents,
            "shipping_cents": quote.shipping_cents,
            "tax_cents": quote.tax_cents,
            "total_cents": quote.total_cents,
            "valid_until": quote.valid_until,
            "order_id": quote.order_id,
            "created_at": quote.created_at,
            "items": items.iter().map(|item| serde_json::json!({
                "id": item.id,
                "name": item.name,
                "sku": item.sku,
                "quantity": item.quantity,
                "requested_unit_price_cents": item.requested_unit_price_cents,
                "unit_price_cents": item.unit_price_cents,
                "line_total_cents": item.line_total_cents,
            })).collect::<Vec<_>>(),
        }));
    }
    let company = crate::b2b::company_for_user(user.id).await;
    Ok(inertia::render(
        "Account/Quotes",
        props! {
            quotes => quotes,
            creditAvailableCents => match &company {
                Some(context) if context.company.credit_enabled() => {
                    Some(crate::b2b::credit_available_cents(&context.company).await)
                }
                _ => None,
            },
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct QuoteRequestForm {
    #[serde(default)]
    pub product_id: Option<i64>,
    #[serde(default)]
    pub variant_id: Option<i64>,
    #[serde(default = "one_quantity")]
    pub quantity: i64,
    #[serde(default)]
    pub message: Option<String>,
}

fn one_quantity() -> i64 {
    1
}

/// Quote request from a product (product_id set) or the current cart.
pub async fn quotes_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<QuoteRequestForm>,
) -> laravel::Result<Redirect> {
    let request = input.request();
    let flash = |message: &str| {
        if let Ok(session) = request.session() {
            session.flash("status", message.to_string());
        }
    };
    let pricing = crate::pricing::Pricing::for_user(Some(&user)).await;
    let mut lines = Vec::new();
    if let Some(product_id) = input.product_id {
        let Some(product) = Product::find(product_id).await? else {
            laravel::abort!(404);
        };
        let variant = crate::http::handlers::cart::resolve_variant(&product, input.variant_id).await?;
        let quantity = input.quantity.clamp(1, 100_000);
        let (unit_price, _, _) = pricing.unit_price(&product, variant.as_ref(), quantity);
        lines.push((
            product,
            variant.as_ref().map(|variant| variant.id),
            variant.as_ref().map(|variant| variant.name.clone()),
            quantity,
            unit_price,
        ));
    } else {
        let cart = crate::http::handlers::cart::current_cart(request).await?;
        let validated = crate::http::handlers::cart::validated_cart(cart.id, Some(&user)).await?;
        for line in validated.lines {
            lines.push((
                line.product,
                line.item.variant_id,
                line.item.variant_name.clone(),
                line.item.quantity,
                line.item.unit_price_cents,
            ));
        }
    }
    if lines.is_empty() {
        flash("Add items to your cart first, then request a quote.");
        return Ok(Redirect::to("/cart"));
    }
    let company_id = crate::b2b::company_for_user(user.id)
        .await
        .map(|context| context.company.id);
    let quote = crate::b2b::create_quote_request(&user, company_id, clean(&input.message), "USD", lines).await?;
    flash(&format!(
        "Quote request {} sent. We will reply with priced terms.",
        quote.number
    ));
    Ok(Redirect::to("/account/quotes"))
}

#[laravel::input]
#[validate(anyone)]
pub struct QuoteAcceptForm {
    #[serde(default)]
    pub use_credit: bool,
    #[serde(default)]
    pub purchase_order_number: Option<String>,
}

pub async fn quotes_accept(
    Authenticated(user): Authenticated<User>,
    quote: crate::models::Quote,
    input: ValidRequest<QuoteAcceptForm>,
) -> laravel::Result<Redirect> {
    let request = input.request();
    if quote.user_id != user.id {
        laravel::abort!(404);
    }
    match crate::b2b::accept_quote(
        &quote,
        &user,
        input.use_credit,
        clean(&input.purchase_order_number),
        None,
    )
    .await
    {
        Ok(order) => {
            if let Ok(session) = request.session() {
                session.flash(
                    "status",
                    format!(
                        "Quote accepted — order {} created{}.",
                        order.number,
                        if order.approval_status == "pending" {
                            " and sent for company approval"
                        } else {
                            ""
                        }
                    ),
                );
            }
            Ok(Redirect::to(format!("/account/orders/{}", order.id)))
        }
        Err(message) => {
            if let Ok(session) = request.session() {
                session.flash("status", message);
            }
            Ok(Redirect::to("/account/quotes"))
        }
    }
}

pub async fn quotes_reject(
    Authenticated(user): Authenticated<User>,
    quote: crate::models::Quote,
    request: Request,
) -> laravel::Result<Redirect> {
    if quote.user_id != user.id {
        laravel::abort!(404);
    }
    if matches!(quote.status.as_str(), "requested" | "quoted") {
        let mut quote = quote;
        update!(quote {
            status: "rejected".to_string()
        })
        .await?;
    }
    if let Ok(session) = request.session() {
        session.flash("status", "Quote declined.");
    }
    Ok(Redirect::to("/account/quotes"))
}
