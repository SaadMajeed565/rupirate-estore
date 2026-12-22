use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::marketing;
use crate::store_context;

/// CMS page for the slug wins over the built-in copy, so merchants can
/// edit About/Contact/Shipping without a deploy.
async fn page(request: &Request, slug: &str, title: &str, lead: &str, body: &str) -> Page {
    let context = store_context::resolve(request).await;
    if let Some(cms) = marketing::cms_page(
        slug,
        context.channel.as_ref().map(|channel| channel.id),
        &context.locale_code,
    )
    .await
    {
        return inertia::render(
            "Pages/Show",
            props! {
                "page.title" => cms.title,
                "page.lead" => cms.lead.unwrap_or_default(),
                "page.body" => cms.body,
            },
        );
    }
    inertia::render(
        "Pages/Show",
        props! {
            "page.title" => title.to_string(),
            "page.lead" => lead.to_string(),
            "page.body" => body.to_string()
        },
    )
}

pub async fn about(request: Request) -> Page {
    page(&request, "about", "About", "A modern store built with Laravel Rust.", "We curate everyday essentials with a focus on quality, calm design, and products that last. Our store is built as a fast, secure monolith powered by Laravel Rust and Inertia.").await
}

pub async fn contact(request: Request) -> Page {
    page(&request, "contact", "Contact", "We\u{2019}re here to help.", "For order questions, returns, or product help, email support@ruststore.local. We usually reply within 1 business day.").await
}

pub async fn shipping_returns(request: Request) -> Page {
    page(&request, "shipping-returns", "Shipping & Returns", "Simple, transparent delivery.", "Orders over $75 ship free. Standard shipping is a flat rate for smaller orders. If something isn\u{2019}t right, you can return unused items within 30 days of delivery.").await
}
