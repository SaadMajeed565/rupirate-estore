//! Admin for the payment-method registry (Phase 2b). Built-in rows
//! (Stripe via rupirate-cashier, bank transfer, cash on delivery, Paddle)
//! can be renamed/reordered/enabled but not deleted; custom offline
//! methods can be added and removed.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::checkout_methods;
use crate::http::handlers::admin::ensure_permission;
use crate::models::{PaymentMethod, User};

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

#[laravel::input]
#[validate(authenticated)]
pub struct PaymentMethodForm {
    #[transform(lowercase)]
    #[validate(required, max_length(100))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(500))]
    pub description: Option<String>,
    #[validate(max_length(2000))]
    pub instructions: Option<String>,
    #[validate(required, one_of(["stripe", "manual", "cod", "paddle"]))]
    pub kind: String,
    #[serde(default)]
    pub is_enabled: bool,
    #[serde(default)]
    pub position: i64,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    checkout_methods::ensure_defaults().await;
    let methods = PaymentMethod::query()
        .order_by(PaymentMethod::position.asc())
        .order_by(PaymentMethod::id.asc())
        .paginate(15)
        .await?
        .with_query_string();
    Ok(inertia::render("Admin/Payments/Index", props! { methods }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(inertia::render("Admin/Payments/Create", props! {}))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<PaymentMethodForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    if !matches!(input.kind.as_str(), "manual" | "cod") {
        invalid!(kind => "Custom payment methods must be offline (manual or cash on delivery).");
    }
    if PaymentMethod::query()
        .filter(PaymentMethod::code.eq(input.code.clone()))
        .exists()
        .await?
    {
        invalid!(code => "A payment method with this code already exists.");
    }
    let _ = create!(PaymentMethod {
        code: input.code,
        title: input.title,
        description: clean(input.description),
        instructions: clean(input.instructions),
        kind: input.kind,
        is_enabled: input.is_enabled,
        position: input.position,
    })
    .await?;
    Ok(Redirect::to("/admin/payments").with("status", "Payment method created."))
}

pub async fn edit(Authenticated(user): Authenticated<User>, method: PaymentMethod) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(inertia::render("Admin/Payments/Edit", props! { method }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut method: PaymentMethod,
    Valid(input): Valid<PaymentMethodForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    if method.is_builtin() && (input.code != method.code || input.kind != method.kind) {
        invalid!(code => "Built-in payment methods keep their code and kind; rename the title instead.");
    }
    if PaymentMethod::query()
        .filter(PaymentMethod::code.eq(input.code.clone()) & PaymentMethod::id.ne(method.id))
        .exists()
        .await?
    {
        invalid!(code => "A payment method with this code already exists.");
    }
    let code = input.code;
    let title = input.title;
    let description = clean(input.description);
    let instructions = clean(input.instructions);
    let kind = input.kind;
    let is_enabled = input.is_enabled;
    let position = input.position;
    let method_id = method.id;
    laravel::model::update!(method {
        code,
        title,
        description,
        instructions,
        kind,
        is_enabled,
        position
    })
    .await?;
    Ok(Redirect::to(format!("/admin/payments/{method_id}/edit")).with("status", "Payment method updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, method: PaymentMethod) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    if method.is_builtin() {
        return Ok(Redirect::to("/admin/payments").with(
            "status",
            "Built-in payment methods cannot be deleted; disable it instead.",
        ));
    }
    method.delete().await?;
    Ok(Redirect::to("/admin/payments").with("status", "Payment method deleted."))
}
