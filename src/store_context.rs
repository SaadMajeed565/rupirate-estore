//! Storefront context: current channel, locale and display currency, plus
//! money conversion and tax calculation.
//!
//! Built-ins/packages first: locale parsing, direction and Accept-Language
//! negotiation come from `rupirate-localization`; conversion and ratio math
//! (tax) from `rupirate-money` (integer minor units, exact decimal exchange
//! rates, half-up rounding to the target currency's minor unit). Only the
//! store-domain records (channels, locales, currencies, tax tables) and
//! their resolution order live here.
//!
//! Money rule: base-currency integer cents are the source of truth. Display
//! amounts are converted with the currency's exchange rate (units of the
//! display currency per 1 base unit, stored as decimal text) and rounded
//! half-up to the display currency's minor unit.

use std::collections::HashSet;

use laravel::model::create;
use laravel::prelude::*;
use rupirate::localization::{Locale, LocaleNegotiator};
use rupirate::money::{Currency, ExchangeRate, Money, RoundingMode};

use crate::models::{
    Category, CategoryTranslation, Channel, ChannelCategory, ChannelProduct, Product, ProductTranslation,
    StoreCurrency, StoreLocale, StoreSetting, TaxRate,
};

#[derive(Clone)]
pub struct StoreContext {
    pub channel: Option<Channel>,
    pub locale_code: String,
    pub direction: String,
    pub locales: Vec<StoreLocale>,
    pub currencies: Vec<StoreCurrency>,
    pub base_currency: StoreCurrency,
    pub currency: StoreCurrency,
}

impl StoreContext {
    pub fn convert(&self, base_cents: i64) -> i64 {
        convert_cents(base_cents, &self.base_currency, &self.currency)
    }

    pub fn exchange_rate(&self) -> String {
        self.currency.exchange_rate.clone()
    }
}

/// Seed the default locale/currency/channel once, so a fresh store sells
/// exactly as before this phase.
pub async fn ensure_defaults() {
    if !StoreLocale::query()
        .filter(StoreLocale::is_default.eq(true))
        .exists()
        .await
        .unwrap_or(false)
        && StoreLocale::query().count().await.unwrap_or(0) == 0
    {
        let _ = create!(StoreLocale {
            code: "en".to_string(),
            name: "English".to_string(),
            direction: "ltr".to_string(),
            is_default: true,
            is_active: true,
            position: 0_i64,
        })
        .await;
    }
    if !StoreCurrency::query()
        .filter(StoreCurrency::is_base.eq(true))
        .exists()
        .await
        .unwrap_or(false)
    {
        let code = StoreSetting::currency().await;
        let _ = create!(StoreCurrency {
            code: code.clone(),
            name: code.clone(),
            symbol: code,
            exchange_rate: "1".to_string(),
            is_base: true,
            is_active: true,
            position: 0_i64,
        })
        .await;
    }
    if !Channel::query()
        .filter(Channel::is_default.eq(true))
        .exists()
        .await
        .unwrap_or(false)
    {
        let _ = create!(Channel {
            name: "Default".to_string(),
            code: "default".to_string(),
            hostname: None::<String>,
            default_locale_code: Some("en".to_string()),
            default_currency_code: None::<String>,
            root_category_id: None::<i64>,
            is_default: true,
            is_active: true,
        })
        .await;
    }
}

pub async fn active_locales() -> Vec<StoreLocale> {
    StoreLocale::query()
        .filter(StoreLocale::is_active.eq(true))
        .order_by(StoreLocale::position.asc())
        .order_by(StoreLocale::code.asc())
        .get()
        .await
        .unwrap_or_default()
}

pub async fn active_currencies() -> Vec<StoreCurrency> {
    StoreCurrency::query()
        .filter(StoreCurrency::is_active.eq(true))
        .order_by(StoreCurrency::position.asc())
        .order_by(StoreCurrency::code.asc())
        .get()
        .await
        .unwrap_or_default()
}

pub async fn base_currency(currencies: &[StoreCurrency]) -> StoreCurrency {
    if let Some(base) = currencies.iter().find(|currency| currency.is_base) {
        return base.clone();
    }
    let code = StoreSetting::currency().await;
    currencies
        .iter()
        .find(|currency| currency.code.eq_ignore_ascii_case(&code))
        .cloned()
        .or_else(|| currencies.first().cloned())
        .expect("ensure_defaults seeds a base currency")
}

/// Channel for this request: hostname match (port ignored), else the
/// default channel, else the first active channel.
pub async fn resolve_channel(request: &Request) -> Option<Channel> {
    let channels = Channel::query()
        .filter(Channel::is_active.eq(true))
        .order_by(Channel::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let host = request
        .header("host")
        .map(|host| host.split(':').next().unwrap_or_default().trim().to_lowercase())
        .filter(|host| !host.is_empty());
    if let Some(host) = host
        && let Some(channel) = channels.iter().find(|channel| {
            channel
                .hostname
                .as_deref()
                .map(|hostname| hostname.trim().to_lowercase() == host)
                .unwrap_or(false)
        })
    {
        return Some(channel.clone());
    }
    channels
        .iter()
        .find(|channel| channel.is_default)
        .cloned()
        .or_else(|| channels.into_iter().next())
}

fn session_value(request: &Request, key: &str) -> Option<String> {
    request
        .session()
        .ok()
        .and_then(|session| session.get::<String>(key))
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// Resolve channel + locale + display currency for a storefront request.
/// Locale: session choice, then channel default, then Accept-Language
/// negotiation (rupirate-localization), then the default locale.
/// Currency: session choice, then channel default, then the base currency.
pub async fn resolve(request: &Request) -> StoreContext {
    ensure_defaults().await;
    let channel = resolve_channel(request).await;
    let locales = active_locales().await;
    let currencies = active_currencies().await;
    let base = base_currency(&currencies).await;

    let default_locale = locales
        .iter()
        .find(|locale| locale.is_default)
        .cloned()
        .or_else(|| locales.first().cloned())
        .expect("ensure_defaults seeds a default locale");

    let mut locale = session_value(request, "locale_code")
        .and_then(|code| {
            locales
                .iter()
                .find(|locale| locale.code.eq_ignore_ascii_case(&code))
                .cloned()
        })
        .or_else(|| {
            channel
                .as_ref()
                .and_then(|channel| channel.default_locale_code.clone())
                .and_then(|code| {
                    locales
                        .iter()
                        .find(|locale| locale.code.eq_ignore_ascii_case(&code))
                        .cloned()
                })
        });

    if locale.is_none() {
        let supported: Vec<Locale> = locales
            .iter()
            .filter_map(|locale| Locale::parse(&locale.code).ok())
            .collect();
        if let Ok(default) = Locale::parse(&default_locale.code)
            && let Ok(negotiator) = LocaleNegotiator::new(supported, default)
            && let Some(negotiated) = negotiator.from_accept_language(request.header("accept-language"))
        {
            locale = locales
                .iter()
                .find(|candidate| candidate.code.eq_ignore_ascii_case(negotiated.as_str()))
                .cloned();
        }
    }
    let locale = locale.unwrap_or(default_locale);
    let direction = Locale::parse(&locale.code)
        .map(|parsed| parsed.direction().to_string())
        .unwrap_or_else(|_| locale.direction.clone());

    let currency = session_value(request, "currency_code")
        .and_then(|code| {
            currencies
                .iter()
                .find(|currency| currency.code.eq_ignore_ascii_case(&code))
                .cloned()
        })
        .or_else(|| {
            channel
                .as_ref()
                .and_then(|channel| channel.default_currency_code.clone())
                .and_then(|code| {
                    currencies
                        .iter()
                        .find(|currency| currency.code.eq_ignore_ascii_case(&code))
                        .cloned()
                })
        })
        .unwrap_or_else(|| base.clone());

    StoreContext {
        channel,
        locale_code: locale.code,
        direction,
        locales,
        currencies,
        base_currency: base,
        currency,
    }
}

/// Convert base-currency minor units to the display currency, half-up.
pub fn convert_cents(base_cents: i64, base: &StoreCurrency, target: &StoreCurrency) -> i64 {
    convert_with_rate(base_cents, &base.code, &target.code, &target.exchange_rate)
}

/// Convert with an explicit rate snapshot (order placement).
pub fn convert_with_rate(base_cents: i64, base_code: &str, target_code: &str, rate: &str) -> i64 {
    if base_code.eq_ignore_ascii_case(target_code) {
        return base_cents;
    }
    let base = Currency::from_code(&base_code.to_uppercase())
        .unwrap_or_else(|_| Currency::custom(&base_code.to_uppercase(), 2, base_code).expect("currency code"));
    let target = Currency::from_code(&target_code.to_uppercase())
        .unwrap_or_else(|_| Currency::custom(&target_code.to_uppercase(), 2, target_code).expect("currency code"));
    match ExchangeRate::from_decimal_str(base.clone(), target, rate) {
        Ok(rate) => rate
            .convert(&Money::from_minor(base_cents, base), RoundingMode::HalfUp)
            .map(|money| money.minor())
            .unwrap_or(base_cents),
        Err(_) => base_cents,
    }
}

/// Validate an exchange-rate decimal string exactly as rupirate-money parses it.
pub fn valid_exchange_rate(rate: &str) -> bool {
    let usd = Currency::from_code("USD").expect("USD");
    let eur = Currency::from_code("EUR").expect("EUR");
    ExchangeRate::from_decimal_str(usd.clone(), eur, rate.trim())
        .map(|rate| rate.convert(&Money::from_minor(100, usd), RoundingMode::HalfUp).is_ok())
        .unwrap_or(false)
}

/// Product ids assigned to any channel, and the subset assigned to this one.
/// A product with no assignments is visible in every channel.
pub async fn channel_visible_products(channel: Option<&Channel>, products: Vec<Product>) -> Vec<Product> {
    let Some(channel) = channel else {
        return products;
    };
    let assignments = ChannelProduct::query().get().await.unwrap_or_default();
    if assignments.is_empty() {
        return products;
    }
    let assigned_anywhere: HashSet<i64> = assignments.iter().map(|row| row.product_id).collect();
    let assigned_here: HashSet<i64> = assignments
        .iter()
        .filter(|row| row.channel_id == channel.id)
        .map(|row| row.product_id)
        .collect();
    products
        .into_iter()
        .filter(|product| !assigned_anywhere.contains(&product.id) || assigned_here.contains(&product.id))
        .collect()
}

pub async fn channel_visible_categories(channel: Option<&Channel>, categories: Vec<Category>) -> Vec<Category> {
    let Some(channel) = channel else {
        return categories;
    };
    let assignments = ChannelCategory::query().get().await.unwrap_or_default();
    if assignments.is_empty() {
        return categories;
    }
    let assigned_anywhere: HashSet<i64> = assignments.iter().map(|row| row.category_id).collect();
    let assigned_here: HashSet<i64> = assignments
        .iter()
        .filter(|row| row.channel_id == channel.id)
        .map(|row| row.category_id)
        .collect();
    categories
        .into_iter()
        .filter(|category| !assigned_anywhere.contains(&category.id) || assigned_here.contains(&category.id))
        .collect()
}

/// Overlay translated name/description for the locale; missing fields fall
/// back to the product's own (default-locale) values.
pub async fn translate_products(locale_code: &str, mut products: Vec<Product>) -> Vec<Product> {
    if products.is_empty() {
        return products;
    }
    let ids: Vec<i64> = products.iter().map(|product| product.id).collect();
    let translations = ProductTranslation::query()
        .filter(ProductTranslation::product_id.is_in(ids) & ProductTranslation::locale_code.eq(locale_code.to_string()))
        .get()
        .await
        .unwrap_or_default();
    for product in &mut products {
        if let Some(translation) = translations.iter().find(|row| row.product_id == product.id) {
            if let Some(name) = translation.name.as_deref().filter(|name| !name.trim().is_empty()) {
                product.name = name.to_string();
            }
            if let Some(description) = translation
                .description
                .as_deref()
                .filter(|description| !description.trim().is_empty())
            {
                product.description = Some(description.to_string());
            }
        }
    }
    products
}

pub async fn translate_categories(locale_code: &str, mut categories: Vec<Category>) -> Vec<Category> {
    if categories.is_empty() {
        return categories;
    }
    let ids: Vec<i64> = categories.iter().map(|category| category.id).collect();
    let translations = CategoryTranslation::query()
        .filter(
            CategoryTranslation::category_id.is_in(ids) & CategoryTranslation::locale_code.eq(locale_code.to_string()),
        )
        .get()
        .await
        .unwrap_or_default();
    for category in &mut categories {
        if let Some(translation) = translations.iter().find(|row| row.category_id == category.id) {
            if let Some(name) = translation.name.as_deref().filter(|name| !name.trim().is_empty()) {
                category.name = name.to_string();
            }
            if let Some(description) = translation
                .description
                .as_deref()
                .filter(|description| !description.trim().is_empty())
            {
                category.description = Some(description.to_string());
            }
        }
    }
    categories
}

pub async fn tax_inclusive_prices() -> bool {
    StoreSetting::get("tax_inclusive_prices")
        .await
        .map(|value| matches!(value.trim(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

pub async fn store_country() -> String {
    StoreSetting::get_or("store_country", "US").await
}

fn rate_specificity(rate: &TaxRate, country: &str, state: Option<&str>, postcode: Option<&str>) -> Option<i64> {
    let mut score = 0;
    match rate.country.as_deref().filter(|value| !value.trim().is_empty()) {
        Some(rate_country) if rate_country.eq_ignore_ascii_case(country.trim()) => score += 4,
        Some(_) => return None,
        None => {}
    }
    if let Some(rate_state) = rate.state.as_deref().filter(|value| !value.trim().is_empty()) {
        match state.filter(|value| !value.trim().is_empty()) {
            Some(value) if rate_state.eq_ignore_ascii_case(value.trim()) => score += 2,
            _ => return None,
        }
    }
    if let Some(rate_postcode) = rate.postcode.as_deref().filter(|value| !value.trim().is_empty()) {
        match postcode.filter(|value| !value.trim().is_empty()) {
            Some(value) if rate_postcode.eq_ignore_ascii_case(value.trim()) => score += 1,
            _ => return None,
        }
    }
    Some(score)
}

/// Best matching active rate for a product's tax category at an address:
/// most specific (country, then state, then postcode) wins.
pub async fn matching_tax_rate(
    product: &Product,
    country: &str,
    state: Option<&str>,
    postcode: Option<&str>,
) -> Option<TaxRate> {
    let tax_category_id = product.tax_category_id?;
    let rates = TaxRate::query()
        .filter(TaxRate::tax_category_id.eq(tax_category_id) & TaxRate::is_active.eq(true))
        .order_by(TaxRate::position.asc())
        .order_by(TaxRate::id.asc())
        .get()
        .await
        .unwrap_or_default();
    rates
        .into_iter()
        .filter_map(|rate| rate_specificity(&rate, country, state, postcode).map(|score| (score, rate)))
        .max_by_key(|(score, _)| *score)
        .map(|(_, rate)| rate)
}

/// Tax for one line in base cents. Exclusive (default): added on top of the
/// line total. Inclusive: extracted from the line total, so the order total
/// does not grow. Ratio math via rupirate-money, half-up.
pub fn line_tax_cents(line_total_cents: i64, percent_basis_points: i64, inclusive: bool) -> i64 {
    if line_total_cents <= 0 || percent_basis_points <= 0 {
        return 0;
    }
    let usd = Currency::from_code("USD").expect("USD");
    let money = Money::from_minor(line_total_cents, usd);
    let (numerator, denominator) = if inclusive {
        (percent_basis_points, 10_000 + percent_basis_points)
    } else {
        (percent_basis_points, 10_000)
    };
    money
        .multiply_ratio(numerator, denominator, RoundingMode::HalfUp)
        .map(|tax| tax.minor())
        .unwrap_or(0)
}

/// Allocate a cart-level discount (cart rules + coupon) across lines in
/// proportion to line totals, largest-remainder so the allocations sum
/// exactly to the discount (clamped to the subtotal). Tax is then computed
/// on each line's discounted total.
pub fn allocate_discount(line_totals: &[i64], discount_cents: i64) -> Vec<i64> {
    let subtotal: i64 = line_totals.iter().map(|total| (*total).max(0)).sum();
    let discount = discount_cents.clamp(0, subtotal);
    if subtotal == 0 || discount == 0 {
        return vec![0; line_totals.len()];
    }
    let mut allocations: Vec<i64> = Vec::with_capacity(line_totals.len());
    let mut remainders: Vec<(i128, usize)> = Vec::with_capacity(line_totals.len());
    let mut allocated: i64 = 0;
    for (index, total) in line_totals.iter().enumerate() {
        let exact = i128::from(discount) * i128::from((*total).max(0));
        let share = (exact / i128::from(subtotal)) as i64;
        allocations.push(share);
        allocated += share;
        remainders.push((exact % i128::from(subtotal), index));
    }
    remainders.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut leftover = discount - allocated;
    for (_, index) in remainders {
        if leftover == 0 {
            break;
        }
        // Never allocate more than the line itself.
        if allocations[index] < line_totals[index].max(0) {
            allocations[index] += 1;
            leftover -= 1;
        }
    }
    allocations
}

/// Line totals after allocating a cart-level discount across them.
pub fn discounted_line_totals(line_totals: &[i64], discount_cents: i64) -> Vec<i64> {
    let allocations = allocate_discount(line_totals, discount_cents);
    line_totals
        .iter()
        .zip(allocations)
        .map(|(total, allocated)| (total - allocated).max(0))
        .collect()
}

pub struct LineTax {
    pub tax_cents: i64,
    pub percent_basis_points: Option<i64>,
}

pub async fn tax_for_line(
    product: &Product,
    line_total_cents: i64,
    country: &str,
    state: Option<&str>,
    postcode: Option<&str>,
    inclusive: bool,
) -> LineTax {
    match matching_tax_rate(product, country, state, postcode).await {
        Some(rate) => LineTax {
            tax_cents: line_tax_cents(line_total_cents, rate.percent_basis_points, inclusive),
            percent_basis_points: Some(rate.percent_basis_points),
        },
        None => LineTax {
            tax_cents: 0,
            percent_basis_points: None,
        },
    }
}
