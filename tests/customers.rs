use app::models::{
    AccountDeletionRequest, Address, CartItem, CompareItem, CookieConsent, CustomerGroup, GroupPrice, Order, OrderItem,
    Product, ProductAttribute, ProductReview, User, WishlistItem,
};
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn make_user(role: &str) -> User {
    let user = User::factory().create().await.unwrap();
    User::query()
        .filter(User::id.eq(user.id))
        .update()
        .role(role.to_string())
        .await
        .unwrap();
    User::find(user.id).await.unwrap().unwrap()
}

async fn make_product(slug: &str, price_cents: i64, stock: i64) -> Product {
    create!(Product {
        category_id: 1_i64,
        brand_id: None::<i64>,
        name: format!("Product {slug}"),
        slug: slug.to_string(),
        description: Some("Test".to_string()),
        price_cents,
        compare_at_price_cents: None::<i64>,
        stock,
        sku: None::<String>,
        image_url: None::<String>,
        is_featured: false,
        is_active: true,
    })
    .await
    .unwrap()
}

async fn seed_category() {
    let _ = create!(app::models::Category {
        parent_id: None::<i64>,
        name: "Cat".to_string(),
        slug: "cat".to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap();
}

#[laravel::test]
async fn group_pricing_applies_in_cart_and_checkout_with_snapshot(app: Application) {
    seed_category().await;
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let product = make_product("group-widget", 10_000, 10).await;
    let fixed = make_product("group-fixed", 5_000, 10).await;

    // Default group: 10% off for guests/unassigned.
    app.post("/admin/customer-groups")
        .acting_as(&admin)
        .json(json!({
            "name": "General", "code": "general", "is_default": true, "position": 0,
            "prices": [{ "product_id": product.id, "kind": "percent", "percent_off": 10, "price_cents": 0 }]
        }))
        .await
        .assert_redirect_to("/admin/customer-groups");

    // Wholesale: 20% off one product, fixed price on another.
    app.post("/admin/customer-groups")
        .acting_as(&admin)
        .json(json!({
            "name": "Wholesale", "code": "wholesale", "is_default": false, "position": 1,
            "prices": [
                { "product_id": product.id, "kind": "percent", "percent_off": 20, "price_cents": 0 },
                { "product_id": fixed.id, "kind": "fixed", "percent_off": 0, "price_cents": 3_999 }
            ]
        }))
        .await
        .assert_redirect_to("/admin/customer-groups");
    let wholesale = CustomerGroup::query()
        .filter(CustomerGroup::code.eq("wholesale"))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        GroupPrice::query()
            .filter(GroupPrice::customer_group_id.eq(wholesale.id))
            .count()
            .await
            .unwrap(),
        2
    );

    // Assign the customer.
    app.post(format!("/admin/customers/{}", customer.id))
        .acting_as(&admin)
        .json(json!({ "role": "customer", "customer_group_id": wholesale.id }))
        .await
        .assert_redirect_contains("/admin/customers/");
    let customer = User::find(customer.id).await.unwrap().unwrap();
    assert_eq!(customer.customer_group_id, Some(wholesale.id));

    // Guest cart uses the default group price (9_000).
    let guest_add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let guest_line = CartItem::query().first().await.unwrap().unwrap();
    assert_eq!(guest_line.unit_price_cents, 9_000);
    let _ = guest_add;

    // Wholesale customer cart uses group prices.
    let add = app
        .post("/cart")
        .acting_as(&customer)
        .form([("product_id", product.id.to_string()), ("quantity", "2".to_string())])
        .await;
    let add_fixed = app
        .post("/cart")
        .acting_as(&customer)
        .with_cookies_from(&add)
        .form([("product_id", fixed.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let lines = CartItem::query()
        .filter(CartItem::product_id.eq(product.id))
        .get()
        .await
        .unwrap();
    assert!(
        lines
            .iter()
            .any(|line| line.unit_price_cents == 8_000 && line.quantity == 2)
    );
    let fixed_line = CartItem::query()
        .filter(CartItem::product_id.eq(fixed.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(fixed_line.unit_price_cents, 3_999);

    let checkout = app
        .post("/checkout")
        .acting_as(&customer)
        .with_cookies_from(&add_fixed)
        .form([
            ("name", "Wholesale Buyer"),
            ("email", customer.email.as_str()),
            ("use_saved_address", "0"),
            ("line1", "1 Main St"),
            ("city", "Austin"),
            ("postal_code", "78701"),
            ("country", "US"),
        ])
        .await;
    checkout.assert_redirect_contains("/checkout/thanks?order=RS-");

    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.customer_group_code.as_deref(), Some("wholesale"));
    assert_eq!(order.subtotal_cents, 8_000 * 2 + 3_999);
    let item = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id) & OrderItem::product_id.eq(Some(product.id)))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(item.unit_price_cents, 8_000);
    assert_eq!(item.original_unit_price_cents, Some(10_000));
}

#[laravel::test]
async fn non_admins_cannot_manage_groups_reviews_or_deletions(app: Application) {
    let customer = make_user("customer").await;
    app.get("/admin/customer-groups")
        .acting_as(&customer)
        .await
        .assert_forbidden();
    app.get("/admin/reviews").acting_as(&customer).await.assert_forbidden();
    app.get("/admin/deletion-requests")
        .acting_as(&customer)
        .await
        .assert_forbidden();
    app.post("/admin/customer-groups")
        .acting_as(&customer)
        .json(json!({ "name": "Nope", "code": "nope", "prices": [] }))
        .await
        .assert_forbidden();
    assert_eq!(CustomerGroup::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn wishlist_and_compare_flows(app: Application) {
    seed_category().await;
    let customer = make_user("customer").await;
    let other = make_user("customer").await;
    let product = make_product("wish-widget", 2_500, 5).await;
    let second = make_product("wish-second", 3_000, 5).await;
    let _ = create!(ProductAttribute {
        product_id: product.id,
        name: "Material".to_string(),
        value: "Steel".to_string(),
        position: 0_i64,
    })
    .await
    .unwrap();

    // Guests cannot wishlist.
    app.post("/wishlist")
        .form([("product_id", product.id.to_string())])
        .await
        .assert_redirect_contains("/login");

    app.post("/wishlist")
        .acting_as(&customer)
        .json(json!({ "product_id": product.id }))
        .await;
    // Duplicate add does not duplicate.
    app.post("/wishlist")
        .acting_as(&customer)
        .json(json!({ "product_id": product.id }))
        .await;
    assert_eq!(WishlistItem::query().count().await.unwrap(), 1);
    let item = WishlistItem::query().first().await.unwrap().unwrap();

    // Another customer cannot remove it.
    app.delete(format!("/wishlist/{}", item.id))
        .acting_as(&other)
        .await
        .assert_not_found();
    assert_eq!(WishlistItem::query().count().await.unwrap(), 1);

    app.get("/account/wishlist")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/account/saved?tab=wishlist");
    app.get("/account/saved?tab=wishlist")
        .acting_as(&customer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Account/Saved");

    // Move to cart removes the wishlist row and adds a cart line.
    app.post(format!("/wishlist/{}/move-to-cart", item.id))
        .acting_as(&customer)
        .await
        .assert_redirect_to("/cart");
    assert_eq!(WishlistItem::query().count().await.unwrap(), 0);
    assert_eq!(CartItem::query().count().await.unwrap(), 1);

    // Guest compare by session, deduped, with attribute page.
    let first = app.post("/compare").json(json!({ "product_id": product.id })).await;
    let dup = app
        .post("/compare")
        .with_cookies_from(&first)
        .json(json!({ "product_id": product.id }))
        .await;
    let added = app
        .post("/compare")
        .with_cookies_from(&dup)
        .json(json!({ "product_id": second.id }))
        .await;
    assert_eq!(CompareItem::query().count().await.unwrap(), 2);
    app.get("/compare").with_cookies_from(&added).await.assert_ok();

    let compare_item = CompareItem::query().first().await.unwrap().unwrap();
    // A different session cannot remove it.
    app.delete(format!("/compare/{}", compare_item.id))
        .await
        .assert_not_found();
    app.delete(format!("/compare/{}", compare_item.id))
        .with_cookies_from(&added)
        .await;
    assert_eq!(CompareItem::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn reviews_are_moderated_with_verified_purchase_and_helpful_votes(app: Application) {
    seed_category().await;
    let admin = make_user("admin").await;
    let buyer = make_user("customer").await;
    let stranger = make_user("customer").await;
    let product = make_product("review-widget", 4_000, 5).await;

    let order = create!(Order {
        number: "RS-TEST-1".to_string(),
        user_id: Some(buyer.id),
        customer_name: buyer.name.clone(),
        customer_email: buyer.email.clone(),
        status: "completed".to_string(),
        payment_status: "paid".to_string(),
        subtotal_cents: 4_000_i64,
        total_cents: 4_000_i64,
        shipping_address: Some("1 Main St".to_string()),
        stripe_checkout_session_id: None::<String>,
        stripe_payment_intent_id: None::<String>,
        coupon_code: None::<String>,
        paid_at: None,
        confirmation_sent_at: None,
        notes: None::<String>,
    })
    .await
    .unwrap();
    let _ = create!(OrderItem {
        order_id: order.id,
        product_id: Some(product.id),
        variant_id: None::<i64>,
        product_name: product.name.clone(),
        variant_name: None::<String>,
        sku: None::<String>,
        unit_price_cents: 4_000_i64,
        quantity: 1_i64,
        line_total_cents: 4_000_i64,
    })
    .await
    .unwrap();

    // Guest cannot review.
    app.post(format!("/products/{}/reviews", product.slug))
        .form([("rating", "5"), ("body", "Great")])
        .await
        .assert_redirect_contains("/login");

    app.post(format!("/products/{}/reviews", product.slug))
        .acting_as(&buyer)
        .json(json!({ "rating": 5, "title": "Loved it", "body": "Works well." }))
        .await;
    app.post(format!("/products/{}/reviews", product.slug))
        .acting_as(&stranger)
        .json(json!({ "rating": 1, "body": "Spammy." }))
        .await;

    let reviews = ProductReview::query()
        .order_by(ProductReview::id.asc())
        .get()
        .await
        .unwrap();
    assert_eq!(reviews.len(), 2);
    assert_eq!(reviews[0].status, "pending");
    assert!(reviews[0].is_verified_purchase);
    assert!(!reviews[1].is_verified_purchase);

    // Pending reviews do not count toward the average.
    let summaries = app::pricing::rating_summaries(&[product.id]).await;
    assert!(!summaries.contains_key(&product.id));

    // Helpful votes only on approved reviews.
    app.post(format!("/reviews/{}/helpful", reviews[0].id))
        .await
        .assert_not_found();

    app.post(format!("/admin/reviews/{}", reviews[0].id))
        .acting_as(&admin)
        .json(json!({ "status": "approved" }))
        .await;
    app.post(format!("/admin/reviews/{}", reviews[1].id))
        .acting_as(&admin)
        .json(json!({ "status": "rejected" }))
        .await;

    let summaries = app::pricing::rating_summaries(&[product.id]).await;
    let summary = summaries.get(&product.id).unwrap();
    assert_eq!(summary.1, 1);
    assert_eq!(summary.0, 50);

    // One helpful vote per session.
    let vote = app.post(format!("/reviews/{}/helpful", reviews[0].id)).await;
    app.post(format!("/reviews/{}/helpful", reviews[0].id))
        .with_cookies_from(&vote)
        .await;
    let review = ProductReview::find(reviews[0].id).await.unwrap().unwrap();
    assert_eq!(review.helpful_count, 1);

    app.get("/admin/reviews?status=approved")
        .acting_as(&admin)
        .await
        .assert_ok();
}

#[laravel::test]
async fn address_book_defaults_and_checkout_selection(app: Application) {
    seed_category().await;
    let customer = make_user("customer").await;
    let other = make_user("customer").await;
    let product = make_product("address-widget", 1_500, 5).await;

    let home = json!({
        "label": "Home", "name": "Buyer One", "line1": "1 Home St", "city": "Austin",
        "state": "TX", "postal_code": "78701", "country": "US"
    });
    app.post("/account/addresses").acting_as(&customer).json(home).await;
    let office = json!({
        "label": "Office", "name": "Buyer One", "line1": "9 Work Ave", "city": "Dallas",
        "state": "TX", "postal_code": "75001", "country": "US", "is_default_billing": true
    });
    app.post("/account/addresses").acting_as(&customer).json(office).await;

    let addresses = Address::query().order_by(Address::id.asc()).get().await.unwrap();
    assert_eq!(addresses.len(), 2);
    assert!(addresses[0].is_default_shipping);
    assert!(!addresses[1].is_default_shipping && addresses[1].is_default_billing);
    // Billing default moved; shipping default stayed.
    let home_row = Address::find(addresses[0].id).await.unwrap().unwrap();
    assert!(home_row.is_default_shipping && !home_row.is_default_billing);

    // Make office the shipping default too.
    app.post(format!("/account/addresses/{}/default", addresses[1].id))
        .acting_as(&customer)
        .json(json!({ "kind": "shipping" }))
        .await;
    assert!(
        Address::find(addresses[1].id)
            .await
            .unwrap()
            .unwrap()
            .is_default_shipping
    );
    assert!(
        !Address::find(addresses[0].id)
            .await
            .unwrap()
            .unwrap()
            .is_default_shipping
    );

    // Another customer cannot edit or delete these addresses.
    app.delete(format!("/account/addresses/{}", addresses[0].id))
        .acting_as(&other)
        .await
        .assert_not_found();

    // Checkout with the selected (non-default) address.
    let add = app
        .post("/cart")
        .acting_as(&customer)
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let checkout = app
        .post("/checkout")
        .acting_as(&customer)
        .with_cookies_from(&add)
        .form([
            ("name", "Buyer One"),
            ("email", customer.email.as_str()),
            ("use_saved_address", "1"),
            ("address_id", &addresses[0].id.to_string()),
        ])
        .await;
    checkout.assert_redirect_contains("/checkout/thanks?order=RS-");
    let order = Order::query().first().await.unwrap().unwrap();
    assert!(
        order
            .shipping_address
            .as_deref()
            .unwrap_or_default()
            .contains("1 Home St")
    );

    // Checkout with someone else's address id is refused (no new order).
    let add2 = app
        .post("/cart")
        .acting_as(&other)
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let refused = app
        .post("/checkout")
        .acting_as(&other)
        .with_cookies_from(&add2)
        .form([
            ("name", "Other"),
            ("email", other.email.as_str()),
            ("use_saved_address", "1"),
            ("address_id", &addresses[0].id.to_string()),
        ])
        .await;
    refused.assert_redirect();
    assert_eq!(Order::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn privacy_export_deletion_anonymizes_and_cookie_consent(app: Application) {
    seed_category().await;
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let product = make_product("privacy-widget", 2_000, 5).await;

    let order = create!(Order {
        number: "RS-TEST-2".to_string(),
        user_id: Some(customer.id),
        customer_name: customer.name.clone(),
        customer_email: customer.email.clone(),
        status: "completed".to_string(),
        payment_status: "paid".to_string(),
        subtotal_cents: 2_000_i64,
        total_cents: 2_500_i64,
        shipping_address: Some("1 Private St".to_string()),
        stripe_checkout_session_id: None::<String>,
        stripe_payment_intent_id: None::<String>,
        coupon_code: None::<String>,
        paid_at: None,
        confirmation_sent_at: None,
        notes: Some("Leave at door".to_string()),
    })
    .await
    .unwrap();
    app.post("/account/addresses")
        .acting_as(&customer)
        .json(json!({
            "name": "Buyer", "line1": "1 Private St", "city": "Austin",
            "postal_code": "78701", "country": "US"
        }))
        .await;
    app.post(format!("/products/{}/reviews", product.slug))
        .acting_as(&customer)
        .json(json!({ "rating": 4, "body": "Good." }))
        .await;

    // Export contains the customer's data and no secrets.
    let export = app.get("/account/privacy/export").acting_as(&customer).await;
    export.assert_ok();
    export.assert_see(&customer.email);
    export.assert_see("RS-TEST-2");
    export.assert_see("1 Private St");
    export.assert_dont_see("password");
    export.assert_dont_see("two_factor");

    // Cookie consent records a row and sets the cookie.
    let consent = app
        .post("/cookie-consent")
        .acting_as(&customer)
        .json(json!({ "analytics": true, "marketing": false, "redirect_to": "/account/privacy" }))
        .await;
    consent.assert_redirect_to("/account/privacy");
    let row = CookieConsent::query().first().await.unwrap().unwrap();
    assert!(row.analytics && !row.marketing);
    assert_eq!(row.user_id, Some(customer.id));

    // Deletion request: duplicate pending refused by flow (still one row).
    app.post("/account/privacy/deletion-request")
        .acting_as(&customer)
        .json(json!({ "reason": "No longer needed" }))
        .await;
    app.post("/account/privacy/deletion-request")
        .acting_as(&customer)
        .json(json!({ "reason": "Again" }))
        .await;
    assert_eq!(AccountDeletionRequest::query().count().await.unwrap(), 1);
    let request = AccountDeletionRequest::query().first().await.unwrap().unwrap();

    app.get("/admin/customers?tab=deletion-requests")
        .acting_as(&admin)
        .await
        .assert_ok();
    app.post(format!("/admin/deletion-requests/{}", request.id))
        .acting_as(&admin)
        .json(json!({ "status": "approved" }))
        .await;

    let anonymized = User::find(customer.id).await.unwrap().unwrap();
    assert_eq!(anonymized.name, "Deleted customer");
    assert!(anonymized.email.starts_with("deleted-"));
    assert!(anonymized.password.is_none());
    assert!(anonymized.anonymized_at.is_some());

    let kept_order = Order::find(order.id).await.unwrap().unwrap();
    assert_eq!(kept_order.total_cents, 2_500);
    assert_eq!(kept_order.customer_name, "Deleted customer");
    assert!(kept_order.shipping_address.is_none());
    assert_eq!(
        Address::query()
            .filter(Address::user_id.eq(customer.id))
            .count()
            .await
            .unwrap(),
        0
    );
    let review = ProductReview::query().first().await.unwrap().unwrap();
    assert_eq!(review.author_name, "Anonymous");
    assert!(review.user_id.is_none());
}

#[laravel::test]
async fn social_login_creates_links_and_refuses_unverified(app: Application) {
    // Unconfigured provider redirect 404s (no keys in testing env).
    app.get("/auth/google/redirect").await.assert_not_found();

    let fake = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123")
            .name("Social Buyer")
            .verified_email("social@example.com"),
    );
    let response = app.get("/auth/google/callback").await;
    response.assert_redirect_contains("/account");
    let user = User::query()
        .filter(User::email.eq("social@example.com"))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert!(user.password.is_none());
    assert_eq!(user.provider_id.as_deref(), Some("google-123"));
    app.get("/account").with_cookies_from(&response).await.assert_ok();
    drop(fake);

    // Returning linked user signs in again without a duplicate account.
    let fake = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123")
            .name("Social Buyer")
            .verified_email("social@example.com"),
    );
    app.get("/auth/google/callback")
        .await
        .assert_redirect_contains("/account");
    assert_eq!(
        User::query()
            .filter(User::email.eq("social@example.com"))
            .count()
            .await
            .unwrap(),
        1
    );
    drop(fake);

    // Verified email links to an existing password account.
    let existing = make_user("customer").await;
    let fake = social::fake().with(
        Provider::GITHUB,
        social::User::fake("gh-9")
            .name("Linked")
            .verified_email(existing.email.clone()),
    );
    app.get("/auth/github/callback")
        .await
        .assert_redirect_contains("/account");
    let linked = User::find(existing.id).await.unwrap().unwrap();
    assert_eq!(linked.provider_id.as_deref(), Some("gh-9"));
    drop(fake);

    // Unverified email cannot create or link an account.
    let fake = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-unverified")
            .name("Unverified")
            .unverified_email("unverified@example.com"),
    );
    app.get("/auth/google/callback")
        .await
        .assert_redirect_contains("/login");
    assert_eq!(
        User::query()
            .filter(User::email.eq("unverified@example.com"))
            .count()
            .await
            .unwrap(),
        0
    );
    drop(fake);
}

#[laravel::test]
async fn two_factor_enrollment_challenge_replay_and_recovery(app: Application) {
    use rupirate::fortify::{FortifyConfig, StoredTwoFactor, TotpSecret, TwoFactor};

    let customer = make_user("customer").await;

    // Enroll through the account endpoint (password confirmation required).
    app.post("/account/security/two-factor")
        .acting_as(&customer)
        .json(json!({ "password": "wrong-password" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);
    assert!(User::find(customer.id).await.unwrap().unwrap().two_factor.is_none());

    app.post("/account/security/two-factor")
        .acting_as(&customer)
        .json(json!({ "password": "password" }))
        .await
        .assert_ok();
    let enrolled = User::find(customer.id).await.unwrap().unwrap();
    let stored_json = enrolled.two_factor.clone().unwrap();
    let stored = StoredTwoFactor::from_json(&stored_json).unwrap();
    assert!(!stored.confirmed);

    // Confirm with a code derived from a fresh enrollment we control:
    // replace the stored form with one whose secret we know, then use the
    // real confirm endpoint.
    let two_factor = TwoFactor::new(FortifyConfig::from_env(&laravel::config::Env::from_process()));
    let enrollment = two_factor.begin(&customer.email).unwrap();
    let secret_text = enrollment
        .otpauth_uri
        .split("secret=")
        .nth(1)
        .unwrap()
        .split('&')
        .next()
        .unwrap()
        .to_string();
    let secret = TotpSecret::parse(&secret_text).unwrap();
    User::query()
        .filter(User::id.eq(customer.id))
        .update()
        .two_factor(Some(enrollment.stored.to_json().unwrap()))
        .await
        .unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let code = secret.code_at(now);
    let customer = User::find(customer.id).await.unwrap().unwrap();
    app.post("/account/security/two-factor/confirm")
        .acting_as(&customer)
        .json(json!({ "code": code }))
        .await
        .assert_redirect_contains("/account/settings?tab=security");
    let confirmed = User::find(customer.id).await.unwrap().unwrap();
    assert!(
        StoredTwoFactor::from_json(confirmed.two_factor.as_deref().unwrap())
            .unwrap()
            .confirmed
    );

    // Password login now stops at the challenge; not authenticated yet.
    let login = app
        .post("/login")
        .form([("email", customer.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_contains("/two-factor-challenge");
    app.get("/account")
        .with_cookies_from(&login)
        .await
        .assert_redirect_contains("/login");
    app.get("/two-factor-challenge")
        .with_cookies_from(&login)
        .await
        .assert_ok();

    // Wrong code does not authenticate.
    let wrong = app
        .post("/two-factor-challenge")
        .from("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", "000000")])
        .await;
    wrong.assert_redirect_back_with_errors(&["code"]);
    app.get("/account")
        .with_cookies_from(&wrong)
        .await
        .assert_redirect_contains("/login");

    // Correct code (next counter, since confirm spent the current one).
    let code = secret.code_at(now + 30);
    let done = app
        .post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", code.as_str())])
        .await;
    done.assert_redirect_contains("/account");
    app.get("/account").with_cookies_from(&done).await.assert_ok();

    // Replay: same code again on a fresh login is refused.
    let login2 = app
        .post("/login")
        .form([("email", customer.email.as_str()), ("password", "password")])
        .await;
    login2.assert_redirect_contains("/two-factor-challenge");
    let replay = app
        .post("/two-factor-challenge")
        .with_cookies_from(&login2)
        .form([("code", code.as_str())])
        .await;
    app.get("/account")
        .with_cookies_from(&replay)
        .await
        .assert_redirect_contains("/login");

    // Recovery code works once.
    let recovery = enrollment.recovery_codes[0].clone();
    let recovered = app
        .post("/two-factor-challenge")
        .with_cookies_from(&login2)
        .form([("code", recovery.as_str())])
        .await;
    app.get("/account").with_cookies_from(&recovered).await.assert_ok();

    let login3 = app
        .post("/login")
        .form([("email", customer.email.as_str()), ("password", "password")])
        .await;
    let reused = app
        .post("/two-factor-challenge")
        .with_cookies_from(&login3)
        .form([("code", recovery.as_str())])
        .await;
    app.get("/account")
        .with_cookies_from(&reused)
        .await
        .assert_redirect_contains("/login");
}

#[laravel::test]
async fn account_overview_attention_and_conditional_nav(app: Application) {
    let customer = make_user("customer").await;

    // Retail customer: no company/seller nav entries, no attention cards.
    let response = app.get("/account").acting_as(&customer).await;
    response.assert_ok();
    let inertia = response.assert_inertia();
    inertia.component("Account/Dashboard");
    assert_eq!(inertia.prop("accountNav.company"), Some(&serde_json::json!(false)));
    assert_eq!(inertia.prop("accountNav.sellerStatus"), Some(&serde_json::Value::Null));
    assert_eq!(inertia.prop("attention"), Some(&serde_json::json!([])));

    // An unpaid order surfaces an attention card from real data.
    let _order = create!(Order {
        number: "RS-TEST-1".to_string(),
        user_id: Some(customer.id),
        customer_name: customer.name.clone(),
        customer_email: customer.email.clone(),
        status: "pending".to_string(),
        payment_status: "unpaid".to_string(),
        currency: "USD".to_string(),
        subtotal_cents: 5000_i64,
        total_cents: 5000_i64,
        shipping_address: None::<String>,
        stripe_checkout_session_id: None::<String>,
        stripe_payment_intent_id: None::<String>,
        coupon_code: None::<String>,
    })
    .await
    .unwrap();
    let response = app.get("/account").acting_as(&customer).await;
    response.assert_ok();
    let inertia = response.assert_inertia();
    assert_eq!(inertia.prop("attention.0.kind"), Some(&serde_json::json!("unpaid")));
}
