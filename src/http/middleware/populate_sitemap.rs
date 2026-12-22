use laravel::container::Inject;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use rupirate::sitemap::{Changefreq, Sitemap, Url};

use crate::models::{Category, Product};

/// Populate the shared rupirate-sitemap service with active product and
/// category URLs just before the package's own `/sitemap.xml` route serves
/// it. The package dedupes by URL, so repeat requests are cheap; it has no
/// removal API, so a deactivated product's URL can linger until restart.
#[middleware]
pub async fn fill_sitemap(sitemap: Inject<Sitemap>, request: Request, next: Next) -> Response {
    if request.path() == "/sitemap.xml" {
        sitemap.add_url_mut("/");
        sitemap.add_url_mut("/products");
        if let Ok(products) = Product::query()
            .filter(Product::is_active.eq(true) & Product::approval_status.eq("approved".to_string()))
            .order_by(Product::slug.asc())
            .get()
            .await
        {
            for product in products {
                sitemap.add_mut(
                    Url::new(format!("{}/products/{}", sitemap.base_url(), product.slug))
                        .changefreq(Changefreq::Weekly)
                        .priority(0.8),
                );
            }
        }
        if let Ok(categories) = Category::query()
            .filter(Category::is_active.eq(true))
            .order_by(Category::slug.asc())
            .get()
            .await
        {
            for category in categories {
                sitemap.add_mut(
                    Url::new(format!("{}/categories/{}", sitemap.base_url(), category.slug))
                        .changefreq(Changefreq::Weekly)
                        .priority(0.6),
                );
            }
        }
    }
    next.run(request).await
}
