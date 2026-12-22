use laravel::http::Response;
use laravel::url;
use rupirate::feed::{Feed, FeedItem};
use rupirate::image::og::OgImage;
use rupirate::robots_txt::RobotsTxtBuilder;

use crate::models::Product;

pub async fn robots() -> Response {
    let body = RobotsTxtBuilder::new()
        .group("*")
        .allow("/")
        .done()
        .sitemap(url::to("/sitemap.xml"))
        .build();
    Response::new(body).with_header("Content-Type", "text/plain; charset=utf-8")
}

pub async fn feed() -> Response {
    let products = Product::query()
        .filter(Product::is_active.eq(true) & Product::approval_status.eq("approved".to_string()))
        .order_by(Product::created_at.desc())
        .limit(50)
        .get()
        .await
        .unwrap_or_default();
    let base = url::to("/");
    let mut feed = Feed::new("products", "Rust Store - Products", &base).feed_url(url::to("/feed/products"));
    for p in products {
        let path = format!("/products/{}", p.slug);
        let mut item = FeedItem::new(url::to(&path), p.name.clone(), url::to(&path));
        if let Some(desc) = p.description.clone() {
            item = item.summary(desc);
        }
        feed = feed.item(item);
    }
    match feed.to_rss() {
        Ok(xml) => Response::new(xml).with_header("Content-Type", "application/rss+xml; charset=utf-8"),
        Err(error) => {
            eprintln!("feed render failed: {error:?}");
            Response::new("Feed unavailable").with_status(500)
        }
    }
}

pub async fn product_og(product: Product) -> Response {
    let subtitle = product.description.clone().unwrap_or_else(|| "Rust Store".to_string());
    let png = OgImage::new().title(product.name).subtitle(subtitle).render();
    match png {
        Ok(bytes) => Response::new(bytes).with_header("Content-Type", "image/png"),
        Err(_) => Response::new("OG image unavailable").with_status(500),
    }
}
