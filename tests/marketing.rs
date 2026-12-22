use app::models::{
    Banner, CampaignDelivery, CartItem, Category, CmsBlock, CmsPage, Coupon, NewsletterCampaign, NewsletterSubscriber,
    Order, OrderRuleApplication, PriceRule, Product, SearchSynonym, SearchTerm, UrlRewrite, User,
};
use laravel::mail;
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

async fn make_category(slug: &str) -> Category {
    create!(Category {
        parent_id: None::<i64>,
        name: format!("Category {slug}"),
        slug: slug.to_string(),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap()
}

async fn make_product(category_id: i64, slug: &str, name: &str, price_cents: i64, stock: i64) -> Product {
    create!(Product {
        category_id,
        brand_id: None::<i64>,
        name: name.to_string(),
        slug: slug.to_string(),
        description: Some("A quality widget for everyday use".to_string()),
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

#[laravel::test]
async fn catalog_and_cart_rules_stack_before_coupon_with_order_snapshot(app: Application) {
    let category = make_category("gadgets").await;
    let product = make_product(category.id, "rule-widget", "Rule Widget", 10_000, 10).await;
    let admin = make_user("admin").await;

    // Catalog rule: 10% off the category. Cart rule: 10% off carts over
    // 5_000. Coupon: 10% on what remains after both.
    app.post("/admin/marketing/rules")
        .acting_as(&admin)
        .json(json!({
            "kind": "catalog", "name": "Category sale", "priority": 1,
            "category_id": category.id, "action_kind": "percent_item", "action_value": 10,
            "min_subtotal_cents": 0, "min_quantity": 0, "buy_quantity": 0, "get_quantity": 0,
            "is_active": true
        }))
        .await
        .assert_redirect_to("/admin/promotions?tab=rules");
    app.post("/admin/marketing/rules")
        .acting_as(&admin)
        .json(json!({
            "kind": "cart", "name": "Big cart", "priority": 1,
            "min_subtotal_cents": 5_000, "min_quantity": 0,
            "action_kind": "percent_cart", "action_value": 10,
            "buy_quantity": 0, "get_quantity": 0, "is_active": true
        }))
        .await
        .assert_redirect_to("/admin/promotions?tab=rules");
    create!(Coupon {
        code: "SAVE10".to_string(),
        kind: "percent".to_string(),
        value: 10_i64,
        min_order_cents: 0_i64,
        usage_limit: None::<i64>,
        used_count: 0_i64,
        is_active: true,
        starts_at: None,
        ends_at: None,
    })
    .await
    .unwrap();

    // Catalog rule already prices the cart line at 9_000.
    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await;
    let line = CartItem::query().first().await.unwrap().unwrap();
    assert_eq!(line.unit_price_cents, 9_000);

    let coupon = app
        .post("/cart/coupon")
        .with_cookies_from(&add)
        .form([("code", "SAVE10")])
        .await;
    coupon.assert_redirect_to("/cart");

    // Cart page: subtotal 9_000, rule discount 900, coupon 810 (10% of 8_100).
    app.get("/cart")
        .with_cookies_from(&coupon)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cart/Index")
        .equals("subtotalCents", 9_000)
        .equals("ruleDiscountCents", 900)
        .equals("discountCents", 810);

    let _fake = mail::fake();
    let checkout = app
        .post("/checkout")
        .with_cookies_from(&coupon)
        .form([
            ("name", "Rule Buyer"),
            ("email", "buyer@example.com"),
            ("use_saved_address", "0"),
            ("line1", "1 Main St"),
            ("city", "Austin"),
            ("postal_code", "78701"),
            ("country", "US"),
        ])
        .await;
    checkout.assert_redirect_contains("/checkout/thanks?order=RS-");

    let order = Order::query().first().await.unwrap().unwrap();
    assert_eq!(order.subtotal_cents, 9_000);
    assert_eq!(order.rule_discount_cents, 900);
    assert_eq!(order.discount_cents, 810);
    assert_eq!(
        order.total_cents,
        order.subtotal_cents - order.rule_discount_cents - order.discount_cents + order.shipping_cents
    );

    let applications = OrderRuleApplication::query()
        .filter(OrderRuleApplication::order_id.eq(order.id))
        .get()
        .await
        .unwrap();
    assert_eq!(applications.len(), 2);
    assert!(
        applications
            .iter()
            .any(|a| a.rule_name == "Category sale" && a.rule_kind == "catalog" && a.discount_cents == 1_000)
    );
    assert!(
        applications
            .iter()
            .any(|a| a.rule_name == "Big cart" && a.rule_kind == "cart" && a.discount_cents == 900)
    );
}

#[laravel::test]
async fn buy_x_get_y_free_shipping_priority_and_stop_processing(app: Application) {
    let category = make_category("deals").await;
    let product = make_product(category.id, "deal-widget", "Deal Widget", 2_000, 20).await;
    let admin = make_user("admin").await;

    // Priority 1: buy 2 get 1, stop. Priority 2: 50% cart (must not run).
    // Priority 3: free shipping (must not run either, stop wins).
    for body in [
        json!({
            "kind": "cart", "name": "B2G1", "priority": 1, "stop_processing": true,
            "product_id": product.id, "action_kind": "buy_x_get_y", "action_value": 0,
            "buy_quantity": 2, "get_quantity": 1,
            "min_subtotal_cents": 0, "min_quantity": 0, "is_active": true
        }),
        json!({
            "kind": "cart", "name": "Half off", "priority": 2,
            "action_kind": "percent_cart", "action_value": 50,
            "min_subtotal_cents": 0, "min_quantity": 0, "buy_quantity": 0, "get_quantity": 0,
            "is_active": true
        }),
        json!({
            "kind": "cart", "name": "Free ship", "priority": 3,
            "action_kind": "free_shipping", "action_value": 0,
            "min_subtotal_cents": 0, "min_quantity": 0, "buy_quantity": 0, "get_quantity": 0,
            "is_active": true
        }),
    ] {
        app.post("/admin/marketing/rules")
            .acting_as(&admin)
            .json(body)
            .await
            .assert_redirect_to("/admin/promotions?tab=rules");
    }

    let add = app
        .post("/cart")
        .form([("product_id", product.id.to_string()), ("quantity", "3".to_string())])
        .await;
    // 3 x 2_000 = 6_000; one free unit = 2_000 off; nothing else applies.
    app.get("/cart")
        .with_cookies_from(&add)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("subtotalCents", 6_000)
        .equals("ruleDiscountCents", 2_000)
        .equals("freeShippingRule", false);

    // Remove the stop flag: free shipping now applies on top.
    let b2g1 = PriceRule::query()
        .filter(PriceRule::name.eq("B2G1".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    PriceRule::query()
        .filter(PriceRule::id.eq(b2g1.id))
        .update()
        .stop_processing(false)
        .await
        .unwrap();
    let half = PriceRule::query()
        .filter(PriceRule::name.eq("Half off".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    PriceRule::query()
        .filter(PriceRule::id.eq(half.id))
        .update()
        .is_active(false)
        .await
        .unwrap();

    app.get("/cart")
        .with_cookies_from(&add)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("ruleDiscountCents", 2_000)
        .equals("freeShippingRule", true)
        .equals("shippingCents", 0);
}

#[laravel::test]
async fn cms_pages_blocks_banners_and_footer_render(app: Application) {
    let admin = make_user("admin").await;

    app.post("/admin/marketing/pages")
        .acting_as(&admin)
        .json(json!({
            "title": "Our Story", "body": "We started in a garage.",
            "meta_title": "Our Story | Store", "meta_description": "How we began.",
            "show_in_footer": true, "position": 1, "is_active": true
        }))
        .await
        .assert_redirect_to("/admin/content?tab=pages");
    let page = CmsPage::query().first().await.unwrap().unwrap();
    assert_eq!(page.slug, "our-story");

    app.get("/pages/our-story")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Pages/Show")
        .equals("page.title", "Our Story")
        .equals("page.body", "We started in a garage.");

    // CMS copy replaces the built-in About page.
    app.post("/admin/marketing/pages")
        .acting_as(&admin)
        .json(json!({
            "slug": "about", "title": "About us, really", "body": "Custom about body.",
            "position": 0, "is_active": true
        }))
        .await
        .assert_redirect_to("/admin/content?tab=pages");
    app.get("/about")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("page.title", "About us, really");

    // Banner inside its schedule shows on home; an expired one does not.
    app.post("/admin/marketing/banners")
        .acting_as(&admin)
        .json(json!({
            "title": "Spring sale", "subtitle": "Up to 30% off", "link_url": "/products",
            "button_text": "Shop now", "position": 0, "is_active": true
        }))
        .await
        .assert_redirect_to("/admin/content?tab=banners");
    app.post("/admin/marketing/banners")
        .acting_as(&admin)
        .json(json!({
            "title": "Old sale", "position": 1, "is_active": true,
            "ends_at": "2020-01-01T00:00:00Z"
        }))
        .await
        .assert_redirect_to("/admin/content?tab=banners");
    app.post("/admin/marketing/blocks")
        .acting_as(&admin)
        .json(json!({
            "code": "home-promise", "title": "Our promise", "content": "Free returns for 30 days.",
            "position": 0, "is_active": true
        }))
        .await
        .assert_redirect_to("/admin/content?tab=blocks");

    assert_eq!(Banner::query().count().await.unwrap(), 2);
    assert_eq!(CmsBlock::query().count().await.unwrap(), 1);
    let home = app.get("/").await;
    home.assert_ok()
        .assert_inertia()
        .component("Home")
        .has("banners")
        .has("blocks")
        .equals("banners.0.title", "Spring sale")
        .equals("blocks.0.title", "Our promise");
    // Footer pages ride along in shared props.
    home.assert_inertia().equals("footerPages.0.slug", "our-story");
}

#[laravel::test]
async fn newsletter_double_opt_in_campaign_send_and_tracking(app: Application) {
    let admin = make_user("admin").await;
    let fake = mail::fake();

    // Subscribe: pending until the confirmation link is clicked.
    app.post("/newsletter/subscribe")
        .form([("email", "Fan@Example.com"), ("source", "footer")])
        .await
        .assert_redirect_to("/");
    let subscriber = NewsletterSubscriber::query().first().await.unwrap().unwrap();
    assert_eq!(subscriber.email, "fan@example.com");
    assert_eq!(subscriber.status, "pending");
    fake.assert_sent_to::<app::mail::NewsletterConfirmation>("fan@example.com");

    app.get(format!("/newsletter/confirm/{}", subscriber.confirm_token))
        .await
        .assert_redirect_to("/");
    let subscriber = NewsletterSubscriber::find(subscriber.id).await.unwrap().unwrap();
    assert_eq!(subscriber.status, "subscribed");
    assert!(subscriber.subscribed_at.is_some());

    // A second pending address must not receive the campaign.
    app.post("/newsletter/subscribe")
        .form([("email", "pending@example.com")])
        .await
        .assert_redirect_to("/");

    app.post("/admin/marketing/campaigns")
        .acting_as(&admin)
        .json(json!({ "subject": "Spring news", "body": "New arrivals are here." }))
        .await
        .assert_redirect_to("/admin/email?tab=campaigns");
    let campaign = NewsletterCampaign::query().first().await.unwrap().unwrap();
    assert_eq!(campaign.status, "draft");

    app.post(format!("/admin/marketing/campaigns/{}/send", campaign.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/email?tab=campaigns");

    let campaign = NewsletterCampaign::find(campaign.id).await.unwrap().unwrap();
    assert_eq!(campaign.status, "sent");
    assert_eq!(campaign.recipient_count, 1);
    fake.assert_sent_to::<app::mail::NewsletterCampaignEmail>("fan@example.com");
    fake.assert_sent_times::<app::mail::NewsletterCampaignEmail>(1);

    let delivery = CampaignDelivery::query().first().await.unwrap().unwrap();
    assert_eq!(delivery.status, "sent");

    // Open + click tracking count once per delivery.
    app.get(format!("/newsletter/track/{}/open", delivery.token))
        .await
        .assert_ok();
    app.get(format!("/newsletter/track/{}/open", delivery.token))
        .await
        .assert_ok();
    app.get(format!("/newsletter/track/{}/click", delivery.token))
        .await
        .assert_redirect_to("/");
    let campaign = NewsletterCampaign::find(campaign.id).await.unwrap().unwrap();
    assert_eq!(campaign.open_count, 1);
    assert_eq!(campaign.click_count, 1);

    // Unsubscribe link works and stops future sends.
    app.get(format!("/newsletter/unsubscribe/{}", subscriber.unsubscribe_token))
        .await
        .assert_redirect_to("/");
    let subscriber = NewsletterSubscriber::find(subscriber.id).await.unwrap().unwrap();
    assert_eq!(subscriber.status, "unsubscribed");
}

#[laravel::test]
async fn search_synonyms_redirects_logging_and_popular(app: Application) {
    let category = make_category("shoes").await;
    make_product(category.id, "runner", "Trail Runner Sneakers", 8_000, 5).await;
    let admin = make_user("admin").await;

    app.post("/admin/marketing/search")
        .acting_as(&admin)
        .json(json!({ "term": "trainers", "synonyms": "sneakers", "is_active": true }))
        .await
        .assert_redirect_to("/admin/search-seo?tab=search");
    app.post("/admin/marketing/search")
        .acting_as(&admin)
        .json(json!({ "term": "sale", "redirect_url": "/products", "is_active": true }))
        .await
        .assert_redirect_to("/admin/search-seo?tab=search");
    assert_eq!(SearchSynonym::query().count().await.unwrap(), 2);

    // Synonym expansion finds the sneakers.
    app.get("/products?q=trainers")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Products/Index")
        .equals("products.0.slug", "runner");

    // Redirect term goes straight to its target.
    app.get("/products?q=sale").await.assert_redirect_to("/products");

    // Zero-result searches are logged as such; popular searches surface.
    app.get("/products?q=zzznothing").await.assert_ok();
    let zero = SearchTerm::query()
        .filter(SearchTerm::term.eq("zzznothing".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(zero.searches, 1);
    assert_eq!(zero.zero_result_searches, 1);
    assert_eq!(zero.last_results_count, 0);

    app.get("/products")
        .await
        .assert_ok()
        .assert_inertia()
        .has("popularSearches");
}

#[laravel::test]
async fn url_rewrites_and_slug_change_history(app: Application) {
    let category = make_category("old-cat").await;
    let product = make_product(category.id, "old-widget", "Old Widget", 1_000, 5).await;
    let admin = make_user("admin").await;

    app.post("/admin/marketing/rewrites")
        .acting_as(&admin)
        .json(json!({ "source_path": "/legacy", "target_path": "/products", "status_code": 301, "is_active": true }))
        .await
        .assert_redirect_to("/admin/search-seo?tab=rewrites");
    let response = app.get("/legacy").await;
    response.assert_redirect_to("/products");
    response.assert_status(301);

    app.post("/admin/marketing/rewrites")
        .acting_as(&admin)
        .json(json!({ "source_path": "/temp", "target_path": "/about", "status_code": 302, "is_active": true }))
        .await
        .assert_redirect_to("/admin/search-seo?tab=rewrites");
    let response = app.get("/temp").await;
    response.assert_redirect_to("/about");
    response.assert_status(302);

    // A rewrite never shadows a live page.
    app.post("/admin/marketing/rewrites")
        .acting_as(&admin)
        .json(json!({ "source_path": "/about", "target_path": "/products", "status_code": 301, "is_active": true }))
        .await
        .assert_redirect_to("/admin/search-seo?tab=rewrites");
    app.get("/about").await.assert_ok();

    // Renaming a product slug records redirect history automatically.
    let product_form = json!({
        "category_id": category.id, "name": "Old Widget", "slug": "new-widget",
        "price_cents": 1_000, "stock": 5, "product_type": "simple",
        "backorder_policy": "deny", "is_active": true, "is_featured": false,
        "variants": [], "relations": [], "components": [], "downloads": [],
        "channel_ids": [], "translations": [], "gallery_urls": [], "attributes": []
    });
    app.post(format!("/admin/products/{}", product.slug))
        .acting_as(&admin)
        .json(product_form)
        .await
        .assert_redirect_contains("/admin/products/");
    let history = UrlRewrite::query()
        .filter(UrlRewrite::source_path.eq("/products/old-widget".to_string()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(history.target_path, "/products/new-widget");
    assert_eq!(history.status_code, 301);
    let response = app.get("/products/old-widget").await;
    response.assert_redirect_to("/products/new-widget");
    response.assert_status(301);

    // Category slug changes record history too.
    app.post(format!("/admin/categories/{}", category.slug))
        .acting_as(&admin)
        .json(json!({
            "name": category.name, "slug": "new-cat", "position": 0, "is_active": true,
            "channel_ids": [], "translations": []
        }))
        .await
        .assert_redirect_contains("/admin/categories/");
    let response = app.get("/categories/old-cat").await;
    response.assert_redirect_to("/categories/new-cat");
    response.assert_status(301);
}

#[laravel::test]
async fn scheduled_campaign_sends_when_due(app: Application) {
    let _ = app;
    let fake = mail::fake();
    create!(NewsletterSubscriber {
        email: "due@example.com".to_string(),
        name: None::<String>,
        status: "subscribed".to_string(),
        confirm_token: "confirm-due".to_string(),
        unsubscribe_token: "unsubscribe-due".to_string(),
        source: Some("test".to_string()),
    })
    .await
    .unwrap();
    let campaign = create!(NewsletterCampaign {
        subject: "Due news".to_string(),
        body: "Scheduled body.".to_string(),
        status: "queued".to_string(),
        scheduled_at: Some(laravel::now().timestamp()),
    })
    .await
    .unwrap();

    let dispatched = app::jobs::send_due_campaigns().await.unwrap();
    assert_eq!(dispatched, 1);
    let campaign = NewsletterCampaign::find(campaign.id).await.unwrap().unwrap();
    assert_eq!(campaign.status, "sent");
    fake.assert_sent_to::<app::mail::NewsletterCampaignEmail>("due@example.com");
}

#[laravel::test]
async fn non_admins_cannot_manage_marketing(app: Application) {
    let customer = make_user("customer").await;
    for path in [
        "/admin/marketing/rules",
        "/admin/marketing/pages",
        "/admin/marketing/blocks",
        "/admin/marketing/banners",
        "/admin/marketing/subscribers",
        "/admin/marketing/campaigns",
        "/admin/marketing/search",
        "/admin/marketing/rewrites",
    ] {
        app.get(path).acting_as(&customer).await.assert_forbidden();
    }
    app.post("/admin/marketing/rules")
        .acting_as(&customer)
        .json(json!({
            "kind": "cart", "name": "Nope", "action_kind": "percent_cart", "action_value": 10,
            "priority": 0, "min_subtotal_cents": 0, "min_quantity": 0,
            "buy_quantity": 0, "get_quantity": 0, "is_active": true
        }))
        .await
        .assert_forbidden();
    assert_eq!(PriceRule::query().count().await.unwrap(), 0);
}
