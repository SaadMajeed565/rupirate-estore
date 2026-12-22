use std::collections::HashMap;

use laravel::model::create;

use crate::marketing::{self, AppliedRule};
use crate::models::{CustomerGroup, GroupPrice, PriceRule, Product, ProductReview, ProductVariant, TierPrice, User};

/// The group whose prices a visitor sees: the customer's assigned group,
/// or the default group for guests and unassigned customers. The default
/// group is seeded lazily so existing stores keep selling unchanged.
pub async fn group_for_user(user: Option<&User>) -> Option<CustomerGroup> {
    // A company account's assigned group prices its members (B2B).
    if let Some(user) = user
        && let Some(context) = crate::b2b::company_for_user(user.id).await
        && let Some(group_id) = context.company.customer_group_id
        && let Ok(Some(group)) = CustomerGroup::find(group_id).await
    {
        return Some(group);
    }
    if let Some(group_id) = user.and_then(|user| user.customer_group_id)
        && let Ok(Some(group)) = CustomerGroup::find(group_id).await
    {
        return Some(group);
    }
    default_group().await
}

pub async fn default_group() -> Option<CustomerGroup> {
    if let Ok(Some(group)) = CustomerGroup::query()
        .filter(CustomerGroup::is_default.eq(true))
        .order_by(CustomerGroup::id.asc())
        .first()
        .await
    {
        return Some(group);
    }
    // No default yet: promote the first group, or seed the guest group.
    if let Ok(Some(mut group)) = CustomerGroup::query()
        .order_by(CustomerGroup::position.asc())
        .order_by(CustomerGroup::id.asc())
        .first()
        .await
    {
        let _ = laravel::model::update!(group { is_default: true }).await;
        return Some(group);
    }
    create!(CustomerGroup {
        name: "General".to_string(),
        code: "general".to_string(),
        description: Some("Default group for guests and new customers.".to_string()),
        is_default: true,
        position: 0_i64,
    })
    .await
    .ok()
}

pub async fn rules_for_group(group: Option<&CustomerGroup>) -> HashMap<i64, GroupPrice> {
    let Some(group) = group else {
        return HashMap::new();
    };
    GroupPrice::query()
        .filter(GroupPrice::customer_group_id.eq(group.id))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|rule| (rule.product_id, rule))
        .collect()
}

pub async fn catalog_rules() -> Vec<PriceRule> {
    marketing::live_rules("catalog").await
}

/// Everything needed to price for one visitor: group prices first, then
/// catalog price rules on top (see marketing::catalog_unit_price).
pub struct Pricing {
    pub group_id: Option<i64>,
    pub group_rules: HashMap<i64, GroupPrice>,
    pub catalog_rules: Vec<PriceRule>,
    pub tier_prices: HashMap<i64, Vec<TierPrice>>,
    pub company_id: Option<i64>,
}

pub async fn tier_prices() -> HashMap<i64, Vec<TierPrice>> {
    let mut map: HashMap<i64, Vec<TierPrice>> = HashMap::new();
    for tier in TierPrice::query()
        .filter(TierPrice::is_active.eq(true))
        .order_by(TierPrice::min_quantity.asc())
        .get()
        .await
        .unwrap_or_default()
    {
        map.entry(tier.product_id).or_default().push(tier);
    }
    map
}

impl Pricing {
    pub async fn for_user(user: Option<&User>) -> Self {
        let group = group_for_user(user).await;
        let company_id = match user {
            Some(user) => crate::b2b::company_for_user(user.id)
                .await
                .map(|context| context.company.id),
            None => None,
        };
        Self {
            group_id: group.as_ref().map(|group| group.id),
            group_rules: rules_for_group(group.as_ref()).await,
            catalog_rules: catalog_rules().await,
            tier_prices: tier_prices().await,
            company_id,
        }
    }

    /// Best quantity-tier unit price for this visitor, if a tier beats
    /// the group price. Stacking: group -> tier -> catalog rules.
    pub fn tier_unit_price(&self, product_id: i64, group_price: i64, quantity: i64) -> i64 {
        let Some(tiers) = self.tier_prices.get(&product_id) else {
            return group_price;
        };
        tiers
            .iter()
            .filter(|tier| tier.min_quantity <= quantity && tier.applies_to(self.group_id, self.company_id))
            .map(|tier| tier.apply(group_price))
            .filter(|price| *price < group_price)
            .min()
            .unwrap_or(group_price)
    }

    pub fn unit_price(
        &self,
        product: &Product,
        variant: Option<&ProductVariant>,
        quantity: i64,
    ) -> (i64, i64, Vec<AppliedRule>) {
        let (group_price, base) = unit_price(&self.group_rules, product, variant);
        let tier_price = self.tier_unit_price(product.id, group_price, quantity);
        let (price, applied) =
            marketing::catalog_unit_price(&self.catalog_rules, self.group_id, product, tier_price, quantity);
        (price, base, applied)
    }

    pub fn apply_to_products(&self, products: &mut [Product]) {
        apply_to_products(&self.group_rules, products);
        for product in products {
            let (price, applied) =
                marketing::catalog_unit_price(&self.catalog_rules, self.group_id, product, product.price_cents, 1);
            if !applied.is_empty() && price < product.price_cents {
                if product
                    .compare_at_price_cents
                    .map(|compare| compare <= product.price_cents)
                    .unwrap_or(true)
                {
                    product.compare_at_price_cents = Some(product.price_cents);
                }
                product.price_cents = price;
            }
        }
    }

    pub fn apply_to_variants(&self, product: &Product, variants: &mut [ProductVariant]) {
        apply_to_variants(&self.group_rules, product.id, variants);
        for variant in variants {
            let (price, applied) =
                marketing::catalog_unit_price(&self.catalog_rules, self.group_id, product, variant.price_cents, 1);
            if !applied.is_empty() && price < variant.price_cents {
                if variant
                    .compare_at_price_cents
                    .map(|compare| compare <= variant.price_cents)
                    .unwrap_or(true)
                {
                    variant.compare_at_price_cents = Some(variant.price_cents);
                }
                variant.price_cents = price;
            }
        }
    }
}

/// Unit price for a product/variant under a group's rules, plus the
/// undiscounted base price (for compare-at display and order snapshots).
pub fn unit_price(rules: &HashMap<i64, GroupPrice>, product: &Product, variant: Option<&ProductVariant>) -> (i64, i64) {
    let base = variant
        .map(|variant| variant.price_cents)
        .unwrap_or(product.price_cents);
    match rules.get(&product.id) {
        Some(rule) => (rule.apply(base), base),
        None => (base, base),
    }
}

/// Rewrite display prices on product clones so listings, cards and the
/// product page show the group price (base price moves to compare-at
/// when the group price is lower and no sale price is set).
pub fn apply_to_products(rules: &HashMap<i64, GroupPrice>, products: &mut [Product]) {
    if rules.is_empty() {
        return;
    }
    for product in products {
        if let Some(rule) = rules.get(&product.id) {
            let priced = rule.apply(product.price_cents);
            if priced < product.price_cents
                && product
                    .compare_at_price_cents
                    .map(|compare| compare <= product.price_cents)
                    .unwrap_or(true)
            {
                product.compare_at_price_cents = Some(product.price_cents);
            }
            product.price_cents = priced;
        }
    }
}

pub fn apply_to_variants(rules: &HashMap<i64, GroupPrice>, product_id: i64, variants: &mut [ProductVariant]) {
    let Some(rule) = rules.get(&product_id) else {
        return;
    };
    for variant in variants {
        let priced = rule.apply(variant.price_cents);
        if priced < variant.price_cents
            && variant
                .compare_at_price_cents
                .map(|compare| compare <= variant.price_cents)
                .unwrap_or(true)
        {
            variant.compare_at_price_cents = Some(variant.price_cents);
        }
        variant.price_cents = priced;
    }
}

/// Approved-review rating summary per product: (average ×10, count).
/// Average is kept in tenths as an integer; money-style, no floats in
/// storage, the frontend divides for display.
pub async fn rating_summaries(product_ids: &[i64]) -> HashMap<i64, (i64, i64)> {
    if product_ids.is_empty() {
        return HashMap::new();
    }
    let reviews = ProductReview::query()
        .filter(
            ProductReview::product_id.is_in(product_ids.to_vec()) & ProductReview::status.eq("approved".to_string()),
        )
        .get()
        .await
        .unwrap_or_default();
    let mut totals: HashMap<i64, (i64, i64)> = HashMap::new();
    for review in reviews {
        let entry = totals.entry(review.product_id).or_insert((0, 0));
        entry.0 += review.rating;
        entry.1 += 1;
    }
    totals
        .into_iter()
        .map(|(id, (sum, count))| (id, ((sum * 10 + count / 2) / count.max(1), count)))
        .collect()
}

pub fn rating_json(summary: Option<&(i64, i64)>) -> serde_json::Value {
    match summary {
        Some((average_tenths, count)) => serde_json::json!({
            "average": *average_tenths as f64 / 10.0,
            "count": count,
        }),
        None => serde_json::json!({ "average": 0, "count": 0 }),
    }
}
