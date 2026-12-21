use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::{account, home};
use crate::models::{PasswordResetToken, User};
use rupirate_suspicious_login::{LoginContext, LoginOptions, SuspiciousLoginConfig, SuspiciousLoginMonitor};

#[laravel::input]
#[validate(anyone)]
pub struct LoginForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct RegisterForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn login(auth: Auth<User>, form: laravel::validation::ValidRequest<LoginForm>) -> laravel::Result<Redirect> {
    let request = form.request();
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .await?;

    // Record login for suspicious-login monitoring (non-blocking).
    if let Some(user) = auth.user().await.ok().flatten() {
        let monitor = SuspiciousLoginMonitor::new(&SuspiciousLoginConfig::default());
        let ctx = LoginContext::from_request(request);
        let _ = monitor
            .record_success(&user.id.to_string(), &ctx, LoginOptions::new())
            .await;
    }

    Ok(Redirect::intended(account::show, ()))
}

pub async fn show_register() -> Page {
    inertia::render("Auth/Register", props! {})
}

pub async fn register(auth: Auth<User>, form: Valid<RegisterForm>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: form.name.clone(),
        email: form.email.clone(),
        password: form.password.clone(),
        phone: None::<String>,
    })
    .await?;

    auth.login(&user).await?;

    Ok(redirect!(account::show))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(redirect!(home::show))
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPasswordForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPasswordForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub token: String,
    #[validate(required)]
    pub password: Password,
}

pub async fn show_forgot_password() -> Page {
    inertia::render("Auth/ForgotPassword", props! {})
}

pub async fn forgot_password(form: laravel::validation::ValidRequest<ForgotPasswordForm>) -> laravel::Result<Redirect> {
    let request = form.request();
    let email = form.email.clone();
    let token = format!(
        "{:x}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    );
    // remove old tokens for email
    let old = PasswordResetToken::query()
        .filter(PasswordResetToken::email.eq(email.clone()))
        .get()
        .await
        .unwrap_or_default();
    for t in old {
        let _ = t.delete().await;
    }
    let _ = create!(PasswordResetToken {
        email: email.clone(),
        token: token.clone(),
        created_at: Some(laravel::now()),
    })
    .await?;

    // In local/dev we surface the link via flash (email delivery depends on mail config).
    let session = request.session()?;
    session.flash(
        "status",
        format!("Password reset link: /reset-password?token={}&email={}", token, email),
    );
    Ok(Redirect::to("/forgot-password"))
}

pub async fn show_reset_password(request: Request) -> Page {
    let url = request.url();
    let token = url
        .split("token=")
        .nth(1)
        .unwrap_or_default()
        .split('&')
        .next()
        .unwrap_or_default()
        .to_string();
    let email = url
        .split("email=")
        .nth(1)
        .unwrap_or_default()
        .split('&')
        .next()
        .unwrap_or_default()
        .to_string();
    inertia::render("Auth/ResetPassword", props! { token => token, email => email })
}

pub async fn reset_password(form: laravel::validation::ValidRequest<ResetPasswordForm>) -> laravel::Result<Redirect> {
    let request = form.request();
    let record = PasswordResetToken::query()
        .filter(PasswordResetToken::email.eq(form.email.clone()) & PasswordResetToken::token.eq(form.token.clone()))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .next();

    let Some(record) = record else {
        let session = request.session()?;
        session.flash("status", "Invalid or expired reset token.");
        return Ok(Redirect::to("/forgot-password"));
    };

    let user = User::query()
        .filter(User::email.eq(form.email.clone()))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .next();
    let Some(mut user) = user else {
        let session = request.session()?;
        session.flash("status", "No account found for that email.");
        return Ok(Redirect::to("/forgot-password"));
    };

    let password = form.password.clone();
    update!(user { password: password }).await?;
    let _ = record.delete().await;

    let session = request.session()?;
    session.flash("status", "Password reset. You can now sign in.");
    Ok(Redirect::to("/login"))
}
