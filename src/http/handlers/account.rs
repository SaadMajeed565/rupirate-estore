use laravel::auth::{Auth, Authenticated};
use laravel::container::Inject;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Valid, ValidRequest, invalid};

use crate::models::{Address, DownloadEntitlement, Invoice, Order, OrderItem, User};
use crate::sales::{self, ItemQuantity};
use rupirate::fortify::{Fortify, FortifyError, StoredTwoFactor};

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
        FortifyError::PasswordConfirmationRequired => "Please confirm your password to continue.".to_string(),
        FortifyError::InvalidTwoFactorCode => {
            "That code is invalid. Check your authenticator app and try again.".to_string()
        }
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
    let orders = Order::query()
        .filter(Order::user_id.eq(Some(user.id)) | Order::customer_email.eq(user.email.clone()))
        .order_by(Order::created_at.desc())
        .limit(5)
        .get()
        .await
        .unwrap_or_default();
    let order_count = orders.len();
    Ok(inertia::render(
        "Account/Dashboard",
        props! {
            "account.name" => user.name.clone(),
            "account.email" => user.email.clone(),
            "account.role" => user.role.clone(),
            orders,
            "stats.orderCount" => order_count,
        },
    ))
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

pub async fn profile(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let address = default_address(user.id).await;
    Ok(inertia::render(
        "Account/Profile",
        props! {
            "account.name" => user.name.clone(),
            "account.email" => user.email.clone(),
            "account.role" => user.role.clone(),
            "account.phone" => user.phone,
            address,
        },
    ))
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

    Ok(Redirect::to("/account/profile").with("status", "Profile updated."))
}

pub async fn update_password(auth: Auth<User>, Valid(input): Valid<PasswordForm>) -> laravel::Result<Redirect> {
    auth.update_password(&input.password).await?;
    Ok(Redirect::to("/account/profile").with("status", "Password updated."))
}

pub async fn addresses() -> Redirect {
    Redirect::to("/account/profile")
}

pub async fn downloads(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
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
    Ok(inertia::render(
        "Account/Downloads",
        props! {
            "account.name" => user.name.clone(),
            "account.email" => user.email.clone(),
            "account.role" => user.role.clone(),
            downloads,
        },
    ))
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
        return Ok(Redirect::to("/account/downloads").with("status", "This download has reached its limit."));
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

// ---- Security: two-factor authentication (rupirate-fortify) ----

fn two_factor_state(user: &User) -> serde_json::Value {
    let stored = user
        .two_factor
        .as_deref()
        .and_then(|json| StoredTwoFactor::from_json(json).ok());
    serde_json::json!({
        "enrolled": stored.is_some(),
        "confirmed": stored.as_ref().map(|stored| stored.confirmed).unwrap_or(false),
        "hasPassword": user.password.is_some(),
        "provider": user.provider.as_ref().map(|provider| provider.to_string()),
    })
}

fn security_page(user: &User, enrollment: Option<serde_json::Value>) -> Page {
    inertia::render(
        "Account/Security",
        props! {
            "account.name" => user.name.clone(),
            "account.email" => user.email.clone(),
            "account.role" => user.role.clone(),
            twoFactor => two_factor_state(user),
            enrollment,
        },
    )
}

pub async fn security(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(security_page(&user, None))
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
    session: Session,
    Authenticated(mut user): Authenticated<User>,
    input: ValidRequest<ConfirmPasswordForm>,
) -> laravel::Result<Page> {
    if user.password.is_none() {
        return Ok(security_page(&user, None));
    }
    fortify
        .password_confirmation()
        .confirm(&auth, &session, &input.password)
        .await
        .map_err(|error| fortify_field_error(error, "password"))?;
    let enrollment = fortify
        .two_factor()
        .begin(&user.email)
        .map_err(|error| fortify_field_error(error, "password"))?;
    let two_factor = Some(enrollment.stored.to_json()?);
    update!(user { two_factor }).await?;
    Ok(security_page(
        &user,
        Some(serde_json::json!({
            "otpauthUri": enrollment.otpauth_uri,
            "recoveryCodes": enrollment.recovery_codes,
        })),
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct TwoFactorCodeForm {
    #[validate(required, max_length(64))]
    pub code: String,
}

pub async fn two_factor_confirm(
    fortify: Inject<Fortify>,
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<TwoFactorCodeForm>,
) -> laravel::Result<Redirect> {
    let Some(stored_json) = user.two_factor.clone() else {
        invalid!(code => "Start two-factor setup first.");
    };
    let stored = StoredTwoFactor::from_json(&stored_json)?;
    let confirmed = fortify
        .two_factor()
        .confirm(&user, &stored, input.code.trim())
        .await
        .map_err(|error| fortify_field_error(error, "code"))?;
    let two_factor = Some(confirmed.to_json()?);
    update!(user { two_factor }).await?;
    Ok(Redirect::to("/account/security").with("status", "Two-factor authentication is on."))
}

pub async fn two_factor_disable(
    auth: Auth<User>,
    fortify: Inject<Fortify>,
    session: Session,
    Authenticated(mut user): Authenticated<User>,
    input: ValidRequest<ConfirmPasswordForm>,
) -> laravel::Result<Redirect> {
    fortify
        .password_confirmation()
        .confirm(&auth, &session, &input.password)
        .await
        .map_err(|error| fortify_field_error(error, "password"))?;
    update!(user {
        two_factor: None::<String>
    })
    .await?;
    fortify.two_factor().disabled(&user).await;
    Ok(Redirect::to("/account/security").with("status", "Two-factor authentication is off."))
}

pub async fn two_factor_regenerate(
    auth: Auth<User>,
    fortify: Inject<Fortify>,
    session: Session,
    Authenticated(mut user): Authenticated<User>,
    input: ValidRequest<ConfirmPasswordForm>,
) -> laravel::Result<Page> {
    fortify
        .password_confirmation()
        .confirm(&auth, &session, &input.password)
        .await
        .map_err(|error| fortify_field_error(error, "password"))?;
    let Some(stored_json) = user.two_factor.clone() else {
        return Ok(security_page(&user, None));
    };
    let stored = StoredTwoFactor::from_json(&stored_json)?;
    let (codes, updated) = fortify
        .two_factor()
        .regenerate_recovery_codes(&stored)
        .map_err(|error| fortify_field_error(error.into_laravel_error(), "password"))?;
    let two_factor = Some(updated.to_json()?);
    update!(user { two_factor }).await?;
    Ok(security_page(
        &user,
        Some(serde_json::json!({ "recoveryCodes": codes })),
    ))
}
