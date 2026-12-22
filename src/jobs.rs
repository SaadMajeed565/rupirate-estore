//! Queued newsletter campaign sending. One job fans a campaign out to
//! per-subscriber delivery jobs so a large list never blocks a request
//! and each delivery is tracked (sent/opened/clicked) on its own row.

use laravel::mail;
use laravel::model::{create, update};
use laravel::queue::{Queueable, job};
use laravel::url;

use crate::mail::NewsletterCampaignEmail;
use crate::marketing;
use crate::models::{CampaignDelivery, NewsletterCampaign, NewsletterSubscriber, WebhookDelivery, WebhookEndpoint};

#[derive(Queueable)]
pub struct SendNewsletterCampaign {
    pub campaign_id: i64,
}

#[job]
impl SendNewsletterCampaign {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(mut campaign) = NewsletterCampaign::find(self.campaign_id).await? else {
            return Ok(());
        };
        if campaign.status == "sent" {
            return Ok(());
        }
        let subscribers = NewsletterSubscriber::query()
            .filter(NewsletterSubscriber::status.eq("subscribed".to_string()))
            .order_by(NewsletterSubscriber::id.asc())
            .get()
            .await?;
        let recipient_count = subscribers.len() as i64;
        update!(campaign {
            status: "sending".to_string(),
            recipient_count,
        })
        .await?;

        for subscriber in subscribers {
            let existing = CampaignDelivery::query()
                .filter(
                    CampaignDelivery::newsletter_campaign_id.eq(campaign.id)
                        & CampaignDelivery::newsletter_subscriber_id.eq(subscriber.id),
                )
                .first()
                .await?;
            let delivery = match existing {
                Some(delivery) => delivery,
                None => {
                    create!(CampaignDelivery {
                        newsletter_campaign_id: campaign.id,
                        newsletter_subscriber_id: subscriber.id,
                        status: "queued".to_string(),
                        token: marketing::new_token(),
                    })
                    .await?
                }
            };
            if delivery.status != "sent" {
                SendCampaignDelivery {
                    delivery_id: delivery.id,
                }
                .dispatch()
                .await?;
            }
        }

        let mut campaign = NewsletterCampaign::find_or_fail(campaign.id).await?;
        update!(campaign {
            status: "sent".to_string(),
            sent_at: Some(laravel::now().timestamp()),
        })
        .await?;
        Ok(())
    }
}

#[derive(Queueable)]
pub struct SendCampaignDelivery {
    pub delivery_id: i64,
}

#[job]
impl SendCampaignDelivery {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(mut delivery) = CampaignDelivery::find(self.delivery_id).await? else {
            return Ok(());
        };
        if delivery.status == "sent" {
            return Ok(());
        }
        let Some(campaign) = NewsletterCampaign::find(delivery.newsletter_campaign_id).await? else {
            return Ok(());
        };
        let Some(subscriber) = NewsletterSubscriber::find(delivery.newsletter_subscriber_id).await? else {
            return Ok(());
        };
        if subscriber.status != "subscribed" {
            update!(delivery {
                status: "failed".to_string()
            })
            .await?;
            return Ok(());
        }
        let result = mail::to(&subscriber.email)
            .send(NewsletterCampaignEmail {
                subject_line: campaign.subject.clone(),
                name: subscriber
                    .name
                    .clone()
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or_else(|| "there".to_string()),
                body: campaign.body.clone(),
                click_url: url::to(&format!("/newsletter/track/{}/click", delivery.token)),
                open_url: url::to(&format!("/newsletter/track/{}/open", delivery.token)),
                unsubscribe_url: url::to(&format!("/newsletter/unsubscribe/{}", subscriber.unsubscribe_token)),
            })
            .await;
        match result {
            Ok(_) => {
                update!(delivery {
                    status: "sent".to_string(),
                    sent_at: Some(laravel::now().timestamp()),
                })
                .await?;
                Ok(())
            }
            Err(error) => {
                let _ = update!(delivery {
                    status: "failed".to_string()
                })
                .await;
                Err(error)
            }
        }
    }
}

/// Dispatch campaigns whose scheduled time has arrived. Called hourly by
/// the framework scheduler; also directly testable.
pub async fn send_due_campaigns() -> laravel::Result<i64> {
    let campaigns = NewsletterCampaign::query()
        .filter(NewsletterCampaign::status.eq("queued".to_string()))
        .get()
        .await?;
    let mut dispatched = 0;
    for campaign in campaigns {
        let due = campaign
            .scheduled_at
            .as_ref()
            .map(|at| !laravel::time::Dates::is_future(at))
            .unwrap_or(true);
        if due {
            SendNewsletterCampaign {
                campaign_id: campaign.id,
            }
            .dispatch()
            .await?;
            dispatched += 1;
        }
    }
    Ok(dispatched)
}

/// Deliver one queued webhook. Signing, retries with backoff and the
/// destination policy come from the facade `webhook` sender, which
/// waits between attempts — hence a queued job, never inline. The
/// outcome is recorded on the delivery row; a failed delivery is not
/// a failed job, so the store action that raised the event (and, in
/// tests, the sync queue) never sees the receiver's failure.
#[derive(Queueable)]
pub struct DeliverWebhook {
    pub delivery_id: i64,
}

#[job]
impl DeliverWebhook {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(mut delivery) = WebhookDelivery::find(self.delivery_id).await? else {
            return Ok(());
        };
        if delivery.status == "delivered" {
            return Ok(());
        }
        let Some(endpoint) = WebhookEndpoint::find(delivery.webhook_endpoint_id).await? else {
            return Ok(());
        };
        if !endpoint.is_active {
            update!(delivery {
                status: "failed".to_string(),
                error: Some("Endpoint is inactive.".to_string()),
                last_attempt_at: Some(laravel::now().timestamp()),
            })
            .await?;
            return Ok(());
        }

        let payload: serde_json::Value =
            serde_json::from_str(&delivery.payload).unwrap_or_else(|_| serde_json::json!({}));
        let result = async {
            let webhooks = laravel::resolve::<rupirate::webhook::send::Webhooks>().await?;
            let secret = rupirate::webhook::SigningSecret::new(endpoint.secret.clone())
                .map_err(|error| laravel::Error::msg(error.to_string()))?;
            let call = rupirate::webhook::send::WebhookCall::new(endpoint.url.clone(), &payload)
                .map_err(|error| laravel::Error::msg(error.to_string()))?
                .event(delivery.event.clone())
                .id(delivery.delivery_id.clone())
                .secret(secret);
            Ok::<_, laravel::Error>(webhooks.send(call).await)
        }
        .await;

        match result {
            Ok(Ok(report)) => {
                update!(delivery {
                    status: "delivered".to_string(),
                    attempts: i64::from(report.attempts),
                    response_status: Some(i64::from(report.status)),
                    error: None::<String>,
                    last_attempt_at: Some(laravel::now().timestamp()),
                })
                .await?;
            }
            Ok(Err(error)) => {
                let (attempts, response_status) = match &error {
                    rupirate::webhook::WebhookError::DeliveryFailed { attempts, status, .. } => {
                        (i64::from(*attempts), status.map(i64::from))
                    }
                    _ => (0, None),
                };
                update!(delivery {
                    status: "failed".to_string(),
                    attempts,
                    response_status,
                    error: Some(error.to_string()),
                    last_attempt_at: Some(laravel::now().timestamp()),
                })
                .await?;
            }
            Err(error) => {
                update!(delivery {
                    status: "failed".to_string(),
                    error: Some(error.to_string()),
                    last_attempt_at: Some(laravel::now().timestamp()),
                })
                .await?;
            }
        }
        Ok(())
    }
}

/// Queued product import for large files. The upload is kept on the
/// private disk until the run finishes, then removed.
#[derive(Queueable)]
pub struct ImportProducts {
    pub import_run_id: i64,
}

#[job]
impl ImportProducts {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(run) = crate::models::ImportRun::find(self.import_run_id).await? else {
            return Ok(());
        };
        if run.status == "completed" {
            return Ok(());
        }
        let Some(path) = run.stored_path.clone() else {
            return Ok(());
        };
        let bytes = laravel::storage::get_with_limit(&path, 32 * 1024 * 1024).await?;
        crate::operations::execute_import(&run, &bytes).await?;
        let _ = laravel::storage::delete(&path).await;
        crate::models::ImportRun::query()
            .filter(crate::models::ImportRun::id.eq(run.id))
            .update()
            .stored_path(None::<String>)
            .await?;
        Ok(())
    }
}
