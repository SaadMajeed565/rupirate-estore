use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::http::handlers::admin::ensure_permission;
use crate::jobs::SendNewsletterCampaign;
use crate::marketing;
use crate::models::{
    Banner, Category, Channel, CmsBlock, CmsPage, CustomerGroup, NewsletterCampaign, NewsletterSubscriber, PriceRule,
    Product, SearchSynonym, SearchTerm, StoreLocale, UrlRewrite, User,
};

fn default_true() -> bool {
    true
}

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// Lookup options shared by the marketing forms (categories, products,
/// customer groups, channels, locales).
async fn lookups() -> serde_json::Value {
    let categories = Category::query()
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let products = Product::query()
        .order_by(Product::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let groups = CustomerGroup::query()
        .order_by(CustomerGroup::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let channels = Channel::query()
        .order_by(Channel::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let locales = StoreLocale::query()
        .order_by(StoreLocale::code.asc())
        .get()
        .await
        .unwrap_or_default();
    serde_json::json!({
        "categories": categories.iter().map(|c| serde_json::json!({"id": c.id, "name": c.name})).collect::<Vec<_>>(),
        "products": products.iter().map(|p| serde_json::json!({"id": p.id, "name": p.name})).collect::<Vec<_>>(),
        "customerGroups": groups.iter().map(|g| serde_json::json!({"id": g.id, "name": g.name})).collect::<Vec<_>>(),
        "channels": channels.iter().map(|c| serde_json::json!({"id": c.id, "name": c.name})).collect::<Vec<_>>(),
        "locales": locales.iter().map(|l| serde_json::json!({"code": l.code, "name": l.name})).collect::<Vec<_>>(),
    })
}

// ---------------------------------------------------------------- price rules

#[laravel::input]
#[validate(authenticated)]
pub struct PriceRuleForm {
    #[validate(required, one_of(["catalog", "cart"]))]
    pub kind: String,
    #[validate(required, max_length(160))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[validate(min_value(0))]
    pub priority: i64,
    #[serde(default)]
    pub stop_processing: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
    pub category_id: Option<i64>,
    pub product_id: Option<i64>,
    pub customer_group_id: Option<i64>,
    #[validate(min_value(0))]
    pub min_subtotal_cents: i64,
    #[validate(min_value(0))]
    pub min_quantity: i64,
    #[validate(required, one_of(["percent_item", "fixed_item", "percent_cart", "fixed_cart", "free_shipping", "buy_x_get_y"]))]
    pub action_kind: String,
    #[validate(min_value(0))]
    pub action_value: i64,
    #[validate(min_value(0))]
    pub buy_quantity: i64,
    #[validate(min_value(0))]
    pub get_quantity: i64,
    pub get_product_id: Option<i64>,
}

fn validate_rule(input: &PriceRuleForm) -> laravel::Result<()> {
    if input.kind == "catalog" && !matches!(input.action_kind.as_str(), "percent_item" | "fixed_item") {
        invalid!(action_kind => "Catalog rules can only discount the item price (percent or fixed).");
    }
    if matches!(input.action_kind.as_str(), "percent_item" | "percent_cart") && !(1..=100).contains(&input.action_value)
    {
        invalid!(action_value => "Percent actions need a value between 1 and 100.");
    }
    if matches!(input.action_kind.as_str(), "fixed_item" | "fixed_cart") && input.action_value < 1 {
        invalid!(action_value => "Fixed actions need an amount in cents above zero.");
    }
    if input.action_kind == "buy_x_get_y" && (input.buy_quantity < 1 || input.get_quantity < 1) {
        invalid!(buy_quantity => "Buy-X-get-Y needs buy and get quantities of at least 1.");
    }
    if let (Some(starts), Some(ends)) = (&input.starts_at, &input.ends_at)
        && ends <= starts
    {
        invalid!(ends_at => "The end date must be after the start date.");
    }
    Ok(())
}

pub async fn rules_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let rules = PriceRule::query()
        .order_by(PriceRule::kind.asc())
        .order_by(PriceRule::priority.asc())
        .order_by(PriceRule::id.asc())
        .paginate(25)
        .await?
        .with_query_string();
    Ok(inertia::render("Admin/Marketing/Rules/Index", props! { rules }))
}

pub async fn rules_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let lookups = lookups().await;
    Ok(inertia::render("Admin/Marketing/Rules/Create", props! { lookups }))
}

pub async fn rules_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<PriceRuleForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    validate_rule(&input)?;
    create!(PriceRule {
        kind: input.kind,
        name: input.name,
        description: clean(input.description),
        priority: input.priority,
        stop_processing: input.stop_processing,
        is_active: input.is_active,
        starts_at: input.starts_at,
        ends_at: input.ends_at,
        category_id: input.category_id,
        product_id: input.product_id,
        customer_group_id: input.customer_group_id,
        min_subtotal_cents: input.min_subtotal_cents,
        min_quantity: input.min_quantity,
        action_kind: input.action_kind,
        action_value: input.action_value,
        buy_quantity: input.buy_quantity,
        get_quantity: input.get_quantity,
        get_product_id: input.get_product_id,
    })
    .await?;
    Ok(Redirect::to("/admin/promotions?tab=rules").with("status", "Price rule created."))
}

pub async fn rules_edit(Authenticated(user): Authenticated<User>, rule: PriceRule) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let lookups = lookups().await;
    Ok(inertia::render("Admin/Marketing/Rules/Edit", props! { rule, lookups }))
}

pub async fn rules_update(
    Authenticated(user): Authenticated<User>,
    mut rule: PriceRule,
    Valid(input): Valid<PriceRuleForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    validate_rule(&input)?;
    update!(rule {
        kind: input.kind,
        name: input.name,
        description: clean(input.description),
        priority: input.priority,
        stop_processing: input.stop_processing,
        is_active: input.is_active,
        starts_at: input.starts_at,
        ends_at: input.ends_at,
        category_id: input.category_id,
        product_id: input.product_id,
        customer_group_id: input.customer_group_id,
        min_subtotal_cents: input.min_subtotal_cents,
        min_quantity: input.min_quantity,
        action_kind: input.action_kind,
        action_value: input.action_value,
        buy_quantity: input.buy_quantity,
        get_quantity: input.get_quantity,
        get_product_id: input.get_product_id,
    })
    .await?;
    Ok(Redirect::to("/admin/promotions?tab=rules").with("status", "Price rule updated."))
}

pub async fn rules_destroy(Authenticated(user): Authenticated<User>, rule: PriceRule) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    rule.delete().await?;
    Ok(Redirect::to("/admin/promotions?tab=rules").with("status", "Price rule deleted."))
}

// ---------------------------------------------------------------- CMS pages

#[laravel::input]
#[validate(authenticated)]
pub struct CmsPageForm {
    #[validate(max_length(160))]
    pub slug: Option<String>,
    #[validate(required, max_length(200))]
    pub title: String,
    #[validate(max_length(500))]
    pub lead: Option<String>,
    #[validate(required)]
    pub body: String,
    #[validate(max_length(200))]
    pub meta_title: Option<String>,
    #[validate(max_length(500))]
    pub meta_description: Option<String>,
    #[validate(max_length(500))]
    pub meta_keywords: Option<String>,
    pub channel_id: Option<i64>,
    #[validate(max_length(20))]
    pub locale_code: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
    #[serde(default)]
    pub show_in_footer: bool,
    #[validate(min_value(0))]
    pub position: i64,
}

async fn validate_cms_slug(
    slug: &str,
    channel_id: Option<i64>,
    locale_code: Option<&str>,
    ignore: Option<i64>,
) -> laravel::Result<()> {
    let pages = CmsPage::query()
        .filter(CmsPage::slug.eq(slug.to_string()))
        .get()
        .await
        .unwrap_or_default();
    let clash = pages.iter().any(|page| {
        Some(page.id) != ignore && page.channel_id == channel_id && page.locale_code.as_deref() == locale_code
    });
    if clash {
        invalid!(slug => "A page with this slug already exists for that channel and locale.");
    }
    Ok(())
}

pub async fn pages_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let pages = CmsPage::query()
        .order_by(CmsPage::position.asc())
        .order_by(CmsPage::id.asc())
        .paginate(25)
        .await?
        .with_query_string();
    Ok(inertia::render("Admin/Marketing/Pages/Index", props! { pages }))
}

pub async fn pages_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let lookups = lookups().await;
    Ok(inertia::render("Admin/Marketing/Pages/Create", props! { lookups }))
}

pub async fn pages_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CmsPageForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    let slug = clean(input.slug)
        .map(|slug| marketing::slugify(&slug))
        .filter(|slug| !slug.is_empty())
        .unwrap_or_else(|| marketing::slugify(&input.title));
    let locale_code = clean(input.locale_code);
    validate_cms_slug(&slug, input.channel_id, locale_code.as_deref(), None).await?;
    create!(CmsPage {
        slug,
        title: input.title,
        lead: clean(input.lead),
        body: input.body,
        meta_title: clean(input.meta_title),
        meta_description: clean(input.meta_description),
        meta_keywords: clean(input.meta_keywords),
        channel_id: input.channel_id,
        locale_code,
        is_active: input.is_active,
        show_in_footer: input.show_in_footer,
        position: input.position,
    })
    .await?;
    Ok(Redirect::to("/admin/content?tab=pages").with("status", "Page created."))
}

pub async fn pages_edit(Authenticated(user): Authenticated<User>, page: CmsPage) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let lookups = lookups().await;
    Ok(inertia::render("Admin/Marketing/Pages/Edit", props! { page, lookups }))
}

pub async fn pages_update(
    Authenticated(user): Authenticated<User>,
    mut page: CmsPage,
    Valid(input): Valid<CmsPageForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    let slug = clean(input.slug)
        .map(|slug| marketing::slugify(&slug))
        .filter(|slug| !slug.is_empty())
        .unwrap_or_else(|| marketing::slugify(&input.title));
    let locale_code = clean(input.locale_code);
    validate_cms_slug(&slug, input.channel_id, locale_code.as_deref(), Some(page.id)).await?;
    let old_slug = page.slug.clone();
    update!(page {
        slug,
        title: input.title,
        lead: clean(input.lead),
        body: input.body,
        meta_title: clean(input.meta_title),
        meta_description: clean(input.meta_description),
        meta_keywords: clean(input.meta_keywords),
        channel_id: input.channel_id,
        locale_code,
        is_active: input.is_active,
        show_in_footer: input.show_in_footer,
        position: input.position,
    })
    .await?;
    if old_slug != page.slug {
        marketing::record_slug_redirect(&format!("/pages/{old_slug}"), &format!("/pages/{}", page.slug)).await;
    }
    Ok(Redirect::to("/admin/content?tab=pages").with("status", "Page updated."))
}

pub async fn pages_destroy(Authenticated(user): Authenticated<User>, page: CmsPage) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    page.delete().await?;
    Ok(Redirect::to("/admin/content?tab=pages").with("status", "Page deleted."))
}

// ---------------------------------------------------------------- CMS blocks

#[laravel::input]
#[validate(authenticated)]
pub struct CmsBlockForm {
    #[validate(required, max_length(120))]
    pub code: String,
    #[validate(required, max_length(200))]
    pub title: String,
    #[validate(required)]
    pub content: String,
    pub channel_id: Option<i64>,
    #[validate(max_length(20))]
    pub locale_code: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
    #[validate(min_value(0))]
    pub position: i64,
}

pub async fn blocks_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let blocks = CmsBlock::query()
        .order_by(CmsBlock::position.asc())
        .order_by(CmsBlock::id.asc())
        .paginate(25)
        .await?
        .with_query_string();
    Ok(inertia::render("Admin/Marketing/Blocks/Index", props! { blocks }))
}

pub async fn blocks_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let lookups = lookups().await;
    Ok(inertia::render("Admin/Marketing/Blocks/Create", props! { lookups }))
}

pub async fn blocks_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CmsBlockForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    create!(CmsBlock {
        code: marketing::slugify(&input.code),
        title: input.title,
        content: input.content,
        channel_id: input.channel_id,
        locale_code: clean(input.locale_code),
        is_active: input.is_active,
        position: input.position,
    })
    .await?;
    Ok(Redirect::to("/admin/content?tab=blocks").with("status", "Block created."))
}

pub async fn blocks_edit(Authenticated(user): Authenticated<User>, block: CmsBlock) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let lookups = lookups().await;
    Ok(inertia::render(
        "Admin/Marketing/Blocks/Edit",
        props! { block, lookups },
    ))
}

pub async fn blocks_update(
    Authenticated(user): Authenticated<User>,
    mut block: CmsBlock,
    Valid(input): Valid<CmsBlockForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    update!(block {
        code: marketing::slugify(&input.code),
        title: input.title,
        content: input.content,
        channel_id: input.channel_id,
        locale_code: clean(input.locale_code),
        is_active: input.is_active,
        position: input.position,
    })
    .await?;
    Ok(Redirect::to("/admin/content?tab=blocks").with("status", "Block updated."))
}

pub async fn blocks_destroy(Authenticated(user): Authenticated<User>, block: CmsBlock) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    block.delete().await?;
    Ok(Redirect::to("/admin/content?tab=blocks").with("status", "Block deleted."))
}

// ---------------------------------------------------------------- banners

#[laravel::input]
#[validate(authenticated)]
pub struct BannerForm {
    #[validate(required, max_length(200))]
    pub title: String,
    #[validate(max_length(500))]
    pub subtitle: Option<String>,
    #[validate(max_length(1000))]
    pub image_url: Option<String>,
    #[validate(max_length(1000))]
    pub link_url: Option<String>,
    #[validate(max_length(80))]
    pub button_text: Option<String>,
    pub channel_id: Option<i64>,
    #[validate(max_length(20))]
    pub locale_code: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
    #[validate(min_value(0))]
    pub position: i64,
}

pub async fn banners_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let banners = Banner::query()
        .order_by(Banner::position.asc())
        .order_by(Banner::id.asc())
        .paginate(25)
        .await?
        .with_query_string();
    Ok(inertia::render("Admin/Marketing/Banners/Index", props! { banners }))
}

pub async fn banners_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let lookups = lookups().await;
    Ok(inertia::render("Admin/Marketing/Banners/Create", props! { lookups }))
}

pub async fn banners_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<BannerForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    create!(Banner {
        title: input.title,
        subtitle: clean(input.subtitle),
        image_url: clean(input.image_url),
        link_url: clean(input.link_url),
        button_text: clean(input.button_text),
        channel_id: input.channel_id,
        locale_code: clean(input.locale_code),
        is_active: input.is_active,
        starts_at: input.starts_at,
        ends_at: input.ends_at,
        position: input.position,
    })
    .await?;
    Ok(Redirect::to("/admin/content?tab=banners").with("status", "Banner created."))
}

pub async fn banners_edit(Authenticated(user): Authenticated<User>, banner: Banner) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let lookups = lookups().await;
    Ok(inertia::render(
        "Admin/Marketing/Banners/Edit",
        props! { banner, lookups },
    ))
}

pub async fn banners_update(
    Authenticated(user): Authenticated<User>,
    mut banner: Banner,
    Valid(input): Valid<BannerForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    update!(banner {
        title: input.title,
        subtitle: clean(input.subtitle),
        image_url: clean(input.image_url),
        link_url: clean(input.link_url),
        button_text: clean(input.button_text),
        channel_id: input.channel_id,
        locale_code: clean(input.locale_code),
        is_active: input.is_active,
        starts_at: input.starts_at,
        ends_at: input.ends_at,
        position: input.position,
    })
    .await?;
    Ok(Redirect::to("/admin/content?tab=banners").with("status", "Banner updated."))
}

pub async fn banners_destroy(Authenticated(user): Authenticated<User>, banner: Banner) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    banner.delete().await?;
    Ok(Redirect::to("/admin/content?tab=banners").with("status", "Banner deleted."))
}

// ---------------------------------------------------------------- subscribers

#[laravel::input]
#[validate(authenticated)]
pub struct SubscriberForm {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(max_length(120))]
    pub name: Option<String>,
    #[validate(required, one_of(["pending", "subscribed", "unsubscribed"]))]
    pub status: String,
    #[validate(max_length(80))]
    pub source: Option<String>,
}

pub async fn subscribers_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let subscribers = NewsletterSubscriber::query()
        .order_by(NewsletterSubscriber::id.desc())
        .paginate(25)
        .await?
        .with_query_string();
    Ok(inertia::render(
        "Admin/Marketing/Subscribers/Index",
        props! { subscribers },
    ))
}

pub async fn subscribers_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    Ok(inertia::render("Admin/Marketing/Subscribers/Create", props! {}))
}

pub async fn subscribers_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SubscriberForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    let email = input.email.trim().to_lowercase();
    let exists = NewsletterSubscriber::query()
        .filter(NewsletterSubscriber::email.eq(email.clone()))
        .exists()
        .await
        .unwrap_or(false);
    if exists {
        invalid!(email => "That email is already on the subscriber list.");
    }
    let subscribed_at = (input.status == "subscribed").then(|| laravel::now().timestamp());
    create!(NewsletterSubscriber {
        email,
        name: clean(input.name),
        status: input.status,
        confirm_token: marketing::new_token(),
        unsubscribe_token: marketing::new_token(),
        source: clean(input.source).or_else(|| Some("admin".to_string())),
        subscribed_at,
    })
    .await?;
    Ok(Redirect::to("/admin/email?tab=audience").with("status", "Subscriber added."))
}

pub async fn subscribers_edit(
    Authenticated(user): Authenticated<User>,
    subscriber: NewsletterSubscriber,
) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    Ok(inertia::render(
        "Admin/Marketing/Subscribers/Edit",
        props! { subscriber },
    ))
}

pub async fn subscribers_update(
    Authenticated(user): Authenticated<User>,
    mut subscriber: NewsletterSubscriber,
    Valid(input): Valid<SubscriberForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    let email = input.email.trim().to_lowercase();
    let clash = NewsletterSubscriber::query()
        .filter(NewsletterSubscriber::email.eq(email.clone()) & NewsletterSubscriber::id.ne(subscriber.id))
        .exists()
        .await
        .unwrap_or(false);
    if clash {
        invalid!(email => "That email is already on the subscriber list.");
    }
    let subscribed_at = if input.status == "subscribed" && subscriber.subscribed_at.is_none() {
        Some(laravel::now().timestamp())
    } else {
        subscriber.subscribed_at
    };
    let unsubscribed_at = if input.status == "unsubscribed" {
        Some(laravel::now().timestamp())
    } else {
        None
    };
    update!(subscriber {
        email,
        name: clean(input.name),
        status: input.status,
        source: clean(input.source),
        subscribed_at,
        unsubscribed_at,
    })
    .await?;
    Ok(Redirect::to("/admin/email?tab=audience").with("status", "Subscriber updated."))
}

pub async fn subscribers_destroy(
    Authenticated(user): Authenticated<User>,
    subscriber: NewsletterSubscriber,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    subscriber.delete().await?;
    Ok(Redirect::to("/admin/email?tab=audience").with("status", "Subscriber deleted."))
}

// ---------------------------------------------------------------- campaigns

#[laravel::input]
#[validate(authenticated)]
pub struct CampaignForm {
    #[validate(required, max_length(200))]
    pub subject: String,
    #[validate(required)]
    pub body: String,
    pub scheduled_at: Option<Timestamp>,
}

pub async fn campaigns_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let campaigns = NewsletterCampaign::query()
        .order_by(NewsletterCampaign::id.desc())
        .paginate(25)
        .await?
        .with_query_string();
    let subscriber_count = NewsletterSubscriber::query()
        .filter(NewsletterSubscriber::status.eq("subscribed".to_string()))
        .count()
        .await
        .unwrap_or(0);
    Ok(inertia::render(
        "Admin/Marketing/Campaigns/Index",
        props! { campaigns, subscriberCount => subscriber_count },
    ))
}

pub async fn campaigns_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    Ok(inertia::render("Admin/Marketing/Campaigns/Create", props! {}))
}

pub async fn campaigns_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CampaignForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    let status = if input.scheduled_at.is_some() {
        "queued"
    } else {
        "draft"
    };
    create!(NewsletterCampaign {
        subject: input.subject,
        body: input.body,
        status: status.to_string(),
        scheduled_at: input.scheduled_at,
    })
    .await?;
    Ok(Redirect::to("/admin/email?tab=campaigns").with("status", "Campaign saved."))
}

pub async fn campaigns_edit(
    Authenticated(user): Authenticated<User>,
    campaign: NewsletterCampaign,
) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    Ok(inertia::render("Admin/Marketing/Campaigns/Edit", props! { campaign }))
}

pub async fn campaigns_update(
    Authenticated(user): Authenticated<User>,
    mut campaign: NewsletterCampaign,
    Valid(input): Valid<CampaignForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    if campaign.status == "sent" || campaign.status == "sending" {
        invalid!(subject => "A sent campaign cannot be edited.");
    }
    let status = if input.scheduled_at.is_some() {
        "queued"
    } else {
        "draft"
    };
    update!(campaign {
        subject: input.subject,
        body: input.body,
        status: status.to_string(),
        scheduled_at: input.scheduled_at,
    })
    .await?;
    Ok(Redirect::to("/admin/email?tab=campaigns").with("status", "Campaign updated."))
}

pub async fn campaigns_destroy(
    Authenticated(user): Authenticated<User>,
    campaign: NewsletterCampaign,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    campaign.delete().await?;
    Ok(Redirect::to("/admin/email?tab=campaigns").with("status", "Campaign deleted."))
}

/// Queue the campaign for every currently subscribed address. Sending runs
/// on the framework queue; deliveries are tracked per subscriber.
pub async fn campaigns_send(
    Authenticated(user): Authenticated<User>,
    mut campaign: NewsletterCampaign,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    if campaign.status == "sent" || campaign.status == "sending" {
        return Ok(Redirect::to("/admin/email?tab=campaigns").with("status", "That campaign was already sent."));
    }
    update!(campaign {
        status: "queued".to_string(),
        scheduled_at: None::<Timestamp>,
    })
    .await?;
    SendNewsletterCampaign {
        campaign_id: campaign.id,
    }
    .dispatch()
    .await?;
    Ok(Redirect::to("/admin/email?tab=campaigns").with("status", "Campaign queued for sending."))
}

// ---------------------------------------------------------------- search

#[laravel::input]
#[validate(authenticated)]
pub struct SynonymForm {
    #[validate(required, max_length(160))]
    pub term: String,
    #[validate(max_length(1000))]
    pub synonyms: Option<String>,
    #[validate(max_length(1000))]
    pub redirect_url: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

pub async fn search_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let terms = SearchTerm::query()
        .order_by(SearchTerm::searches.desc())
        .order_by(SearchTerm::id.desc())
        .paginate(25)
        .await?
        .with_query_string();
    let synonyms = SearchSynonym::query()
        .order_by(SearchSynonym::term.asc())
        .get()
        .await
        .unwrap_or_default();
    Ok(inertia::render(
        "Admin/Marketing/Search/Index",
        props! { terms, synonyms },
    ))
}

pub async fn synonyms_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    Ok(inertia::render("Admin/Marketing/Search/Create", props! {}))
}

fn validate_synonym(input: &SynonymForm) -> laravel::Result<String> {
    let term = marketing::normalize_term(&input.term);
    if term.is_empty() {
        invalid!(term => "Enter a search term.");
    }
    if clean(input.synonyms.clone()).is_none() && clean(input.redirect_url.clone()).is_none() {
        invalid!(synonyms => "Add synonyms, a redirect URL, or both.");
    }
    if let Some(target) = clean(input.redirect_url.clone())
        && !target.starts_with('/')
        && !target.starts_with("https://")
        && !target.starts_with("http://")
    {
        invalid!(redirect_url => "Redirects must be an internal path or a full http(s) URL.");
    }
    Ok(term)
}

pub async fn synonyms_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SynonymForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    let term = validate_synonym(&input)?;
    let exists = SearchSynonym::query()
        .filter(SearchSynonym::term.eq(term.clone()))
        .exists()
        .await
        .unwrap_or(false);
    if exists {
        invalid!(term => "That search term already has synonyms or a redirect.");
    }
    create!(SearchSynonym {
        term,
        synonyms: clean(input.synonyms),
        redirect_url: clean(input.redirect_url),
        is_active: input.is_active,
    })
    .await?;
    Ok(Redirect::to("/admin/search-seo?tab=search").with("status", "Search synonym saved."))
}

pub async fn synonyms_edit(Authenticated(user): Authenticated<User>, synonym: SearchSynonym) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    Ok(inertia::render("Admin/Marketing/Search/Edit", props! { synonym }))
}

pub async fn synonyms_update(
    Authenticated(user): Authenticated<User>,
    mut synonym: SearchSynonym,
    Valid(input): Valid<SynonymForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    let term = validate_synonym(&input)?;
    let clash = SearchSynonym::query()
        .filter(SearchSynonym::term.eq(term.clone()) & SearchSynonym::id.ne(synonym.id))
        .exists()
        .await
        .unwrap_or(false);
    if clash {
        invalid!(term => "That search term already has synonyms or a redirect.");
    }
    update!(synonym {
        term,
        synonyms: clean(input.synonyms),
        redirect_url: clean(input.redirect_url),
        is_active: input.is_active,
    })
    .await?;
    Ok(Redirect::to("/admin/search-seo?tab=search").with("status", "Search synonym updated."))
}

pub async fn synonyms_destroy(
    Authenticated(user): Authenticated<User>,
    synonym: SearchSynonym,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    synonym.delete().await?;
    Ok(Redirect::to("/admin/search-seo?tab=search").with("status", "Search synonym deleted."))
}

// ---------------------------------------------------------------- url rewrites

#[laravel::input]
#[validate(authenticated)]
pub struct RewriteForm {
    #[validate(required, max_length(500))]
    pub source_path: String,
    #[validate(required, max_length(1000))]
    pub target_path: String,
    pub status_code: i64,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn validate_rewrite(input: &RewriteForm) -> laravel::Result<(String, String)> {
    if !matches!(input.status_code, 301 | 302) {
        invalid!(status_code => "Choose a 301 or 302 redirect.");
    }
    let source = marketing::normalize_path(&input.source_path);
    let target = input.target_path.trim().to_string();
    if source == "/" {
        invalid!(source_path => "The home page cannot be rewritten.");
    }
    if target.is_empty()
        || (!target.starts_with('/') && !target.starts_with("https://") && !target.starts_with("http://"))
    {
        invalid!(target_path => "Targets must be an internal path or a full http(s) URL.");
    }
    if marketing::normalize_path(&target) == source {
        invalid!(target_path => "The target must differ from the source.");
    }
    Ok((source, target))
}

pub async fn rewrites_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    let rewrites = UrlRewrite::query()
        .order_by(UrlRewrite::source_path.asc())
        .paginate(25)
        .await?
        .with_query_string();
    Ok(inertia::render("Admin/Marketing/Rewrites/Index", props! { rewrites }))
}

pub async fn rewrites_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    Ok(inertia::render("Admin/Marketing/Rewrites/Create", props! {}))
}

pub async fn rewrites_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<RewriteForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    let (source, target) = validate_rewrite(&input)?;
    let exists = UrlRewrite::query()
        .filter(UrlRewrite::source_path.eq(source.clone()))
        .exists()
        .await
        .unwrap_or(false);
    if exists {
        invalid!(source_path => "That source path already has a rewrite.");
    }
    create!(UrlRewrite {
        source_path: source,
        target_path: target,
        status_code: input.status_code,
        is_active: input.is_active,
    })
    .await?;
    Ok(Redirect::to("/admin/search-seo?tab=rewrites").with("status", "URL rewrite created."))
}

pub async fn rewrites_edit(Authenticated(user): Authenticated<User>, rewrite: UrlRewrite) -> laravel::Result<Page> {
    ensure_permission(&user, "marketing.manage").await?;
    Ok(inertia::render("Admin/Marketing/Rewrites/Edit", props! { rewrite }))
}

pub async fn rewrites_update(
    Authenticated(user): Authenticated<User>,
    mut rewrite: UrlRewrite,
    Valid(input): Valid<RewriteForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    let (source, target) = validate_rewrite(&input)?;
    let clash = UrlRewrite::query()
        .filter(UrlRewrite::source_path.eq(source.clone()) & UrlRewrite::id.ne(rewrite.id))
        .exists()
        .await
        .unwrap_or(false);
    if clash {
        invalid!(source_path => "That source path already has a rewrite.");
    }
    update!(rewrite {
        source_path: source,
        target_path: target,
        status_code: input.status_code,
        is_active: input.is_active,
    })
    .await?;
    Ok(Redirect::to("/admin/search-seo?tab=rewrites").with("status", "URL rewrite updated."))
}

pub async fn rewrites_destroy(
    Authenticated(user): Authenticated<User>,
    rewrite: UrlRewrite,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    rewrite.delete().await?;
    Ok(Redirect::to("/admin/search-seo?tab=rewrites").with("status", "URL rewrite deleted."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkSubscribers {
    #[validate(required, one_of(["delete"]))]
    pub action: String,
    #[validate(bail, required, max_items(100))]
    pub ids: Vec<i64>,
}

/// Mass delete from the subscribers datagrid (Phase 6d).
pub async fn subscribers_bulk(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<BulkSubscribers>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "marketing.manage").await?;
    NewsletterSubscriber::query()
        .filter(NewsletterSubscriber::id.is_in(input.ids.clone()))
        .delete()
        .await?;
    Ok(Redirect::back().with("status", "Subscribers deleted."))
}

#[laravel::query]
pub struct SubscriberExportIds {
    #[validate(max_length(2000))]
    pub ids: Option<String>,
}

/// CSV export of the datagrid selection (Phase 6d). Tokens are never exported.
pub async fn subscribers_bulk_export(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<SubscriberExportIds>,
) -> laravel::Result<laravel::http::Response> {
    ensure_permission(&user, "marketing.manage").await?;
    let ids: Vec<i64> = query
        .ids
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .filter_map(|part| part.trim().parse::<i64>().ok())
        .take(500)
        .collect();
    let subscribers = NewsletterSubscriber::query()
        .filter(NewsletterSubscriber::id.is_in(ids))
        .order_by(NewsletterSubscriber::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut csv = String::from("ID,Email,Name,Status,Source,Created At\n");
    for subscriber in &subscribers {
        csv.push_str(&format!(
            "{},{},{},{},{},{}\n",
            subscriber.id,
            subscriber.email,
            subscriber.name.as_deref().unwrap_or_default().replace(',', " "),
            subscriber.status,
            subscriber.source.as_deref().unwrap_or_default(),
            subscriber.created_at,
        ));
    }
    Ok(laravel::http::Response::new(csv)
        .with_header("Content-Type", "text/csv; charset=utf-8")
        .with_header("Content-Disposition", "attachment; filename=\"subscribers.csv\""))
}
