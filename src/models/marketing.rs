use laravel::model::model;
use laravel::time::{Dates, Timestamp};

pub const RULE_KINDS: &[&str] = &["catalog", "cart"];
pub const RULE_ACTIONS: &[&str] = &[
    "percent_item",
    "fixed_item",
    "percent_cart",
    "fixed_cart",
    "free_shipping",
    "buy_x_get_y",
];
pub const SUBSCRIBER_STATUSES: &[&str] = &["pending", "subscribed", "unsubscribed"];
pub const CAMPAIGN_STATUSES: &[&str] = &["draft", "queued", "sending", "sent"];

#[model]
pub struct PriceRule {
    pub id: i64,
    #[default]
    pub kind: String,
    pub name: String,
    #[default]
    pub description: Option<String>,
    #[default]
    pub priority: i64,
    #[default]
    pub stop_processing: bool,
    #[default]
    pub is_active: bool,
    #[default]
    pub starts_at: Option<Timestamp>,
    #[default]
    pub ends_at: Option<Timestamp>,
    #[default]
    pub category_id: Option<i64>,
    #[default]
    pub product_id: Option<i64>,
    #[default]
    pub customer_group_id: Option<i64>,
    #[default]
    pub min_subtotal_cents: i64,
    #[default]
    pub min_quantity: i64,
    #[default]
    pub action_kind: String,
    #[default]
    pub action_value: i64,
    #[default]
    pub buy_quantity: i64,
    #[default]
    pub get_quantity: i64,
    #[default]
    pub get_product_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PriceRule {
    pub fn is_live(&self) -> bool {
        self.is_active
            && !self.starts_at.as_ref().is_some_and(Dates::is_future)
            && !self.ends_at.as_ref().is_some_and(Dates::is_past)
    }
}

#[model]
pub struct OrderRuleApplication {
    pub id: i64,
    pub order_id: i64,
    #[default]
    pub price_rule_id: Option<i64>,
    pub rule_name: String,
    pub rule_kind: String,
    pub action_kind: String,
    #[default]
    pub discount_cents: i64,
    #[default]
    pub free_shipping: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct CmsPage {
    pub id: i64,
    pub slug: String,
    pub title: String,
    #[default]
    pub lead: Option<String>,
    pub body: String,
    #[default]
    pub meta_title: Option<String>,
    #[default]
    pub meta_description: Option<String>,
    #[default]
    pub meta_keywords: Option<String>,
    #[default]
    pub channel_id: Option<i64>,
    #[default]
    pub locale_code: Option<String>,
    #[default]
    pub is_active: bool,
    #[default]
    pub show_in_footer: bool,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct CmsBlock {
    pub id: i64,
    pub code: String,
    pub title: String,
    pub content: String,
    #[default]
    pub channel_id: Option<i64>,
    #[default]
    pub locale_code: Option<String>,
    #[default]
    pub is_active: bool,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Banner {
    pub id: i64,
    pub title: String,
    #[default]
    pub subtitle: Option<String>,
    #[default]
    pub image_url: Option<String>,
    #[default]
    pub link_url: Option<String>,
    #[default]
    pub button_text: Option<String>,
    #[default]
    pub channel_id: Option<i64>,
    #[default]
    pub locale_code: Option<String>,
    #[default]
    pub is_active: bool,
    #[default]
    pub starts_at: Option<Timestamp>,
    #[default]
    pub ends_at: Option<Timestamp>,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Banner {
    pub fn is_live(&self) -> bool {
        self.is_active
            && !self.starts_at.as_ref().is_some_and(Dates::is_future)
            && !self.ends_at.as_ref().is_some_and(Dates::is_past)
    }
}

#[model]
pub struct NewsletterSubscriber {
    pub id: i64,
    pub email: String,
    #[default]
    pub name: Option<String>,
    #[default]
    pub status: String,
    pub confirm_token: String,
    pub unsubscribe_token: String,
    #[default]
    pub source: Option<String>,
    #[default]
    pub subscribed_at: Option<Timestamp>,
    #[default]
    pub unsubscribed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct NewsletterCampaign {
    pub id: i64,
    pub subject: String,
    pub body: String,
    #[default]
    pub status: String,
    #[default]
    pub scheduled_at: Option<Timestamp>,
    #[default]
    pub sent_at: Option<Timestamp>,
    #[default]
    pub recipient_count: i64,
    #[default]
    pub open_count: i64,
    #[default]
    pub click_count: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct CampaignDelivery {
    pub id: i64,
    pub newsletter_campaign_id: i64,
    pub newsletter_subscriber_id: i64,
    #[default]
    pub status: String,
    pub token: String,
    #[default]
    pub sent_at: Option<Timestamp>,
    #[default]
    pub opened_at: Option<Timestamp>,
    #[default]
    pub clicked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct SearchTerm {
    pub id: i64,
    pub term: String,
    #[default]
    pub searches: i64,
    #[default]
    pub zero_result_searches: i64,
    #[default]
    pub last_results_count: i64,
    #[default]
    pub last_searched_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct SearchSynonym {
    pub id: i64,
    pub term: String,
    #[default]
    pub synonyms: Option<String>,
    #[default]
    pub redirect_url: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct UrlRewrite {
    pub id: i64,
    pub source_path: String,
    pub target_path: String,
    #[default]
    pub status_code: i64,
    #[default]
    pub is_active: bool,
    #[default]
    pub hits: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
