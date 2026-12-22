use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

/// Events an endpoint can subscribe to. `webhook.test` is sent only by
/// the admin test-ping action and is not subscribable.
pub const WEBHOOK_EVENTS: &[&str] = &[
    "order.created",
    "order.paid",
    "order.shipped",
    "order.refunded",
    "product.updated",
    "customer.created",
];

pub const WEBHOOK_DELIVERY_STATUSES: &[&str] = &["queued", "delivered", "failed"];

#[model]
pub struct WebhookEndpoint {
    pub id: i64,
    pub name: String,
    pub url: String,
    #[serde(skip)]
    pub secret: String,
    pub events: String,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub deliveries: HasMany<WebhookDelivery>,
}

impl WebhookEndpoint {
    pub fn events_list(&self) -> Vec<String> {
        serde_json::from_str(&self.events).unwrap_or_default()
    }

    pub fn subscribes_to(&self, event: &str) -> bool {
        self.is_active && self.events_list().iter().any(|subscribed| subscribed == event)
    }
}

#[model]
pub struct WebhookDelivery {
    pub id: i64,
    pub webhook_endpoint_id: i64,
    pub delivery_id: String,
    pub event: String,
    pub payload: String,
    #[default]
    pub status: String,
    #[default]
    pub attempts: i64,
    #[default]
    pub response_status: Option<i64>,
    #[default]
    pub error: Option<String>,
    #[default]
    pub last_attempt_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
