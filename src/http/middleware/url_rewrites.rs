use laravel::http::{Method, Next, StatusCode, middleware};
use laravel::prelude::*;

use crate::marketing;

/// URL rewrites: only consulted when the request would otherwise 404, so a
/// rewrite can never shadow a live route (e.g. a product that later takes
/// an old slug). Admin redirects and automatic slug-change history both
/// live in `url_rewrites`.
#[middleware]
pub async fn apply_url_rewrites(request: Request, next: Next) -> Response {
    let is_get = request.method() == Method::GET;
    let path = request.path().to_string();
    let response = next.run(request).await;
    if !is_get || response.status() != StatusCode::NOT_FOUND {
        return response;
    }
    let Some(rewrite) = marketing::find_rewrite(&path).await else {
        return response;
    };
    // find_rewrite already counted the hit.
    let redirect = if rewrite.status_code == 301 {
        Redirect::to(rewrite.target_path.clone()).permanent()
    } else {
        Redirect::to(rewrite.target_path.clone())
    };
    Response::new(redirect)
}
