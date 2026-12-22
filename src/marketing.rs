//! Marketing domain logic: price rules, CMS selection, search terms and
//! URL rewrites. Stacking order across the store is fixed and documented
//! in ROADMAP.md: group price -> catalog rules (unit price) -> cart rules
//! (cart discount / free shipping) -> coupon on the remaining subtotal.

use laravel::model::{create, update};

use crate::models::{Banner, CmsBlock, CmsPage, PriceRule, Product, SearchSynonym, SearchTerm, UrlRewrite};

#[derive(Debug, Clone)]
pub struct AppliedRule {
    pub rule_id: i64,
    pub name: String,
    pub kind: String,
    pub action_kind: String,
    pub discount_cents: i64,
    pub free_shipping: bool,
}

impl AppliedRule {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "rule_id": self.rule_id,
            "name": self.name,
            "kind": self.kind,
            "action_kind": self.action_kind,
            "discount_cents": self.discount_cents,
            "free_shipping": self.free_shipping,
        })
    }
}

pub async fn live_rules(kind: &str) -> Vec<PriceRule> {
    PriceRule::query()
        .filter(PriceRule::kind.eq(kind.to_string()) & PriceRule::is_active.eq(true))
        .order_by(PriceRule::priority.asc())
        .order_by(PriceRule::id.asc())
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|rule| rule.is_live())
        .collect()
}

fn percent_off(amount_cents: i64, percent: i64) -> i64 {
    let percent = percent.clamp(0, 100);
    ((amount_cents.saturating_mul(percent) + 50) / 100).clamp(0, amount_cents.max(0))
}

fn item_discount(action_kind: &str, action_value: i64, unit_price_cents: i64) -> i64 {
    match action_kind {
        "percent_item" => percent_off(unit_price_cents, action_value),
        "fixed_item" => action_value.clamp(0, unit_price_cents.max(0)),
        _ => 0,
    }
}

fn matches_product(rule: &PriceRule, product: &Product) -> bool {
    rule.product_id.map(|id| id == product.id).unwrap_or(true)
        && rule.category_id.map(|id| id == product.category_id).unwrap_or(true)
}

fn matches_group(rule: &PriceRule, group_id: Option<i64>) -> bool {
    rule.customer_group_id.map(|id| Some(id) == group_id).unwrap_or(true)
}

/// Apply catalog rules to one unit price. `quantity` is the line quantity
/// (1 for display); a rule with `min_quantity` above it does not apply.
pub fn catalog_unit_price(
    rules: &[PriceRule],
    group_id: Option<i64>,
    product: &Product,
    unit_price_cents: i64,
    quantity: i64,
) -> (i64, Vec<AppliedRule>) {
    let mut price = unit_price_cents;
    let mut applied = Vec::new();
    for rule in rules {
        if !matches_product(rule, product) || !matches_group(rule, group_id) || quantity < rule.min_quantity.max(0) {
            continue;
        }
        let discount = item_discount(&rule.action_kind, rule.action_value, price);
        if discount <= 0 {
            continue;
        }
        price -= discount;
        applied.push(AppliedRule {
            rule_id: rule.id,
            name: rule.name.clone(),
            kind: rule.kind.clone(),
            action_kind: rule.action_kind.clone(),
            discount_cents: discount * quantity.max(1),
            free_shipping: false,
        });
        if rule.stop_processing {
            break;
        }
    }
    (price.max(0), applied)
}

pub struct CartRuleLine<'a> {
    pub product: &'a Product,
    pub quantity: i64,
    pub unit_price_cents: i64,
}

#[derive(Debug, Default)]
pub struct CartRuleOutcome {
    pub discount_cents: i64,
    pub free_shipping: bool,
    pub applied: Vec<AppliedRule>,
}

/// Evaluate cart rules against priced lines (unit prices already include
/// group + catalog pricing). Discounts never exceed the subtotal.
pub fn evaluate_cart_rules(rules: &[PriceRule], group_id: Option<i64>, lines: &[CartRuleLine<'_>]) -> CartRuleOutcome {
    let subtotal: i64 = lines.iter().map(|line| line.unit_price_cents * line.quantity).sum();
    let total_quantity: i64 = lines.iter().map(|line| line.quantity).sum();
    let mut outcome = CartRuleOutcome::default();

    for rule in rules {
        if !matches_group(rule, group_id) || subtotal < rule.min_subtotal_cents.max(0) {
            continue;
        }
        let matching: Vec<&CartRuleLine<'_>> = lines
            .iter()
            .filter(|line| matches_product(rule, line.product))
            .collect();
        let scoped = rule.product_id.is_some() || rule.category_id.is_some();
        if scoped && matching.is_empty() {
            continue;
        }
        let matching_quantity: i64 = matching.iter().map(|line| line.quantity).sum();
        let quantity_for_condition = if scoped { matching_quantity } else { total_quantity };
        if quantity_for_condition < rule.min_quantity.max(0) {
            continue;
        }

        let remaining = (subtotal - outcome.discount_cents).max(0);
        let (discount, free_shipping) = match rule.action_kind.as_str() {
            "percent_cart" => (percent_off(remaining, rule.action_value), false),
            "fixed_cart" => (rule.action_value.clamp(0, remaining), false),
            "percent_item" | "fixed_item" => {
                let discount: i64 = matching
                    .iter()
                    .map(|line| {
                        item_discount(&rule.action_kind, rule.action_value, line.unit_price_cents) * line.quantity
                    })
                    .sum();
                (discount.min(remaining), false)
            }
            "free_shipping" => (0, true),
            "buy_x_get_y" => {
                let buy = rule.buy_quantity.max(1);
                let get = rule.get_quantity.max(1);
                let sets = matching_quantity / buy;
                if sets <= 0 {
                    (0, false)
                } else {
                    // Free units come from the get product when set, else
                    // from the matching lines; cheapest units are free.
                    let get_product_id = rule.get_product_id;
                    let mut units: Vec<i64> = Vec::new();
                    for line in lines {
                        let eligible = match get_product_id {
                            Some(id) => line.product.id == id,
                            None => matches_product(rule, line.product),
                        };
                        if eligible {
                            units.extend(std::iter::repeat_n(
                                line.unit_price_cents,
                                line.quantity.max(0) as usize,
                            ));
                        }
                    }
                    units.sort_unstable();
                    let free_units = (sets * get).min(units.len() as i64);
                    let discount: i64 = units.iter().take(free_units.max(0) as usize).sum();
                    (discount.min(remaining), false)
                }
            }
            _ => (0, false),
        };

        if discount <= 0 && !free_shipping {
            continue;
        }
        outcome.discount_cents += discount;
        outcome.free_shipping = outcome.free_shipping || free_shipping;
        outcome.applied.push(AppliedRule {
            rule_id: rule.id,
            name: rule.name.clone(),
            kind: rule.kind.clone(),
            action_kind: rule.action_kind.clone(),
            discount_cents: discount,
            free_shipping,
        });
        if rule.stop_processing {
            break;
        }
    }
    outcome
}

pub async fn cart_rule_outcome(group_id: Option<i64>, lines: &[CartRuleLine<'_>]) -> CartRuleOutcome {
    let rules = live_rules("cart").await;
    evaluate_cart_rules(&rules, group_id, lines)
}

fn channel_locale_match(
    row_channel: Option<i64>,
    row_locale: &Option<String>,
    channel_id: Option<i64>,
    locale_code: &str,
) -> i64 {
    // Higher is more specific; -1 means not visible here.
    let channel_score = match row_channel {
        None => 0,
        Some(id) if Some(id) == channel_id => 2,
        Some(_) => return -1,
    };
    let locale_score = match row_locale.as_deref() {
        None | Some("") => 0,
        Some(code) if code == locale_code => 1,
        Some(_) => return -1,
    };
    channel_score + locale_score
}

pub async fn cms_page(slug: &str, channel_id: Option<i64>, locale_code: &str) -> Option<CmsPage> {
    let pages = CmsPage::query()
        .filter(CmsPage::slug.eq(slug.to_string()) & CmsPage::is_active.eq(true))
        .get()
        .await
        .unwrap_or_default();
    pages
        .into_iter()
        .filter_map(|page| {
            let score = channel_locale_match(page.channel_id, &page.locale_code, channel_id, locale_code);
            (score >= 0).then_some((score, page))
        })
        .max_by_key(|(score, page)| (*score, page.id))
        .map(|(_, page)| page)
}

pub async fn footer_pages(channel_id: Option<i64>, locale_code: &str) -> Vec<CmsPage> {
    let pages = CmsPage::query()
        .filter(CmsPage::is_active.eq(true) & CmsPage::show_in_footer.eq(true))
        .order_by(CmsPage::position.asc())
        .order_by(CmsPage::id.asc())
        .get()
        .await
        .unwrap_or_default();
    // One row per slug: the most specific channel/locale variant wins.
    let mut by_slug: std::collections::HashMap<String, (i64, CmsPage)> = std::collections::HashMap::new();
    for page in pages {
        let score = channel_locale_match(page.channel_id, &page.locale_code, channel_id, locale_code);
        if score < 0 {
            continue;
        }
        let entry = by_slug.entry(page.slug.clone()).or_insert((score, page.clone()));
        if score > entry.0 {
            *entry = (score, page);
        }
    }
    let mut pages: Vec<CmsPage> = by_slug.into_values().map(|(_, page)| page).collect();
    pages.sort_by_key(|page| (page.position, page.id));
    pages
}

pub async fn active_banners(channel_id: Option<i64>, locale_code: &str) -> Vec<Banner> {
    Banner::query()
        .filter(Banner::is_active.eq(true))
        .order_by(Banner::position.asc())
        .order_by(Banner::id.asc())
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|banner| {
            banner.is_live()
                && channel_locale_match(banner.channel_id, &banner.locale_code, channel_id, locale_code) >= 0
        })
        .collect()
}

pub async fn active_blocks(channel_id: Option<i64>, locale_code: &str) -> Vec<CmsBlock> {
    CmsBlock::query()
        .filter(CmsBlock::is_active.eq(true))
        .order_by(CmsBlock::position.asc())
        .order_by(CmsBlock::id.asc())
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|block| channel_locale_match(block.channel_id, &block.locale_code, channel_id, locale_code) >= 0)
        .collect()
}

pub fn normalize_term(term: &str) -> String {
    term.trim()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub struct SearchExpansion {
    /// Alternative queries to union: the original term plus one variant per
    /// synonym. The site-search index ranks within a query, so synonyms are
    /// alternatives, not extra required terms.
    pub queries: Vec<String>,
    pub redirect_url: Option<String>,
}

fn synonym_phrases(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(normalize_term)
        .filter(|phrase| !phrase.is_empty())
        .collect()
}

/// Expand a search through admin synonyms (whole-query match first, then
/// per-word) and surface a redirect when the term has one.
pub async fn expand_search(raw: &str) -> SearchExpansion {
    let normalized = normalize_term(raw);
    if normalized.is_empty() {
        return SearchExpansion {
            queries: vec![normalized],
            redirect_url: None,
        };
    }
    let synonyms = SearchSynonym::query()
        .filter(SearchSynonym::is_active.eq(true))
        .get()
        .await
        .unwrap_or_default();
    for row in &synonyms {
        if normalize_term(&row.term) == normalized {
            if let Some(redirect) = row
                .redirect_url
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                return SearchExpansion {
                    queries: vec![normalized],
                    redirect_url: Some(redirect.to_string()),
                };
            }
            if let Some(extra) = row.synonyms.as_deref().filter(|value| !value.trim().is_empty()) {
                let mut queries = vec![normalized.clone()];
                queries.extend(synonym_phrases(extra));
                return SearchExpansion {
                    queries,
                    redirect_url: None,
                };
            }
        }
    }
    let mut queries = vec![normalized.clone()];
    for word in normalized.split_whitespace() {
        for row in &synonyms {
            if normalize_term(&row.term) == word
                && let Some(extra) = row.synonyms.as_deref().filter(|value| !value.trim().is_empty())
            {
                for phrase in synonym_phrases(extra) {
                    queries.push(
                        normalized
                            .split_whitespace()
                            .map(|part| if part == word { phrase.as_str() } else { part })
                            .collect::<Vec<_>>()
                            .join(" "),
                    );
                }
            }
        }
    }
    queries.sort();
    queries.dedup();
    queries.truncate(9);
    SearchExpansion {
        queries,
        redirect_url: None,
    }
}

pub async fn log_search(raw: &str, results_count: i64) {
    let term = normalize_term(raw);
    if term.is_empty() || term.len() > 255 {
        return;
    }
    let existing = SearchTerm::query()
        .filter(SearchTerm::term.eq(term.clone()))
        .first()
        .await
        .ok()
        .flatten();
    match existing {
        Some(mut row) => {
            let searches = row.searches + 1;
            let zero_result_searches = row.zero_result_searches + i64::from(results_count == 0);
            let _ = update!(row {
                searches,
                zero_result_searches,
                last_results_count: results_count,
                last_searched_at: Some(laravel::now().timestamp()),
            })
            .await;
        }
        None => {
            let _ = create!(SearchTerm {
                term,
                searches: 1_i64,
                zero_result_searches: i64::from(results_count == 0),
                last_results_count: results_count,
                last_searched_at: Some(laravel::now().timestamp()),
            })
            .await;
        }
    }
}

pub async fn popular_searches(limit: i64) -> Vec<SearchTerm> {
    SearchTerm::query()
        .order_by(SearchTerm::searches.desc())
        .order_by(SearchTerm::id.asc())
        .limit(limit.max(0) as u64)
        .get()
        .await
        .unwrap_or_default()
}

pub fn normalize_path(path: &str) -> String {
    let path = path.trim();
    let path = path.split(['?', '#']).next().unwrap_or(path);
    if path.is_empty() {
        return "/".to_string();
    }
    let with_slash = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    };
    if with_slash.len() > 1 {
        with_slash.trim_end_matches('/').to_string()
    } else {
        with_slash
    }
}

pub async fn find_rewrite(path: &str) -> Option<UrlRewrite> {
    let source = normalize_path(path);
    let mut rewrite = UrlRewrite::query()
        .filter(UrlRewrite::source_path.eq(source) & UrlRewrite::is_active.eq(true))
        .first()
        .await
        .ok()
        .flatten()?;
    let hits = rewrite.hits + 1;
    let _ = update!(rewrite { hits }).await;
    rewrite.hits = hits;
    Some(rewrite)
}

/// Record an automatic redirect when a product/category slug changes.
/// Existing manual rewrites for the old path are left alone.
pub async fn record_slug_redirect(old_path: &str, new_path: &str) {
    let source = normalize_path(old_path);
    let target = normalize_path(new_path);
    if source == target {
        return;
    }
    let existing = UrlRewrite::query()
        .filter(UrlRewrite::source_path.eq(source.clone()))
        .exists()
        .await
        .unwrap_or(false);
    if existing {
        return;
    }
    let _ = create!(UrlRewrite {
        source_path: source,
        target_path: target,
        status_code: 301_i64,
        is_active: true,
        hits: 0_i64,
    })
    .await;
}

pub fn new_token() -> String {
    // Two nanosecond stamps plus a process-unique counter; tokens are
    // single-purpose links, and uniqueness is enforced by the schema.
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!(
        "{nanos:x}{counter:x}{:x}",
        nanos.rotate_left(37) ^ (counter as u128 * 0x9e3779b97f4a7c15)
    )
}

pub fn slugify(value: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = true;
    for ch in value.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            last_dash = false;
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    slug.trim_matches('-').to_string()
}
