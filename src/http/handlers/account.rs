use laravel::auth::{Auth, Authenticated, TwoFactor, TwoFactorAuthenticatable};
use laravel::container::Inject;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Valid, ValidRequest, invalid};

use crate::http::handlers::{customers, extensions};
use crate::models::{
    Address, Booking, CompanyMember, DownloadEntitlement, Invoice, LoyaltyTransaction, Order, OrderItem, Quote,
    Subscription, User,
};
use crate::sales::{self, ItemQuantity};
use rupirate::fortify::{Fortify, FortifyError};

#[laravel::input]
#[validate(anyone)]
pub struct ProfileForm {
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
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordForm {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

fn fortify_field_error(error: laravel::Error, field: &'static str) -> laravel::Error {
    let Some(fortify_error) = error.downcast_ref::<FortifyError>().cloned() else {
        return error;
    };
    let message = match fortify_error {
        FortifyError::PasswordConfirmationFailed => "The password is incorrect.".to_string(),
        FortifyError::TwoFactorDisabled => "Two-factor authentication is disabled for this store.".to_string(),
        FortifyError::TooManyAttempts { retry_after_seconds } => {
            format!("Too many attempts. Please try again in {retry_after_seconds} seconds.")
        }
        other => other.to_string(),
    };
    let mut errors = laravel::validation::InvalidInput::new();
    errors.add(field, message);
    errors.into()
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let all_orders = Order::query()
        .filter(Order::user_id.eq(Some(user.id)) | Order::customer_email.eq(user.email.clone()))
        .order_by(Order::created_at.desc())
        .get()
        .await
        .unwrap_or_default();
    let order_count = all_orders.len();
    let orders: Vec<Order> = all_orders.iter().take(5).cloned().collect();
    let attention = attention_cards(&user, &all_orders).await;
    Ok(inertia::render(
        "Account/Dashboard",
        props! {
            "account.name" => user.name.clone(),
            "account.email" => user.email.clone(),
            "account.role" => user.role.clone(),
            orders,
            "stats.orderCount" => order_count,
            attention,
        },
    ))
}

/// "What needs me" cards for the account overview, from real records.
/// Zero-state cards are omitted entirely.
async fn attention_cards(user: &User, orders: &[Order]) -> Vec<serde_json::Value> {
    let mut cards = Vec::new();
    let now = laravel::now().timestamp();

    // Orders awaiting company approval (approver/admin, not their own).
    if let Some(member) = CompanyMember::query()
        .filter(CompanyMember::user_id.eq(user.id) & CompanyMember::is_active.eq(true))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .next()
        && member.can_approve()
    {
        let pending = Order::query()
            .filter(Order::company_id.eq(Some(member.company_id)) & Order::approval_status.eq("pending".to_string()))
            .get()
            .await
            .unwrap_or_default()
            .into_iter()
            .filter(|order| order.user_id != Some(user.id))
            .count();
        if pending > 0 {
            cards.push(serde_json::json!({
                "kind": "approvals",
                "title": format!("{pending} order{} awaiting your approval", if pending == 1 { "" } else { "s" }),
                "detail": "Company orders over the approval threshold need a decision.",
                "href": "/account/business?tab=team",
                "cta": "Review approvals",
            }));
        }
    }

    // Quotes priced and waiting on the customer.
    let quoted: Vec<Quote> = Quote::query()
        .filter(Quote::user_id.eq(user.id) & Quote::status.eq("quoted".to_string()))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|quote| !quote.is_expired())
        .collect();
    if let Some(quote) = quoted.first() {
        cards.push(serde_json::json!({
            "kind": "quote",
            "title": format!("Quote {} is ready", quote.number),
            "detail": "Review the priced quote and accept it to place the order.",
            "date": quote.valid_until.map(|until| until.format("%Y-%m-%d")),
            "href": "/account/business?tab=quotes",
            "cta": "View quote",
        }));
    }

    // Unpaid orders (excluding cancelled / awaiting approval).
    let unpaid: Vec<&Order> = orders
        .iter()
        .filter(|order| {
            matches!(order.payment_status.as_str(), "unpaid" | "pending")
                && order.status != "cancelled"
                && order.approval_status != "pending"
                && order.total_cents > 0
        })
        .collect();
    if let Some(order) = unpaid.first() {
        cards.push(serde_json::json!({
            "kind": "unpaid",
            "title": format!(
                "{} unpaid order{}",
                unpaid.len(),
                if unpaid.len() == 1 { "" } else { "s" }
            ),
            "detail": format!("Latest is {} — payment is still outstanding.", order.number),
            "href": format!("/account/orders/{}", order.id),
            "cta": "View order",
        }));
    }

    // Loyalty points expiring within 30 days.
    let horizon = crate::b2b::days_from_now(30);
    let expiring: Vec<LoyaltyTransaction> = LoyaltyTransaction::query()
        .filter(LoyaltyTransaction::user_id.eq(user.id))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|row| {
            row.remaining_points > 0
                && row
                    .expires_at
                    .as_ref()
                    .is_some_and(|expires| *expires > now && *expires <= horizon)
        })
        .collect();
    let expiring_points: i64 = expiring.iter().map(|row| row.remaining_points).sum();
    if expiring_points > 0 {
        let earliest = expiring.iter().filter_map(|row| row.expires_at).min();
        cards.push(serde_json::json!({
            "kind": "points",
            "title": format!("{expiring_points} points expiring soon"),
            "detail": "Use them at checkout before they lapse.",
            "date": earliest.map(|expires| expires.format("%Y-%m-%d")),
            "href": "/account/wallet?tab=loyalty",
            "cta": "View points",
        }));
    }

    // Next upcoming booking.
    let today = laravel::now().format("%Y-%m-%d").to_string();
    let next_booking = Booking::query()
        .filter(Booking::user_id.eq(Some(user.id)))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|booking| matches!(booking.status.as_str(), "reserved" | "confirmed") && booking.slot_date >= today)
        .min_by(|a, b| a.slot_date.cmp(&b.slot_date).then(a.start_time.cmp(&b.start_time)));
    if let Some(booking) = next_booking {
        cards.push(serde_json::json!({
            "kind": "booking",
            "title": "Upcoming booking",
            "date": booking.slot_date.clone(),
            "detail": format!(
                "{}–{} · {} seat{}",
                booking.start_time,
                booking.end_time,
                booking.quantity,
                if booking.quantity == 1 { "" } else { "s" }
            ),
            "href": "/account/wallet?tab=bookings",
            "cta": "View bookings",
        }));
    }

    // Next subscription renewal.
    let next_renewal = Subscription::query()
        .filter(Subscription::user_id.eq(user.id) & Subscription::status.eq("active".to_string()))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter_map(|subscription| subscription.next_billing_at.map(|at| (at, subscription)))
        .filter(|(at, _)| *at >= now)
        .min_by_key(|(at, _)| *at);
    if let Some((at, _)) = next_renewal {
        cards.push(serde_json::json!({
            "kind": "subscription",
            "title": "Subscription renews soon",
            "detail": "Pause or skip it any time before it renews.",
            "date": at.format("%Y-%m-%d"),
            "href": "/account/wallet?tab=subscriptions",
            "cta": "Manage subscriptions",
        }));
    }

    cards
}

pub async fn orders(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let orders = Order::query()
        .filter(Order::user_id.eq(Some(user.id)) | Order::customer_email.eq(user.email.clone()))
        .order_by(Order::created_at.desc())
        .get()
        .await
        .unwrap_or_default();
    Ok(inertia::render(
        "Account/Orders/Index",
        props! {
            "account.name" => user.name.clone(),
            "account.email" => user.email.clone(),
            "account.role" => user.role.clone(),
            orders,
        },
    ))
}

pub async fn show_order(Authenticated(user): Authenticated<User>, order: Order) -> laravel::Result<Page> {
    let owns = order.user_id == Some(user.id) || order.customer_email == user.email;
    if !owns {
        laravel::abort!(403);
    }
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await
        .unwrap_or_default();
    let workspace = sales::workspace_props(order.id, true).await;
    Ok(inertia::render(
        "Account/Orders/Show",
        props! {
            "account.name" => user.name.clone(),
            "account.email" => user.email.clone(),
            "account.role" => user.role.clone(),
            order,
            items,
            workspace,
        },
    ))
}

async fn default_address(user_id: i64) -> Option<Address> {
    Address::query()
        .filter(Address::user_id.eq(user_id))
        .order_by(Address::is_default_shipping.desc())
        .order_by(Address::id.asc())
        .first()
        .await
        .ok()
        .flatten()
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    input: ValidRequest<ProfileForm>,
) -> laravel::Result<Redirect> {
    let user_id = user.id;
    let name = input.name.trim().to_string();
    let phone = non_empty(input.phone.clone());
    let line1 = input.line1.trim().to_string();
    let line2 = non_empty(input.line2.clone());
    let city = input.city.trim().to_string();
    let state = non_empty(input.state.clone());
    let postal_code = input.postal_code.trim().to_string();
    let country = non_empty(input.country.clone()).unwrap_or_else(|| "US".to_string());

    update!(user {
        name: name.clone(),
        phone: phone.clone()
    })
    .await?;

    if let Some(mut address) = default_address(user_id).await {
        update!(address {
            name: name.clone(),
            phone: phone.clone(),
            line1: line1.clone(),
            line2: line2.clone(),
            city: city.clone(),
            state: state.clone(),
            postal_code: postal_code.clone(),
            country: country.clone(),
            is_default_shipping: true,
            is_default_billing: true
        })
        .await?;
    } else {
        let _ = create!(Address {
            user_id,
            name,
            phone,
            line1,
            line2,
            city,
            state,
            postal_code,
            country,
            is_default_shipping: true,
            is_default_billing: true,
        })
        .await?;
    }

    Ok(Redirect::to("/account/settings?tab=profile").with("status", "Profile updated."))
}

pub async fn update_password(auth: Auth<User>, Valid(input): Valid<PasswordForm>) -> laravel::Result<Redirect> {
    auth.update_password(&input.password).await?;
    Ok(Redirect::to("/account/settings?tab=profile").with("status", "Password updated."))
}

pub async fn addresses() -> Redirect {
    Redirect::to("/account/addresses")
}

async fn downloads_props(user: &User) -> serde_json::Value {
    let entitlements = DownloadEntitlement::query()
        .filter(
            DownloadEntitlement::user_id.eq(Some(user.id)) | DownloadEntitlement::customer_email.eq(user.email.clone()),
        )
        .order_by(DownloadEntitlement::created_at.desc())
        .get()
        .await
        .unwrap_or_default();
    // The stored file URL never reaches the page: each download goes
    // through a temporary signed proxy route that enforces the limit.
    let downloads: Vec<serde_json::Value> = entitlements
        .iter()
        .map(|entitlement| {
            let url = laravel::url::temporary_signed_route(download_file, 30.minutes(), entitlement.id)
                .unwrap_or_else(|_| format!("/account/downloads/{}/file", entitlement.id));
            serde_json::json!({
                "id": entitlement.id,
                "name": entitlement.name,
                "url": url,
                "downloads_limit": entitlement.downloads_limit,
                "downloads_used": entitlement.downloads_used,
                "remaining": entitlement.remaining(),
                "order_id": entitlement.order_id,
                "created_at": entitlement.created_at,
            })
        })
        .collect();
    serde_json::json!(downloads)
}

/// Signed download proxy: the route carries `ValidateSignature`, so the
/// link expires and cannot be tampered with; ownership is still checked
/// against the signed-in customer. The use is claimed atomically (a
/// guarded increment), so parallel clicks cannot pass the limit, and only
/// then does the customer get redirected to the stored file URL.
pub async fn download_file(
    Authenticated(user): Authenticated<User>,
    entitlement: DownloadEntitlement,
) -> laravel::Result<Redirect> {
    if entitlement.user_id != Some(user.id) && entitlement.customer_email != user.email {
        laravel::abort!(404);
    }
    let mut claim = DownloadEntitlement::query().filter(DownloadEntitlement::id.eq(entitlement.id));
    if let Some(limit) = entitlement.downloads_limit {
        claim = claim.filter(DownloadEntitlement::downloads_used.lt(limit));
    }
    let affected = claim.increment(DownloadEntitlement::downloads_used, 1).await?;
    if affected != 1 {
        return Ok(Redirect::to("/account/wallet?tab=downloads").with("status", "This download has reached its limit."));
    }
    Ok(Redirect::to(entitlement.url.clone()))
}

fn owns_order(user: &User, order: &Order) -> bool {
    order.user_id == Some(user.id) || order.customer_email == user.email
}

pub async fn show_invoice(
    Authenticated(user): Authenticated<User>,
    order: Order,
    invoice: Invoice,
) -> laravel::Result<laravel::http::Response> {
    if !owns_order(&user, &order) || invoice.order_id != order.id {
        laravel::abort!(404);
    }
    let html = sales::invoice_html(&order, &invoice).await?;
    Ok(laravel::http::Response::new(html)
        .with_header("Content-Type", "text/html; charset=utf-8")
        .with_header("Cache-Control", "private, no-store"))
}

pub async fn download_invoice(
    Authenticated(user): Authenticated<User>,
    order: Order,
    invoice: Invoice,
) -> laravel::Result<laravel::http::Response> {
    if !owns_order(&user, &order) || invoice.order_id != order.id {
        laravel::abort!(404);
    }
    let bytes = sales::invoice_pdf(&order, &invoice).await?;
    Ok(laravel::http::Response::new(bytes)
        .with_header("Content-Type", "application/pdf")
        .with_header("Cache-Control", "private, no-store")
        .with_header(
            "Content-Disposition",
            format!("attachment; filename=\"{}.pdf\"", invoice.number),
        ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReturnItemInput {
    #[validate(required)]
    pub order_item_id: i64,
    #[serde(default)]
    pub quantity: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReturnInput {
    #[validate(required, max_length(2000))]
    pub reason: String,
    #[serde(default)]
    pub items: Vec<ReturnItemInput>,
}

pub async fn store_return(
    Authenticated(user): Authenticated<User>,
    order: Order,
    Valid(input): Valid<ReturnInput>,
) -> laravel::Result<Redirect> {
    if !owns_order(&user, &order) {
        laravel::abort!(404);
    }
    let items = input
        .items
        .iter()
        .map(|item| ItemQuantity {
            order_item_id: item.order_item_id,
            quantity: item.quantity,
        })
        .collect();
    match sales::create_return(&order, Some(user.id), &input.reason, items).await {
        Ok(request) => {
            crate::operations::notify_admins(
                "return_request",
                &format!("Return {} requested", request.number),
                &format!("{} requested a return on order {}.", user.email, order.number),
                Some(&format!("/admin/orders/{}", order.id)),
                Some(&format!("return_request:{}", request.id)),
                Some("orders.manage"),
            )
            .await;
            Ok(Redirect::to(format!("/account/orders/{}", order.id))
                .with("status", format!("Return {} requested.", request.number)))
        }
        Err(message) => invalid!(items => message),
    }
}

// ---- Security: two-factor authentication (framework + fortify gate) ----
//
// Enrollment, secret storage, recovery codes, and the login challenge
// are the framework's; fortify's gate adds the fail-closed toggle and
// audit events. Users enrolled under the old fortify storage must
// re-enroll: their old authenticator entry and recovery codes no
// longer work (see the auth migration in database/migrations).

fn two_factor_state(user: &User) -> serde_json::Value {
    serde_json::json!({
        "enrolled": user.has_two_factor(),
        "confirmed": user.has_two_factor(),
        "hasPassword": user.password.is_some(),
        "provider": user.provider.as_ref().map(|provider| provider.to_string()),
    })
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPasswordForm {
    #[validate(required)]
    pub password: Password,
}

pub async fn two_factor_begin(
    auth: Auth<User>,
    fortify: Inject<Fortify>,
    two_factor: TwoFactor<User>,
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<ConfirmPasswordForm>,
) -> laravel::Result<Page> {
    if user.password.is_none() {
        return Ok(settings_page(&user, "security", None).await);
    }
    fortify
        .password_confirmation()
        .confirm(&auth, &input.password)
        .await
        .map_err(|error| fortify_field_error(error, "password"))?;
    fortify
        .two_factor()
        .enable(&two_factor)
        .await
        .map_err(|error| fortify_field_error(error, "password"))?;
    let pending = fortify.two_factor().pending(&two_factor)?;
    let enrollment = pending.map(|setup| {
        serde_json::json!({
            "otpauthUri": setup.otpauth_url(),
            "secret": setup.secret(),
        })
    });
    Ok(settings_page(&user, "security", enrollment).await)
}

#[laravel::input]
#[validate(authenticated)]
pub struct TwoFactorCodeForm {
    #[validate(required, max_length(64))]
    pub code: Password,
}

pub async fn two_factor_confirm(
    fortify: Inject<Fortify>,
    two_factor: TwoFactor<User>,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<TwoFactorCodeForm>,
) -> laravel::Result<Page> {
    fortify
        .two_factor()
        .confirm(&two_factor, &user, &input.code)
        .await
        .map_err(|error| fortify_field_error(error, "code"))?;
    // Recovery codes exist only after confirmation; show them once.
    let fresh = User::find(user.id).await?.unwrap_or(user);
    let codes = fresh
        .two_factor
        .as_ref()
        .map(|credentials| credentials.recovery_codes().to_vec())
        .unwrap_or_default();
    Ok(settings_page(&fresh, "security", Some(serde_json::json!({ "recoveryCodes": codes }))).await)
}

pub async fn two_factor_disable(
    auth: Auth<User>,
    fortify: Inject<Fortify>,
    two_factor: TwoFactor<User>,
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<ConfirmPasswordForm>,
) -> laravel::Result<Redirect> {
    fortify
        .password_confirmation()
        .confirm(&auth, &input.password)
        .await
        .map_err(|error| fortify_field_error(error, "password"))?;
    fortify
        .two_factor()
        .disable(&two_factor, &user)
        .await
        .map_err(|error| fortify_field_error(error, "password"))?;
    Ok(Redirect::to("/account/settings?tab=security").with("status", "Two-factor authentication is off."))
}

pub async fn two_factor_regenerate(
    auth: Auth<User>,
    fortify: Inject<Fortify>,
    two_factor: TwoFactor<User>,
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<ConfirmPasswordForm>,
) -> laravel::Result<Page> {
    fortify
        .password_confirmation()
        .confirm(&auth, &input.password)
        .await
        .map_err(|error| fortify_field_error(error, "password"))?;
    if !user.has_two_factor() {
        return Ok(settings_page(&user, "security", None).await);
    }
    fortify
        .two_factor()
        .regenerate_recovery_codes(&two_factor)
        .await
        .map_err(|error| fortify_field_error(error, "password"))?;
    let fresh = User::find(user.id).await?.unwrap_or(user);
    let codes = fresh
        .two_factor
        .as_ref()
        .map(|credentials| credentials.recovery_codes().to_vec())
        .unwrap_or_default();
    Ok(settings_page(&fresh, "security", Some(serde_json::json!({ "recoveryCodes": codes }))).await)
}

// ---- Account hubs: Settings / Wallet & perks / Business / Saved ----
// The old single-purpose account pages live on as tabs in these hubs;
// their GET routes redirect here (see `redirect_*` below) and their
// POST endpoints keep the original paths.

#[laravel::query]
pub struct TabQuery {
    pub tab: Option<String>,
}

fn pick_tab(requested: Option<&str>, allowed: &[&str], fallback: &str) -> String {
    match requested {
        Some(tab) if allowed.contains(&tab) => tab.to_string(),
        _ => fallback.to_string(),
    }
}

async fn settings_page(user: &User, tab: &str, enrollment: Option<serde_json::Value>) -> Page {
    let address = default_address(user.id).await;
    let privacy = customers::privacy_props(user).await;
    inertia::render(
        "Account/Settings",
        props! {
            tab => tab.to_string(),
            "account.name" => user.name.clone(),
            "account.email" => user.email.clone(),
            "account.role" => user.role.clone(),
            "account.phone" => user.phone.clone(),
            address,
            twoFactor => two_factor_state(user),
            enrollment,
            deletionRequest => privacy["deletionRequest"].clone(),
        },
    )
}

pub async fn settings(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<TabQuery>,
) -> laravel::Result<Page> {
    let tab = pick_tab(query.tab.as_deref(), &["profile", "security", "privacy"], "profile");
    Ok(settings_page(&user, &tab, None).await)
}

pub(crate) async fn wallet_page(user: &User, tab: &str, checked_card: serde_json::Value) -> Page {
    let loyalty = extensions::loyalty_props(user)
        .await
        .unwrap_or_else(|_| serde_json::json!({ "account": null, "settings": null, "transactions": [] }));
    let gift_cards = extensions::gift_cards_props(user).await;
    let downloads = downloads_props(user).await;
    let bookings = extensions::bookings_props(user).await;
    let subscriptions = extensions::subscriptions_props(user).await;
    let has = |value: &serde_json::Value| value.as_array().is_some_and(|rows| !rows.is_empty());
    // Conditional tabs (Slice 2 pattern): loyalty and gift-card balance
    // checks are always useful; the rest appear only when the customer
    // has that item — or when they deep-linked to the tab, so the old
    // URL still lands on its empty state instead of vanishing.
    let mut visible_tabs = vec!["loyalty".to_string(), "gift-cards".to_string()];
    for (key, rows) in [
        ("downloads", &downloads),
        ("bookings", &bookings),
        ("subscriptions", &subscriptions),
    ] {
        if has(rows) || tab == key {
            visible_tabs.push(key.to_string());
        }
    }
    inertia::render(
        "Account/Wallet",
        props! {
            tab => tab.to_string(),
            visibleTabs => visible_tabs,
            "account.name" => user.name.clone(),
            "account.email" => user.email.clone(),
            "account.role" => user.role.clone(),
            loyaltyAccount => loyalty["account"].clone(),
            loyaltySettings => loyalty["settings"].clone(),
            loyaltyTransactions => loyalty["transactions"].clone(),
            giftCards => gift_cards,
            checkedCard => checked_card,
            downloads,
            bookings,
            subscriptions,
        },
    )
}

pub async fn wallet(Authenticated(user): Authenticated<User>, Query(query): Query<TabQuery>) -> laravel::Result<Page> {
    let tab = pick_tab(
        query.tab.as_deref(),
        &["loyalty", "gift-cards", "downloads", "bookings", "subscriptions"],
        "loyalty",
    );
    Ok(wallet_page(&user, &tab, serde_json::Value::Null).await)
}

pub async fn business(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<TabQuery>,
) -> laravel::Result<Page> {
    let company_data = extensions::company_page_props(&user).await;
    let has_company = !company_data["company"].is_null();
    let mut tab = pick_tab(query.tab.as_deref(), &["team", "quotes", "credit"], "team");
    if tab == "credit" && !has_company {
        tab = "team".to_string();
    }
    let quotes = extensions::quotes_props(&user).await;
    Ok(inertia::render(
        "Account/Business",
        props! {
            tab,
            "account.name" => user.name.clone(),
            "account.email" => user.email.clone(),
            "account.role" => user.role.clone(),
            companyData => company_data,
            quotes => quotes["quotes"].clone(),
            creditAvailableCents => quotes["creditAvailableCents"].clone(),
        },
    ))
}

pub async fn saved(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<TabQuery>,
    request: Request,
) -> laravel::Result<Page> {
    let tab = pick_tab(query.tab.as_deref(), &["wishlist", "compare"], "wishlist");
    let wishlist_items = customers::wishlist_props(&user).await;
    let compare = customers::compare_props(Some(&user), &customers::session_id(&request)).await;
    Ok(inertia::render(
        "Account/Saved",
        props! {
            tab,
            "account.name" => user.name.clone(),
            "account.email" => user.email.clone(),
            "account.role" => user.role.clone(),
            wishlistItems => wishlist_items,
            compareEntries => compare["entries"].clone(),
            attributeRows => compare["attributeRows"].clone(),
        },
    ))
}

// Old account page URLs redirect to their hub tab.
macro_rules! hub_redirect {
    ($name:ident, $target:expr) => {
        pub async fn $name() -> Redirect {
            Redirect::to($target)
        }
    };
}
hub_redirect!(redirect_profile, "/account/settings?tab=profile");
hub_redirect!(redirect_security, "/account/settings?tab=security");
hub_redirect!(redirect_privacy, "/account/settings?tab=privacy");
hub_redirect!(redirect_wishlist, "/account/saved?tab=wishlist");
hub_redirect!(redirect_downloads, "/account/wallet?tab=downloads");
hub_redirect!(redirect_bookings, "/account/wallet?tab=bookings");
hub_redirect!(redirect_subscriptions, "/account/wallet?tab=subscriptions");
hub_redirect!(redirect_gift_cards, "/account/wallet?tab=gift-cards");
hub_redirect!(redirect_loyalty, "/account/wallet?tab=loyalty");
hub_redirect!(redirect_company, "/account/business?tab=team");
hub_redirect!(redirect_quotes, "/account/business?tab=quotes");
