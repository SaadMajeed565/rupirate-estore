use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::container::Inject;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::{account, home};
use crate::models::{PasswordResetToken, User};
use rupirate::fortify::{Fortify, LoginOutcome, StoredTwoFactor};
use rupirate::socialite::Socialite;
use rupirate::suspicious_login::{LoginContext, LoginOptions, SuspiciousLoginConfig, SuspiciousLoginMonitor};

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

/// Providers with credentials configured, for "continue with" buttons.
/// Unconfigured providers stay hidden (their redirect would 404).
pub fn configured_social_providers() -> Vec<String> {
    let config = laravel::config();
    let social = config.section::<laravel::config::social::Social>();
    Socialite::drivers()
        .iter()
        .filter(|name| social.client(name).is_some())
        .map(|name| name.to_string())
        .collect()
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render(
        "Auth/Login",
        props! { socialProviders => configured_social_providers() },
    )
}

pub async fn login(
    auth: Auth<User>,
    fortify: Inject<Fortify>,
    session: Session,
    form: laravel::validation::ValidRequest<LoginForm>,
) -> laravel::Result<Redirect> {
    let request = form.request();
    let ip = request.ip().to_string();
    let outcome = fortify
        .authentication()
        .attempt(
            &auth,
            &session,
            &form.email,
            &form.password,
            &ip,
            form.remember,
            |user: &User| {
                let stored = user.two_factor.clone();
                async move {
                    match stored {
                        Some(json) => StoredTwoFactor::from_json(&json).map(Some),
                        None => Ok(None),
                    }
                }
            },
        )
        .await?;

    match outcome {
        LoginOutcome::TwoFactorRequired { .. } => Ok(Redirect::to("/two-factor-challenge")),
        LoginOutcome::Authenticated(user) => {
            let monitor = SuspiciousLoginMonitor::new(&SuspiciousLoginConfig::default());
            let ctx = LoginContext::from_request(request);
            let _ = monitor
                .record_success(&user.id.to_string(), &ctx, LoginOptions::new())
                .await;
            Ok(Redirect::intended(account::show, ()))
        }
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct TwoFactorChallengeForm {
    #[validate(required, max_length(64))]
    pub code: String,
}

pub async fn show_two_factor_challenge(fortify: Inject<Fortify>, session: Session) -> laravel::Result<Page> {
    if fortify.authentication().pending(&session).is_none() {
        return Ok(inertia::render(
            "Auth/Login",
            props! { socialProviders => configured_social_providers() },
        ));
    }
    Ok(inertia::render("Auth/TwoFactorChallenge", props! {}))
}

pub async fn two_factor_challenge(
    auth: Auth<User>,
    fortify: Inject<Fortify>,
    session: Session,
    form: laravel::validation::ValidRequest<TwoFactorChallengeForm>,
) -> laravel::Result<Redirect> {
    let request = form.request();
    let Some(pending) = fortify.authentication().pending(&session) else {
        return Ok(Redirect::to("/login").with("status", "Sign in again to continue."));
    };
    let user_id: i64 = pending
        .user_id
        .as_i64()
        .or_else(|| pending.user_id.as_str().and_then(|value| value.parse().ok()))
        .unwrap_or_default();
    let Some(mut user) = User::find(user_id).await? else {
        return Ok(Redirect::to("/login").with("status", "Sign in again to continue."));
    };
    let Some(stored_json) = user.two_factor.clone() else {
        return Ok(Redirect::to("/login").with("status", "Sign in again to continue."));
    };
    let stored = StoredTwoFactor::from_json(&stored_json)?;
    let updated = fortify
        .authentication()
        .complete_two_factor(&auth, &session, &user, &stored, form.code.trim())
        .await?;
    // Persist the spent recovery code / replay counter before responding;
    // if that fails, log back out rather than leave it spendable.
    let persisted = updated.to_json().map(Some);
    match persisted {
        Ok(two_factor) => {
            if update!(user { two_factor }).await.is_err() {
                let _ = auth.logout().await;
                return Ok(Redirect::to("/login").with("status", "We could not complete sign-in. Please try again."));
            }
        }
        Err(_) => {
            let _ = auth.logout().await;
            return Ok(Redirect::to("/login").with("status", "We could not complete sign-in. Please try again."));
        }
    }

    let monitor = SuspiciousLoginMonitor::new(&SuspiciousLoginConfig::default());
    let ctx = LoginContext::from_request(request);
    let _ = monitor
        .record_success(&user.id.to_string(), &ctx, LoginOptions::new())
        .await;
    Ok(Redirect::intended(account::show, ()))
}

pub async fn social_redirect(
    Params(provider): Params<Provider>,
    socialite: Inject<Socialite>,
) -> laravel::Result<Redirect> {
    socialite.redirect(provider)
}

pub async fn social_callback(
    Params(provider): Params<Provider>,
    auth: Auth<User>,
    socialite: Inject<Socialite>,
) -> laravel::Result<Redirect> {
    let profile = match socialite.user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => {
            return Ok(Redirect::to("/login").with("status", "Social sign-in was cancelled."));
        }
        Err(error) => return Err(error.into()),
    };

    let Some(user) = find_or_create_social_user(&profile).await? else {
        return Ok(Redirect::to("/login").with("status", "We couldn't confirm your email address with that provider."));
    };

    auth.login(&user).remember(true).await?;
    Ok(Redirect::intended(account::show, ()))
}

async fn find_or_create_social_user(profile: &social::User) -> laravel::Result<Option<User>> {
    let linked = User::query()
        .filter(User::provider.eq(Some(profile.provider.clone())) & User::provider_id.eq(Some(profile.id.clone())))
        .first()
        .await?;
    if linked.is_some() {
        return Ok(linked);
    }

    let Some(email) = profile.verified_email().map(str::to_lowercase) else {
        return Ok(None);
    };

    if let Some(mut user) = User::query().filter(User::email.eq(email.clone())).first().await? {
        if user.anonymized_at.is_some() {
            return Ok(None);
        }
        if user.email_verified_at.is_none() {
            // The address was never verified here; clear any password an
            // impostor may have set before linking (framework guidance).
            update!(user {
                password: None::<laravel::hash::PasswordHash>,
                email_verified_at: Some(laravel::now().timestamp())
            })
            .await?;
        }
        if user.provider.is_none() {
            let provider = Some(profile.provider.clone());
            let provider_id = Some(profile.id.clone());
            update!(user { provider, provider_id }).await?;
        }
        return Ok(Some(user));
    }

    let user = create!(User {
        name: profile.name.clone().unwrap_or_else(|| email.clone()),
        email,
        email_verified_at: Some(laravel::now().timestamp()),
        phone: None::<String>,
        provider: Some(profile.provider.clone()),
        provider_id: Some(profile.id.clone()),
    })
    .await?;
    crate::webhooks::dispatch_event("customer.created", crate::webhooks::customer_payload(&user)).await;
    Ok(Some(user))
}

pub async fn show_register() -> Page {
    inertia::render(
        "Auth/Register",
        props! { socialProviders => configured_social_providers() },
    )
}

pub async fn register(auth: Auth<User>, form: Valid<RegisterForm>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: form.name.clone(),
        email: form.email.clone(),
        password: form.password.clone(),
        phone: None::<String>,
    })
    .await?;

    crate::webhooks::dispatch_event("customer.created", crate::webhooks::customer_payload(&user)).await;
    auth.login(&user).await?;

    Ok(redirect!(account::show))
}

pub async fn logout(auth: Auth<User>, fortify: Inject<Fortify>, session: Session) -> laravel::Result<Redirect> {
    fortify.authentication().logout(&auth, &session).await?;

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
    update!(user { password }).await?;
    let _ = record.delete().await;

    let session = request.session()?;
    session.flash("status", "Password reset. You can now sign in.");
    Ok(Redirect::to("/login"))
}
