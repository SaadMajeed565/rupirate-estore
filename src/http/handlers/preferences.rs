use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::store_context;

#[laravel::input]
#[validate(anyone)]
pub struct PreferencesForm {
    #[validate(max_length(35))]
    pub locale_code: Option<String>,
    #[validate(max_length(3))]
    pub currency_code: Option<String>,
    #[validate(max_length(500))]
    pub redirect_to: Option<String>,
}

/// Storefront locale/currency switcher: choices live in the session and are
/// validated against the active locales/currencies.
pub async fn update(input: ValidRequest<PreferencesForm>) -> laravel::Result<Redirect> {
    let request = input.request();
    store_context::ensure_defaults().await;

    if let Ok(session) = request.session() {
        if let Some(code) = input.locale_code.as_deref().filter(|code| !code.trim().is_empty()) {
            let locales = store_context::active_locales().await;
            if let Some(locale) = locales
                .iter()
                .find(|locale| locale.code.eq_ignore_ascii_case(code.trim()))
            {
                session.put("locale_code", locale.code.clone());
            }
        }
        if let Some(code) = input.currency_code.as_deref().filter(|code| !code.trim().is_empty()) {
            let currencies = store_context::active_currencies().await;
            if let Some(currency) = currencies
                .iter()
                .find(|currency| currency.code.eq_ignore_ascii_case(code.trim()))
            {
                session.put("currency_code", currency.code.clone());
            }
        }
    }

    let target = input
        .redirect_to
        .as_deref()
        .filter(|target| target.starts_with('/') && !target.starts_with("//"))
        .unwrap_or("/");
    Ok(Redirect::to(target))
}
