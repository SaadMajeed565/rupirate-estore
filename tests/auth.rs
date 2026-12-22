use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn registration_rejects_duplicate_email_with_validation_error(app: Application) {
    app.post("/register")
        .json(json!({
            "name": "First Customer",
            "email": "duplicate@example.com",
            "password": "password123",
            "password_confirmation": "password123"
        }))
        .await
        .assert_redirect();

    // Case-insensitive: the form lowercases before the unique check.
    app.post("/register")
        .json(json!({
            "name": "Second Customer",
            "email": "DUPLICATE@example.com",
            "password": "password123",
            "password_confirmation": "password123"
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);
}

#[laravel::test]
async fn registration_requires_valid_confirmed_password(app: Application) {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Short Password"),
            ("email", "short@example.com"),
            ("password", "short"),
            ("password_confirmation", "short"),
        ])
        .await
        .assert_redirect_back()
        .assert_invalid(&["password"]);

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Mismatch"),
            ("email", "mismatch@example.com"),
            ("password", "password123"),
            ("password_confirmation", "password124"),
        ])
        .await
        .assert_redirect_back()
        .assert_invalid(&["password"]);

    assert_eq!(
        User::query()
            .filter(
                User::email.eq("short@example.com".to_string()) | User::email.eq("mismatch@example.com".to_string())
            )
            .count()
            .await
            .unwrap(),
        0
    );

    app.post("/register")
        .form([
            ("name", "Valid Customer"),
            ("email", "valid@example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await
        .assert_redirect_contains("/account");
}

#[laravel::test]
async fn login_rejects_bad_credentials_with_form_error_and_signs_in(app: Application) {
    let user = User::factory().create().await.unwrap();

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.post("/login")
        .from("/login")
        .form([("email", "missing@example.com"), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_contains("/account");
}

#[laravel::test]
async fn forgot_password_emails_link_and_reset_changes_password(app: Application) {
    let fake = mail::fake();
    let user = User::factory().create().await.unwrap();

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has("status", "If that email has an account, we've sent it a reset link.");

    fake.assert_queued_to::<ResetPasswordEmail>(&user);
    let emails = fake.queued::<ResetPasswordEmail>();
    let email = emails.first().expect("reset email was queued");
    let token = email.mailable().token.clone();
    assert!(email.mailable().url.contains("/reset-password/"));

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_ok();

    let reset_page = format!("/reset-password/{token}?email={}", user.email);

    // Weak or mismatched new password is rejected before the token is spent.
    app.post("/reset-password")
        .from(&reset_page)
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "short"),
            ("password_confirmation", "short"),
        ])
        .await
        .assert_redirect_back()
        .assert_invalid(&["password"]);

    app.post("/reset-password")
        .from(&reset_page)
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_redirect_to("/login")
        .assert_session_has(
            "status",
            "Your password has been reset. Sign in with your new password.",
        );

    // The old password no longer works; the new one does.
    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"]);
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password-123")])
        .await
        .assert_redirect_contains("/account");

    // The token is single-use.
    app.post("/reset-password")
        .from("/login")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "another-password-123"),
            ("password_confirmation", "another-password-123"),
        ])
        .await
        .assert_redirect_back()
        .assert_invalid(&["email"]);
}

#[laravel::test]
async fn reset_password_rejects_invalid_token_and_unknown_email_does_not_reveal_accounts(app: Application) {
    let fake = mail::fake();
    let user = User::factory().create().await.unwrap();

    app.post("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has("status", "If that email has an account, we've sent it a reset link.");
    assert!(fake.queued::<ResetPasswordEmail>().is_empty());

    app.post("/reset-password")
        .from("/login")
        .form([
            ("token", "not-a-real-token"),
            ("email", user.email.as_str()),
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_contains("/account");
}

#[laravel::test]
async fn account_password_change_requires_current_password_and_confirmation(app: Application) {
    let user = User::factory().create().await.unwrap();

    app.post("/account/password")
        .acting_as(&user)
        .from("/account/profile")
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    app.post("/account/password")
        .acting_as(&user)
        .from("/account/profile")
        .form([
            ("current_password", "password"),
            ("password", "new-password-123"),
            ("password_confirmation", "different-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    app.post("/account/password")
        .acting_as(&user)
        .from("/account/profile")
        .form([
            ("current_password", "password"),
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_redirect_to("/account/settings?tab=profile")
        .assert_session_has("status", "Password updated.");

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"]);
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password-123")])
        .await
        .assert_redirect_contains("/account");
}
