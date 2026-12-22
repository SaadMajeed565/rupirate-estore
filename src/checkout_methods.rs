//! Shipping zones/methods and the payment-method registry (Phase 2b).
//!
//! Built-ins/packages first: Stripe card checkout stays on
//! `rupirate-cashier` config (provider/keys) in the checkout handler, and
//! settings storage stays on `rupirate-settings` via `StoreSetting`.
//! Zones, rate calculation and the registry rows are store domain — no
//! rupirate package owns commerce shipping/payment-method configuration —
//! so they live here, in integer cents like the rest of the store.

use laravel::model::create;

use crate::models::{
    PaymentMethod, Product, ShippingMethod, ShippingRateTier, ShippingZone, ShippingZoneRegion, StoreSetting,
};

#[derive(Clone, Default)]
pub struct Destination {
    pub country: Option<String>,
    pub state: Option<String>,
    pub postcode: Option<String>,
}

impl Destination {
    pub fn new(country: Option<&str>, state: Option<&str>, postcode: Option<&str>) -> Self {
        fn clean(value: Option<&str>) -> Option<String> {
            value
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        }
        Self {
            country: clean(country).map(|value| value.to_uppercase()),
            state: clean(state),
            postcode: clean(postcode),
        }
    }
}

/// What a cart contributes to a shipping quote.
#[derive(Clone, Copy, Default)]
pub struct CartMeasure {
    pub subtotal_cents: i64,
    pub weight_grams: i64,
    pub item_count: i64,
    pub needs_shipping: bool,
}

impl CartMeasure {
    pub fn from_lines<'a>(lines: impl Iterator<Item = (&'a Product, i64, i64)>) -> Self {
        let mut measure = Self::default();
        for (product, quantity, unit_price_cents) in lines {
            measure.subtotal_cents += unit_price_cents * quantity;
            if product.needs_shipping() {
                measure.needs_shipping = true;
                measure.item_count += quantity;
                measure.weight_grams += product.weight_grams.unwrap_or(0).max(0) * quantity;
            }
        }
        measure
    }
}

#[derive(Clone)]
pub struct ShippingQuote {
    pub code: String,
    pub title: String,
    pub description: Option<String>,
    pub kind: String,
    pub amount_cents: i64,
}

impl ShippingQuote {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "code": self.code,
            "title": self.title,
            "description": self.description,
            "kind": self.kind,
            "amount_cents": self.amount_cents,
        })
    }
}

fn normalize_postcode(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .collect::<String>()
        .to_uppercase()
}

/// Postcode range check. Numeric postcodes compare numerically (so
/// 9000..10000 works); anything else compares the normalized text.
fn postcode_in_range(postcode: &str, from: Option<&str>, to: Option<&str>) -> bool {
    let value = normalize_postcode(postcode);
    let bound_ok = |bound: Option<&str>, is_from: bool| -> bool {
        let Some(bound) = bound.map(normalize_postcode).filter(|bound| !bound.is_empty()) else {
            return true;
        };
        match (value.parse::<i64>(), bound.parse::<i64>()) {
            (Ok(value), Ok(bound)) => {
                if is_from {
                    value >= bound
                } else {
                    value <= bound
                }
            }
            _ => {
                if is_from {
                    value.as_str() >= bound.as_str()
                } else {
                    value.as_str() <= bound.as_str()
                }
            }
        }
    };
    bound_ok(from, true) && bound_ok(to, false)
}

fn region_matches(region: &ShippingZoneRegion, destination: &Destination) -> bool {
    if let Some(country) = region.country.as_deref().filter(|value| !value.trim().is_empty()) {
        match &destination.country {
            Some(destination_country) if destination_country.eq_ignore_ascii_case(country.trim()) => {}
            _ => return false,
        }
    }
    if let Some(state) = region.state.as_deref().filter(|value| !value.trim().is_empty()) {
        match &destination.state {
            Some(destination_state) if destination_state.eq_ignore_ascii_case(state.trim()) => {}
            _ => return false,
        }
    }
    let has_postcode_bound = region
        .postcode_from
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
        || region
            .postcode_to
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
    if has_postcode_bound {
        match &destination.postcode {
            Some(postcode) => {
                if !postcode_in_range(postcode, region.postcode_from.as_deref(), region.postcode_to.as_deref()) {
                    return false;
                }
            }
            None => return false,
        }
    }
    true
}

async fn zone_matches(zone_id: i64, destination: &Destination) -> bool {
    let Some(zone) = ShippingZone::find(zone_id).await.ok().flatten() else {
        return false;
    };
    if !zone.is_active {
        return false;
    }
    let regions = ShippingZoneRegion::query()
        .filter(ShippingZoneRegion::shipping_zone_id.eq(zone_id))
        .get()
        .await
        .unwrap_or_default();
    // A zone with no regions matches nowhere until the admin adds one.
    regions.iter().any(|region| region_matches(region, destination))
}

async fn method_amount(method: &ShippingMethod, measure: &CartMeasure) -> Option<i64> {
    if let Some(min) = method.min_order_cents
        && measure.subtotal_cents < min
    {
        return None;
    }
    if let Some(max) = method.max_order_cents
        && measure.subtotal_cents > max
    {
        return None;
    }
    match method.kind.as_str() {
        "free" => Some(0),
        "per_item" => Some(method.amount_cents + method.per_item_cents * measure.item_count),
        "weight" => {
            let tiers = ShippingRateTier::query()
                .filter(ShippingRateTier::shipping_method_id.eq(method.id))
                .order_by(ShippingRateTier::min_weight_grams.asc())
                .order_by(ShippingRateTier::position.asc())
                .get()
                .await
                .unwrap_or_default();
            tiers
                .iter()
                .find(|tier| {
                    measure.weight_grams >= tier.min_weight_grams
                        && tier.max_weight_grams.is_none_or(|max| measure.weight_grams <= max)
                })
                .map(|tier| tier.amount_cents)
        }
        // flat, pickup and anything unknown price as a flat amount.
        _ => Some(method.amount_cents),
    }
}

/// Every shipping method a customer at `destination` can pick for this
/// cart, cheapest-selection order preserved by admin position.
pub async fn shipping_quotes(measure: &CartMeasure, destination: &Destination) -> Vec<ShippingQuote> {
    if !measure.needs_shipping {
        return Vec::new();
    }
    ensure_defaults().await;
    let methods = ShippingMethod::query()
        .filter(ShippingMethod::is_active.eq(true))
        .order_by(ShippingMethod::position.asc())
        .order_by(ShippingMethod::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut quotes = Vec::new();
    for method in methods {
        if let Some(zone_id) = method.shipping_zone_id
            && !zone_matches(zone_id, destination).await
        {
            continue;
        }
        if let Some(amount_cents) = method_amount(&method, measure).await {
            quotes.push(ShippingQuote {
                code: method.code,
                title: method.title,
                description: method.description,
                kind: method.kind,
                amount_cents: amount_cents.max(0),
            });
        }
    }
    quotes
}

/// The quote checkout falls back to when the customer picked none (or the
/// cart page estimate): the cheapest available, so the seeded
/// free-over-threshold method keeps the old behaviour.
pub fn default_quote(quotes: &[ShippingQuote]) -> Option<&ShippingQuote> {
    quotes.iter().min_by_key(|quote| quote.amount_cents)
}

pub async fn enabled_payment_methods() -> Vec<PaymentMethod> {
    ensure_defaults().await;
    PaymentMethod::query()
        .filter(PaymentMethod::is_enabled.eq(true))
        .order_by(PaymentMethod::position.asc())
        .order_by(PaymentMethod::id.asc())
        .get()
        .await
        .unwrap_or_default()
}

/// Resolve a checkout payment selection to a registry row. Legacy values
/// from before the registry (`manual`) map onto bank transfer.
pub async fn find_payment_method(code: &str) -> Option<PaymentMethod> {
    ensure_defaults().await;
    let code = match code.trim().to_lowercase().as_str() {
        "manual" | "bank-transfer" | "bank_transfer" => "bank_transfer".to_string(),
        other => other.to_string(),
    };
    PaymentMethod::query()
        .filter(PaymentMethod::code.eq(code))
        .first()
        .await
        .ok()
        .flatten()
}

/// Seed the registry + default shipping methods once, from the legacy
/// store settings, so existing stores keep selling exactly as before:
/// flat rate below the threshold, free at/above it, manual payment on
/// unless it was switched off.
pub async fn ensure_defaults() {
    if ShippingMethod::query().count().await.unwrap_or(0) == 0 {
        let flat = StoreSetting::shipping_flat_cents().await;
        let free_over = StoreSetting::free_shipping_over_cents().await;
        let _ = create!(ShippingMethod {
            code: "standard".to_string(),
            title: "Standard shipping".to_string(),
            description: None::<String>,
            kind: "flat".to_string(),
            shipping_zone_id: None::<i64>,
            amount_cents: flat,
            per_item_cents: 0_i64,
            min_order_cents: None::<i64>,
            max_order_cents: None::<i64>,
            is_active: true,
            position: 0_i64,
        })
        .await;
        let _ = create!(ShippingMethod {
            code: "free-shipping".to_string(),
            title: "Free shipping".to_string(),
            description: None::<String>,
            kind: "free".to_string(),
            shipping_zone_id: None::<i64>,
            amount_cents: 0_i64,
            per_item_cents: 0_i64,
            min_order_cents: Some(free_over),
            max_order_cents: None::<i64>,
            is_active: true,
            position: 1_i64,
        })
        .await;
    }

    if PaymentMethod::query().count().await.unwrap_or(0) == 0 {
        let manual_enabled = StoreSetting::manual_payment_enabled().await;
        let instructions = StoreSetting::manual_payment_instructions().await;
        let rows = [
            (
                "stripe",
                "Card payment",
                Some("Secure card checkout."),
                None,
                "stripe",
                StoreSetting::stripe_enabled().await,
                0_i64,
            ),
            (
                "bank_transfer",
                "Bank transfer",
                Some("Pay by bank transfer using the instructions below."),
                Some(instructions.as_str()),
                "manual",
                manual_enabled,
                1_i64,
            ),
            (
                "cod",
                "Cash on delivery",
                Some("Pay in cash when your order arrives."),
                None,
                "cod",
                manual_enabled,
                2_i64,
            ),
            (
                "paddle",
                "Paddle",
                Some("Merchant-of-record checkout."),
                None,
                "paddle",
                false,
                3_i64,
            ),
        ];
        for (code, title, description, instructions, kind, is_enabled, position) in rows {
            let _ = create!(PaymentMethod {
                code: code.to_string(),
                title: title.to_string(),
                description: description.map(str::to_string),
                instructions: instructions.map(str::to_string),
                kind: kind.to_string(),
                is_enabled,
                position,
            })
            .await;
        }
    }

    // Company credit (Phase 6b): registry row exists for admin
    // control, but checkout only offers it to company members whose
    // company has a credit limit.
    if PaymentMethod::query()
        .filter(PaymentMethod::code.eq("company_credit".to_string()))
        .first()
        .await
        .ok()
        .flatten()
        .is_none()
    {
        let _ = create!(PaymentMethod {
            code: "company_credit".to_string(),
            title: "Company credit".to_string(),
            description: Some("Pay later on your company account terms.".to_string()),
            instructions: Some("An invoice is issued with your payment due date.".to_string()),
            kind: "company_credit".to_string(),
            is_enabled: true,
            position: 4_i64,
        })
        .await;
    }
}

/// Lowest active free-shipping threshold, for storefront copy. Falls back
/// `None` when no free method is active.
pub async fn free_shipping_threshold_cents() -> Option<i64> {
    ensure_defaults().await;
    ShippingMethod::query()
        .filter(ShippingMethod::kind.eq("free".to_string()) & ShippingMethod::is_active.eq(true))
        .get()
        .await
        .unwrap_or_default()
        .iter()
        .filter_map(|method| method.min_order_cents)
        .min()
}
