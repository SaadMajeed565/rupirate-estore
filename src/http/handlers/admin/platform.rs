//! Admin CRUD for channels, locales, currencies and tax (Phase 2a).
//! Locale tags/direction via rupirate-localization, exchange-rate parsing
//! via rupirate-money; the records themselves are store domain.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use rupirate::localization::Locale;

use crate::http::handlers::admin::ensure_permission;
use crate::models::{
    Category, CategoryTranslation, Channel, Product, ProductTranslation, StoreCurrency, StoreLocale, TaxCategory,
    TaxRate, User,
};
use crate::store_context;

fn default_true() -> bool {
    true
}

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

// ---------- Channels ----------

#[laravel::input]
#[validate(authenticated)]
pub struct ChannelForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(100))]
    pub code: String,
    #[validate(max_length(255))]
    pub hostname: Option<String>,
    #[validate(max_length(35))]
    pub default_locale_code: Option<String>,
    #[validate(max_length(3))]
    pub default_currency_code: Option<String>,
    pub root_category_id: Option<i64>,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn normalize_hostname(value: Option<String>) -> Option<String> {
    clean(value).map(|host| {
        host.trim_start_matches("https://")
            .trim_start_matches("http://")
            .split('/')
            .next()
            .unwrap_or_default()
            .split(':')
            .next()
            .unwrap_or_default()
            .to_lowercase()
    })
}

async fn channel_form_props(channel: Option<Channel>) -> laravel::Result<Page> {
    store_context::ensure_defaults().await;
    let categories = Category::query()
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let locales = store_context::active_locales().await;
    let currencies = store_context::active_currencies().await;
    let page = if channel.is_some() {
        "Admin/Channels/Edit"
    } else {
        "Admin/Channels/Create"
    };
    Ok(inertia::render(
        page,
        props! { channel, categories, locales, currencies },
    ))
}

pub async fn channels_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    store_context::ensure_defaults().await;
    let channels = Channel::query()
        .order_by(Channel::is_default.desc())
        .order_by(Channel::name.asc())
        .paginate(15)
        .await?
        .with_query_string();
    Ok(inertia::render("Admin/Channels/Index", props! { channels }))
}

pub async fn channels_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    channel_form_props(None).await
}

async fn clear_default_channel(except_id: Option<i64>) -> laravel::Result<()> {
    let mut query = Channel::query().filter(Channel::is_default.eq(true));
    if let Some(id) = except_id {
        query = query.filter(Channel::id.ne(id));
    }
    query.update().is_default(false).await?;
    Ok(())
}

pub async fn channels_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ChannelForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    if Channel::query()
        .filter(Channel::code.eq(input.code.clone()))
        .exists()
        .await?
    {
        invalid!(code => "A channel with this code already exists.");
    }
    if input.is_default {
        clear_default_channel(None).await?;
    }
    let _ = create!(Channel {
        name: input.name,
        code: input.code,
        hostname: normalize_hostname(input.hostname),
        default_locale_code: clean(input.default_locale_code),
        default_currency_code: clean(input.default_currency_code).map(|code| code.to_uppercase()),
        root_category_id: input.root_category_id,
        is_default: input.is_default,
        is_active: input.is_active,
    })
    .await?;
    Ok(Redirect::to("/admin/channels").with("status", "Channel created."))
}

pub async fn channels_edit(Authenticated(user): Authenticated<User>, channel: Channel) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    channel_form_props(Some(channel)).await
}

pub async fn channels_update(
    Authenticated(user): Authenticated<User>,
    mut channel: Channel,
    Valid(input): Valid<ChannelForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    if Channel::query()
        .filter(Channel::code.eq(input.code.clone()) & Channel::id.ne(channel.id))
        .exists()
        .await?
    {
        invalid!(code => "A channel with this code already exists.");
    }
    if input.is_default {
        clear_default_channel(Some(channel.id)).await?;
    }
    let name = input.name;
    let code = input.code;
    let hostname = normalize_hostname(input.hostname);
    let default_locale_code = clean(input.default_locale_code);
    let default_currency_code = clean(input.default_currency_code).map(|code| code.to_uppercase());
    let root_category_id = input.root_category_id;
    let is_default = input.is_default;
    let is_active = input.is_active;
    laravel::model::update!(channel {
        name,
        code,
        hostname,
        default_locale_code,
        default_currency_code,
        root_category_id,
        is_default,
        is_active
    })
    .await?;
    Ok(Redirect::to(format!("/admin/channels/{}/edit", channel.id)).with("status", "Channel updated."))
}

pub async fn channels_destroy(Authenticated(user): Authenticated<User>, channel: Channel) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    if channel.is_default {
        return Ok(Redirect::to("/admin/channels")
            .with("status", "Make another channel the default before deleting this one."));
    }
    channel.delete().await?;
    Ok(Redirect::to("/admin/channels").with("status", "Channel deleted."))
}

// ---------- Locales ----------

#[laravel::input]
#[validate(authenticated)]
pub struct LocaleForm {
    #[validate(required, max_length(35))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
    #[serde(default)]
    pub position: i64,
}

fn parsed_locale(code: &str) -> laravel::Result<Locale> {
    match Locale::parse(code.trim()) {
        Ok(locale) => Ok(locale),
        Err(_) => invalid!(code => "Enter a valid locale code, e.g. en, ur, pt-BR."),
    }
}

pub async fn locales_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    store_context::ensure_defaults().await;
    let locales = StoreLocale::query()
        .order_by(StoreLocale::position.asc())
        .order_by(StoreLocale::code.asc())
        .paginate(15)
        .await?
        .with_query_string();
    Ok(inertia::render("Admin/Locales/Index", props! { locales }))
}

pub async fn locales_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(inertia::render("Admin/Locales/Create", props! {}))
}

async fn clear_default_locale(except_id: Option<i64>) -> laravel::Result<()> {
    let mut query = StoreLocale::query().filter(StoreLocale::is_default.eq(true));
    if let Some(id) = except_id {
        query = query.filter(StoreLocale::id.ne(id));
    }
    query.update().is_default(false).await?;
    Ok(())
}

pub async fn locales_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<LocaleForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    let locale = parsed_locale(&input.code)?;
    let code = locale.as_str().to_string();
    if StoreLocale::query()
        .filter(StoreLocale::code.eq(code.clone()))
        .exists()
        .await?
    {
        invalid!(code => "A locale with this code already exists.");
    }
    if input.is_default {
        clear_default_locale(None).await?;
    }
    let _ = create!(StoreLocale {
        code,
        name: input.name,
        direction: locale.direction().to_string(),
        is_default: input.is_default,
        is_active: input.is_active,
        position: input.position,
    })
    .await?;
    Ok(Redirect::to("/admin/locales").with("status", "Locale created."))
}

pub async fn locales_edit(Authenticated(user): Authenticated<User>, locale: StoreLocale) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(inertia::render("Admin/Locales/Edit", props! { locale }))
}

pub async fn locales_update(
    Authenticated(user): Authenticated<User>,
    mut locale: StoreLocale,
    Valid(input): Valid<LocaleForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    let parsed = parsed_locale(&input.code)?;
    let code = parsed.as_str().to_string();
    if StoreLocale::query()
        .filter(StoreLocale::code.eq(code.clone()) & StoreLocale::id.ne(locale.id))
        .exists()
        .await?
    {
        invalid!(code => "A locale with this code already exists.");
    }
    if input.is_default {
        clear_default_locale(Some(locale.id)).await?;
    }
    let name = input.name;
    let direction = parsed.direction().to_string();
    let is_default = input.is_default;
    let is_active = input.is_active;
    let position = input.position;
    laravel::model::update!(locale {
        code,
        name,
        direction,
        is_default,
        is_active,
        position
    })
    .await?;
    Ok(Redirect::to(format!("/admin/locales/{}/edit", locale.id)).with("status", "Locale updated."))
}

pub async fn locales_destroy(
    Authenticated(user): Authenticated<User>,
    locale: StoreLocale,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    if locale.is_default {
        return Ok(
            Redirect::to("/admin/locales").with("status", "Make another locale the default before deleting this one.")
        );
    }
    ProductTranslation::query()
        .filter(ProductTranslation::locale_code.eq(locale.code.clone()))
        .delete()
        .await?;
    CategoryTranslation::query()
        .filter(CategoryTranslation::locale_code.eq(locale.code.clone()))
        .delete()
        .await?;
    locale.delete().await?;
    Ok(Redirect::to("/admin/locales").with("status", "Locale deleted."))
}

// ---------- Currencies ----------

#[laravel::input]
#[validate(authenticated)]
pub struct CurrencyForm {
    #[validate(required, max_length(3))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(10))]
    pub symbol: String,
    #[validate(required, max_length(30))]
    pub exchange_rate: String,
    #[serde(default)]
    pub is_base: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
    #[serde(default)]
    pub position: i64,
}

fn checked_rate(input: &CurrencyForm) -> laravel::Result<String> {
    if input.is_base {
        return Ok("1".to_string());
    }
    let rate = input.exchange_rate.trim().to_string();
    if !store_context::valid_exchange_rate(&rate) {
        invalid!(exchange_rate => "Enter a positive decimal rate, e.g. 0.92 or 278.5.");
    }
    Ok(rate)
}

pub async fn currencies_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    store_context::ensure_defaults().await;
    let currencies = StoreCurrency::query()
        .order_by(StoreCurrency::position.asc())
        .order_by(StoreCurrency::code.asc())
        .paginate(15)
        .await?
        .with_query_string();
    Ok(inertia::render("Admin/Currencies/Index", props! { currencies }))
}

pub async fn currencies_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(inertia::render("Admin/Currencies/Create", props! {}))
}

async fn clear_base_currency(except_id: Option<i64>) -> laravel::Result<()> {
    let mut query = StoreCurrency::query().filter(StoreCurrency::is_base.eq(true));
    if let Some(id) = except_id {
        query = query.filter(StoreCurrency::id.ne(id));
    }
    query.update().is_base(false).await?;
    Ok(())
}

pub async fn currencies_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CurrencyForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    let code = input.code.trim().to_uppercase();
    if StoreCurrency::query()
        .filter(StoreCurrency::code.eq(code.clone()))
        .exists()
        .await?
    {
        invalid!(code => "A currency with this code already exists.");
    }
    let exchange_rate = checked_rate(&input)?;
    if input.is_base {
        clear_base_currency(None).await?;
    }
    let _ = create!(StoreCurrency {
        code,
        name: input.name,
        symbol: input.symbol,
        exchange_rate,
        is_base: input.is_base,
        is_active: input.is_active,
        position: input.position,
    })
    .await?;
    Ok(Redirect::to("/admin/currencies").with("status", "Currency created."))
}

pub async fn currencies_edit(
    Authenticated(user): Authenticated<User>,
    currency: StoreCurrency,
) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(inertia::render("Admin/Currencies/Edit", props! { currency }))
}

pub async fn currencies_update(
    Authenticated(user): Authenticated<User>,
    mut currency: StoreCurrency,
    Valid(input): Valid<CurrencyForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    let code = input.code.trim().to_uppercase();
    if StoreCurrency::query()
        .filter(StoreCurrency::code.eq(code.clone()) & StoreCurrency::id.ne(currency.id))
        .exists()
        .await?
    {
        invalid!(code => "A currency with this code already exists.");
    }
    let exchange_rate = checked_rate(&input)?;
    if input.is_base {
        clear_base_currency(Some(currency.id)).await?;
    }
    let name = input.name;
    let symbol = input.symbol;
    let is_base = input.is_base;
    let is_active = input.is_active;
    let position = input.position;
    laravel::model::update!(currency {
        code,
        name,
        symbol,
        exchange_rate,
        is_base,
        is_active,
        position
    })
    .await?;
    Ok(Redirect::to(format!("/admin/currencies/{}/edit", currency.id)).with("status", "Currency updated."))
}

pub async fn currencies_destroy(
    Authenticated(user): Authenticated<User>,
    currency: StoreCurrency,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    if currency.is_base {
        return Ok(Redirect::to("/admin/currencies")
            .with("status", "Make another currency the base before deleting this one."));
    }
    currency.delete().await?;
    Ok(Redirect::to("/admin/currencies").with("status", "Currency deleted."))
}

// ---------- Tax categories & rates ----------

#[laravel::input]
#[validate(authenticated)]
pub struct TaxCategoryForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(100))]
    pub code: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    #[serde(default)]
    pub rates: Vec<TaxRateInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TaxRateInput {
    #[validate(max_length(255))]
    pub name: Option<String>,
    /// Percent as decimal text, e.g. "8.25".
    #[validate(max_length(20))]
    pub percent: Option<String>,
    #[validate(max_length(80))]
    pub country: Option<String>,
    #[validate(max_length(120))]
    pub state: Option<String>,
    #[validate(max_length(30))]
    pub postcode: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

/// "8.25" -> 825 basis points, exact decimal parsing, no floats.
fn percent_to_basis_points(percent: &str) -> Option<i64> {
    let percent = percent.trim().trim_end_matches('%').trim();
    if percent.is_empty() {
        return None;
    }
    let (whole, fraction) = match percent.split_once('.') {
        Some((whole, fraction)) => (whole, fraction),
        None => (percent, ""),
    };
    if fraction.len() > 2 || !whole.chars().all(|c| c.is_ascii_digit()) || !fraction.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let whole: i64 = whole.parse().ok()?;
    let fraction: i64 = format!("{fraction:0<2}").parse().ok()?;
    Some(whole * 100 + fraction)
}

async fn sync_tax_rates(tax_category_id: i64, rates: Vec<TaxRateInput>) -> laravel::Result<()> {
    TaxRate::query()
        .filter(TaxRate::tax_category_id.eq(tax_category_id))
        .delete()
        .await?;
    let mut position = 0;
    for rate in rates {
        let Some(name) = clean(rate.name) else { continue };
        let Some(percent) = rate.percent.as_deref() else {
            continue;
        };
        let Some(percent_basis_points) = percent_to_basis_points(percent) else {
            invalid!(rates => "Tax percents must be numbers like 8.25 (at most two decimals).");
        };
        let _ = create!(TaxRate {
            tax_category_id,
            name,
            percent_basis_points,
            country: clean(rate.country).map(|country| country.to_uppercase()),
            state: clean(rate.state),
            postcode: clean(rate.postcode),
            is_active: rate.is_active,
            position,
        })
        .await?;
        position += 1;
    }
    Ok(())
}

pub async fn tax_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    let tax_categories = TaxCategory::query()
        .order_by(TaxCategory::name.asc())
        .paginate(15)
        .await?
        .with_query_string();
    Ok(inertia::render(
        "Admin/Tax/Index",
        props! { taxCategories => tax_categories },
    ))
}

pub async fn tax_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(inertia::render("Admin/Tax/Create", props! {}))
}

pub async fn tax_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<TaxCategoryForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    if TaxCategory::query()
        .filter(TaxCategory::code.eq(input.code.clone()))
        .exists()
        .await?
    {
        invalid!(code => "A tax category with this code already exists.");
    }
    let category = create!(TaxCategory {
        name: input.name,
        code: input.code,
        description: clean(input.description),
    })
    .await?;
    sync_tax_rates(category.id, input.rates).await?;
    Ok(Redirect::to("/admin/tax").with("status", "Tax category created."))
}

pub async fn tax_edit(Authenticated(user): Authenticated<User>, tax_category: TaxCategory) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    let rates = TaxRate::query()
        .filter(TaxRate::tax_category_id.eq(tax_category.id))
        .order_by(TaxRate::position.asc())
        .get()
        .await
        .unwrap_or_default();
    Ok(inertia::render(
        "Admin/Tax/Edit",
        props! { taxCategory => tax_category, rates },
    ))
}

pub async fn tax_update(
    Authenticated(user): Authenticated<User>,
    mut tax_category: TaxCategory,
    Valid(input): Valid<TaxCategoryForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    if TaxCategory::query()
        .filter(TaxCategory::code.eq(input.code.clone()) & TaxCategory::id.ne(tax_category.id))
        .exists()
        .await?
    {
        invalid!(code => "A tax category with this code already exists.");
    }
    let name = input.name;
    let code = input.code;
    let description = clean(input.description);
    laravel::model::update!(tax_category {
        name,
        code,
        description
    })
    .await?;
    sync_tax_rates(tax_category.id, input.rates).await?;
    Ok(Redirect::to(format!("/admin/tax/{}/edit", tax_category.id)).with("status", "Tax category updated."))
}

pub async fn tax_destroy(
    Authenticated(user): Authenticated<User>,
    tax_category: TaxCategory,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    Product::query()
        .filter(Product::tax_category_id.eq(tax_category.id))
        .update()
        .tax_category_id(None::<i64>)
        .await?;
    tax_category.delete().await?;
    Ok(Redirect::to("/admin/tax").with("status", "Tax category deleted."))
}
