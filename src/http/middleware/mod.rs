mod handle_inertia_requests;
mod populate_sitemap;
mod url_rewrites;

use laravel::http::{Next, middleware};
use laravel::prelude::*;
use rupirate::response_cache::DoNotCache;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use populate_sitemap::fill_sitemap;
pub use url_rewrites::apply_url_rewrites;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

/// Signed-in surfaces must never enter the shared response cache: the
/// cache key is method + URL, so a cached admin/account page could be
/// served to the next visitor. Public storefront pages still cache.
#[middleware]
pub async fn private_no_cache(mut request: Request, next: Next) -> Response {
    let path = request.path();
    let private = [
        "/admin",
        "/account",
        "/seller",
        "/checkout",
        "/cart",
        "/login",
        "/register",
        "/forgot-password",
        "/reset-password",
        "/two-factor",
        "/auth/",
    ]
    .iter()
    .any(|prefix| {
        let prefix = prefix.trim_end_matches('/');
        path == prefix || path.starts_with(&format!("{prefix}/"))
    })
    // Product and seller detail pages carry approval/suspension state:
    // a shared-cache copy would keep a suspended seller (or a product
    // sent back for approval) selling until the TTL expires.
    || path.starts_with("/products/")
    || path.starts_with("/sellers/");
    // A theme preview is per-session; it must never enter the shared
    // cache or guests would see the previewed theme.
    let preview = request
        .session()
        .ok()
        .and_then(|session| session.get::<String>("theme_preview"))
        .is_some();
    let private = private || preview;
    if private {
        request.extensions_mut().insert(DoNotCache);
    }
    let response = next.run(request).await;
    if private {
        // cache_response runs outermost, so the veto must also travel on
        // the response or the signed-in page would be stored and later
        // served to a guest.
        let mut http_response = response.into_http();
        http_response.extensions_mut().insert(DoNotCache);
        return Response::from_http(http_response);
    }
    response
}
