use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::models::{Address, Order, OrderItem, User};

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
#[validate(anyone)]
pub struct PasswordForm {
    #[validate(required)]
    pub password: Password,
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
            "account.name" => user.name,
            "account.email" => user.email,
            "account.role" => user.role,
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
            "account.name" => user.name,
            "account.email" => user.email,
            "account.role" => user.role,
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
    Ok(inertia::render(
        "Account/Orders/Show",
        props! {
            "account.name" => user.name,
            "account.email" => user.email,
            "account.role" => user.role,
            order,
            items,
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
            "account.name" => user.name,
            "account.email" => user.email,
            "account.role" => user.role,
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

pub async fn update_password(
    Authenticated(mut user): Authenticated<User>,
    input: ValidRequest<PasswordForm>,
) -> laravel::Result<Redirect> {
    let password = input.password.clone();
    update!(user { password: password }).await?;
    Ok(Redirect::to("/account/profile").with("status", "Password updated."))
}

pub async fn addresses() -> Redirect {
    Redirect::to("/account/profile")
}
