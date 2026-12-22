use laravel::head::{self, Head};
use laravel::http::Response;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::marketing;
use crate::models::{CampaignDelivery, NewsletterCampaign, NewsletterSubscriber};
use crate::store_context;

pub async fn cms_page(Params(slug): Params<String>, request: Request) -> laravel::Result<Page> {
    let context = store_context::resolve(&request).await;
    let Some(page) = marketing::cms_page(
        &slug,
        context.channel.as_ref().map(|channel| channel.id),
        &context.locale_code,
    )
    .await
    else {
        laravel::abort!(404);
    };
    let mut head = Head::new()
        .title(page.meta_title.as_deref().unwrap_or(&page.title))
        .canonical();
    if let Some(description) = page
        .meta_description
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .or(page.lead.as_deref())
    {
        head = head.description(description);
    }
    if let Some(keywords) = page.meta_keywords.as_deref().filter(|value| !value.trim().is_empty()) {
        head = head.meta("keywords", keywords);
    }
    head::merge(head);
    Ok(inertia::render(
        "Pages/Show",
        props! {
            "page.title" => page.title,
            "page.lead" => page.lead.unwrap_or_default(),
            "page.body" => page.body,
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct SubscribeForm {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(max_length(120))]
    pub name: Option<String>,
    #[validate(max_length(80))]
    pub source: Option<String>,
    #[validate(max_length(500))]
    pub redirect_to: Option<String>,
}

fn safe_redirect(value: Option<&str>) -> String {
    match value
        .map(str::trim)
        .filter(|value| value.starts_with('/') && !value.starts_with("//"))
    {
        Some(path) => path.to_string(),
        None => "/".to_string(),
    }
}

/// Double opt-in subscribe: a new or previously unsubscribed address goes
/// (back) to pending and must click the emailed confirmation link before
/// any campaign is sent to it.
pub async fn subscribe(input: ValidRequest<SubscribeForm>) -> laravel::Result<Redirect> {
    let request = input.request();
    let redirect_to = safe_redirect(input.redirect_to.as_deref());
    let email = input.email.trim().to_lowercase();
    let existing = NewsletterSubscriber::query()
        .filter(NewsletterSubscriber::email.eq(email.clone()))
        .first()
        .await?;

    let subscriber = match existing {
        Some(subscriber) if subscriber.status == "subscribed" => subscriber,
        Some(mut subscriber) => {
            let confirm_token = marketing::new_token();
            let name = input.name.clone().or_else(|| subscriber.name.clone());
            update!(subscriber {
                name,
                status: "pending".to_string(),
                confirm_token,
                unsubscribed_at: None::<laravel::time::Timestamp>,
            })
            .await?;
            subscriber
        }
        None => {
            create!(NewsletterSubscriber {
                email: email.clone(),
                name: input.name.clone(),
                status: "pending".to_string(),
                confirm_token: marketing::new_token(),
                unsubscribe_token: marketing::new_token(),
                source: input.source.clone(),
            })
            .await?
        }
    };

    if subscriber.status != "subscribed" {
        crate::mail::send_newsletter_confirmation(
            &subscriber.email,
            subscriber.name.as_deref().unwrap_or_default(),
            &subscriber.confirm_token,
        )
        .await?;
    }
    if let Ok(session) = request.session() {
        session.flash(
            "status",
            "Please check your email to confirm your newsletter subscription.",
        );
    }
    Ok(Redirect::to(redirect_to))
}

pub async fn confirm(Params(token): Params<String>) -> laravel::Result<Redirect> {
    let subscriber = NewsletterSubscriber::query()
        .filter(NewsletterSubscriber::confirm_token.eq(token))
        .first()
        .await?;
    let Some(mut subscriber) = subscriber else {
        laravel::abort!(404);
    };
    if subscriber.status != "subscribed" {
        update!(subscriber {
            status: "subscribed".to_string(),
            subscribed_at: Some(laravel::now().timestamp()),
            unsubscribed_at: None::<laravel::time::Timestamp>,
        })
        .await?;
    }
    Ok(Redirect::to("/").with("status", "Thanks — your newsletter subscription is confirmed."))
}

pub async fn unsubscribe(Params(token): Params<String>) -> laravel::Result<Redirect> {
    let subscriber = NewsletterSubscriber::query()
        .filter(NewsletterSubscriber::unsubscribe_token.eq(token))
        .first()
        .await?;
    let Some(mut subscriber) = subscriber else {
        laravel::abort!(404);
    };
    if subscriber.status != "unsubscribed" {
        update!(subscriber {
            status: "unsubscribed".to_string(),
            unsubscribed_at: Some(laravel::now().timestamp()),
        })
        .await?;
    }
    Ok(Redirect::to("/").with("status", "You have been unsubscribed from the newsletter."))
}

async fn delivery_for_token(token: &str) -> Option<CampaignDelivery> {
    CampaignDelivery::query()
        .filter(CampaignDelivery::token.eq(token.to_string()))
        .first()
        .await
        .ok()
        .flatten()
}

pub async fn track_open(Params(token): Params<String>) -> laravel::Result<Response> {
    if let Some(mut delivery) = delivery_for_token(&token).await
        && delivery.opened_at.is_none()
    {
        let campaign_id = delivery.newsletter_campaign_id;
        let _ = update!(delivery {
            opened_at: Some(laravel::now().timestamp())
        })
        .await;
        let _ = NewsletterCampaign::query()
            .filter(NewsletterCampaign::id.eq(campaign_id))
            .increment(NewsletterCampaign::open_count, 1)
            .await;
    }
    // 1x1 transparent GIF.
    let pixel: Vec<u8> = vec![
        0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 0x01, 0x00, 0x01, 0x00, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff, 0x21, 0xf9, 0x04, 0x01, 0x00, 0x00, 0x00, 0x00, 0x2c, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00,
        0x00, 0x02, 0x02, 0x44, 0x01, 0x00, 0x3b,
    ];
    Ok(Response::new(pixel).with_header("Content-Type", "image/gif"))
}

#[laravel::query]
pub struct TrackClickQuery {
    pub to: Option<String>,
}

pub async fn track_click(
    Params(token): Params<String>,
    Query(query): Query<TrackClickQuery>,
) -> laravel::Result<Redirect> {
    if let Some(mut delivery) = delivery_for_token(&token).await
        && delivery.clicked_at.is_none()
    {
        let campaign_id = delivery.newsletter_campaign_id;
        let _ = update!(delivery {
            clicked_at: Some(laravel::now().timestamp())
        })
        .await;
        let _ = NewsletterCampaign::query()
            .filter(NewsletterCampaign::id.eq(campaign_id))
            .increment(NewsletterCampaign::click_count, 1)
            .await;
    }
    Ok(Redirect::to(safe_redirect(query.to.as_deref())))
}
