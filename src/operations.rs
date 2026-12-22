//! Phase 5 operations domain: admin notifications, spreadsheet
//! import/export (facade `excel`), and store reports. Reports are
//! store-domain queries over orders/products/customers: the facade
//! `analytics` package reports Google Analytics 4 traffic only and
//! cannot answer sales/tax/refund questions, so it is used only as an
//! optional traffic card on the reports page when configured.

use std::collections::{BTreeMap, HashMap, HashSet};

use laravel::model::create;
use laravel::time::{Dates, Timestamp, ToSpan};
use rupirate::excel::{Excel, Spreadsheet};
use rupirate::permission::Permissions;
use serde::Serialize;

use crate::inventory;
use crate::marketing::slugify;
use crate::models::{
    AdminNotification, Brand, Cart, CartItem, Category, Channel, Coupon, ImportRun, Order, OrderItem, Product, Refund,
    SearchTerm, TaxCategory, TaxRate, User,
};

// ---------- Admin notifications ----------

/// Recipients for an admin notification: full admins plus holders of
/// the section permission (when one is named).
pub async fn notification_recipients(permission: Option<&str>) -> Vec<User> {
    let users = User::query().get().await.unwrap_or_default();
    let mut recipients = Vec::new();
    for user in users {
        if crate::http::handlers::admin::is_admin(&user).await {
            recipients.push(user);
            continue;
        }
        if let Some(permission) = permission {
            let allowed = Permissions::new("web")
                .can("users", user.id, permission, Some("web"))
                .await
                .unwrap_or(false);
            if allowed {
                recipients.push(user);
            }
        }
    }
    recipients
}

/// Create one notification row per recipient. `dedupe_key` makes event
/// hooks idempotent per recipient (key is suffixed with the user id).
pub async fn notify_admins(
    kind: &str,
    title: &str,
    body: &str,
    url: Option<&str>,
    dedupe_key: Option<&str>,
    permission: Option<&str>,
) {
    for user in notification_recipients(permission).await {
        let key = dedupe_key.map(|k| format!("{k}:{}", user.id));
        if let Some(key) = &key {
            let exists = AdminNotification::query()
                .filter(AdminNotification::dedupe_key.eq(key.clone()))
                .first()
                .await
                .ok()
                .flatten()
                .is_some();
            if exists {
                continue;
            }
        }
        let _ = create!(AdminNotification {
            user_id: user.id,
            kind: kind.to_string(),
            title: title.to_string(),
            body: body.to_string(),
            url: url.map(str::to_string),
            dedupe_key: key,
            read_at: None::<Timestamp>,
        })
        .await;
    }
}

pub async fn unread_notification_count(user_id: i64) -> i64 {
    AdminNotification::query()
        .filter(AdminNotification::user_id.eq(user_id))
        .filter(AdminNotification::read_at.is_null())
        .count()
        .await
        .unwrap_or(0) as i64
}

// ---------- Spreadsheet helpers (facade excel) ----------

pub fn spreadsheet(name: &str, headings: &[&str], rows: Vec<Vec<String>>) -> Spreadsheet {
    let mut all = vec![headings.iter().map(|h| h.to_string()).collect::<Vec<_>>()];
    all.extend(rows);
    Spreadsheet::from_string_rows(name, all, true)
}

pub fn spreadsheet_bytes(sheet: &Spreadsheet, format: &str) -> laravel::Result<Vec<u8>> {
    let excel = Excel::default();
    let bytes = if format == "xlsx" {
        excel.write_xlsx(sheet)
    } else {
        excel.write_csv(sheet)
    }
    .map_err(|e| laravel::Error::msg(format!("spreadsheet write failed: {e}")))?;
    Ok(bytes)
}

fn cents(value: i64) -> String {
    format!("{}.{:02}", value / 100, (value % 100).abs())
}

fn opt(value: &Option<String>) -> String {
    value.clone().unwrap_or_default()
}

fn opt_cents(value: Option<i64>) -> String {
    value.map(cents).unwrap_or_default()
}

fn date(value: Timestamp) -> String {
    value.format("%Y-%m-%d %H:%M:%S")
}

// ---------- Exports ----------

pub const PRODUCT_EXPORT_HEADINGS: &[&str] = &[
    "name",
    "slug",
    "sku",
    "category_slug",
    "brand_slug",
    "product_type",
    "description",
    "price",
    "compare_at_price",
    "stock",
    "weight_grams",
    "is_featured",
    "is_active",
    "image_url",
    "meta_title",
    "meta_description",
];

pub async fn products_export() -> Spreadsheet {
    let products = Product::query()
        .order_by(Product::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let categories: HashMap<i64, String> = Category::query()
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|c| (c.id, c.slug))
        .collect();
    let brands: HashMap<i64, String> = Brand::query()
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|b| (b.id, b.slug))
        .collect();
    let rows = products
        .iter()
        .map(|p| {
            vec![
                p.name.clone(),
                p.slug.clone(),
                opt(&p.sku),
                categories.get(&p.category_id).cloned().unwrap_or_default(),
                p.brand_id.and_then(|id| brands.get(&id).cloned()).unwrap_or_default(),
                p.product_type.clone(),
                opt(&p.description),
                cents(p.price_cents),
                opt_cents(p.compare_at_price_cents),
                p.stock.to_string(),
                p.weight_grams.map(|w| w.to_string()).unwrap_or_default(),
                p.is_featured.to_string(),
                p.is_active.to_string(),
                opt(&p.image_url),
                opt(&p.meta_title),
                opt(&p.meta_description),
            ]
        })
        .collect();
    spreadsheet("products", PRODUCT_EXPORT_HEADINGS, rows)
}

pub async fn customers_export() -> Spreadsheet {
    let users = User::query().order_by(User::id.asc()).get().await.unwrap_or_default();
    let orders = Order::query().get().await.unwrap_or_default();
    let mut totals: HashMap<i64, (i64, i64)> = HashMap::new();
    for order in &orders {
        if let Some(user_id) = order.user_id {
            let entry = totals.entry(user_id).or_default();
            entry.0 += 1;
            if order.payment_status == "paid" {
                entry.1 += order.total_cents;
            }
        }
    }
    let rows = users
        .iter()
        .map(|u| {
            let (count, spent) = totals.get(&u.id).copied().unwrap_or_default();
            vec![
                u.id.to_string(),
                u.name.clone(),
                u.email.clone(),
                opt(&u.phone),
                u.role.clone(),
                u.customer_group_id.map(|id| id.to_string()).unwrap_or_default(),
                count.to_string(),
                cents(spent),
                date(u.created_at),
            ]
        })
        .collect();
    spreadsheet(
        "customers",
        &[
            "id",
            "name",
            "email",
            "phone",
            "role",
            "customer_group_id",
            "orders",
            "total_spent",
            "created_at",
        ],
        rows,
    )
}

pub async fn orders_export() -> Spreadsheet {
    let orders = Order::query()
        .order_by(Order::id.desc())
        .get()
        .await
        .unwrap_or_default();
    let channels: HashMap<i64, String> = Channel::query()
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|c| (c.id, c.code))
        .collect();
    let rows = orders
        .iter()
        .map(|o| {
            vec![
                o.number.clone(),
                date(o.created_at),
                o.customer_name.clone(),
                o.customer_email.clone(),
                o.status.clone(),
                o.payment_status.clone(),
                o.channel_id
                    .and_then(|id| channels.get(&id).cloned())
                    .unwrap_or_default(),
                o.currency.clone(),
                cents(o.subtotal_cents),
                cents(o.discount_cents + o.rule_discount_cents),
                cents(o.tax_cents),
                cents(o.shipping_cents),
                cents(o.total_cents),
                opt(&o.coupon_code),
                opt(&o.shipping_method_code),
                opt(&o.payment_method_code),
            ]
        })
        .collect();
    spreadsheet(
        "orders",
        &[
            "number",
            "created_at",
            "customer_name",
            "customer_email",
            "status",
            "payment_status",
            "channel",
            "currency",
            "subtotal",
            "discount",
            "tax",
            "shipping",
            "total",
            "coupon_code",
            "shipping_method",
            "payment_method",
        ],
        rows,
    )
}

pub async fn tax_rates_export() -> Spreadsheet {
    let categories: HashMap<i64, String> = TaxCategory::query()
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|c| (c.id, c.code))
        .collect();
    let rates = TaxRate::query()
        .order_by(TaxRate::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let rows = rates
        .iter()
        .map(|rate| {
            vec![
                categories.get(&rate.tax_category_id).cloned().unwrap_or_default(),
                rate.name.clone(),
                format!(
                    "{}.{:02}",
                    rate.percent_basis_points / 100,
                    (rate.percent_basis_points % 100).abs()
                ),
                opt(&rate.country),
                opt(&rate.state),
                opt(&rate.postcode),
                rate.is_active.to_string(),
                rate.position.to_string(),
            ]
        })
        .collect();
    spreadsheet(
        "tax-rates",
        &[
            "tax_category_code",
            "name",
            "percent",
            "country",
            "state",
            "postcode",
            "is_active",
            "position",
        ],
        rows,
    )
}

pub fn product_template() -> Spreadsheet {
    spreadsheet(
        "products-template",
        PRODUCT_EXPORT_HEADINGS,
        vec![vec![
            "Example Widget".into(),
            "example-widget".into(),
            "SKU-EXAMPLE".into(),
            "uncategorized".into(),
            "".into(),
            "simple".into(),
            "An example product row. Delete before importing.".into(),
            "19.99".into(),
            "24.99".into(),
            "25".into(),
            "500".into(),
            "false".into(),
            "true".into(),
            "".into(),
            "".into(),
            "".into(),
        ]],
    )
}

// ---------- Product import ----------

#[derive(Debug, Clone, Serialize)]
pub struct ImportRowReport {
    pub row: usize,
    pub status: String, // created | updated | skipped | error
    pub message: String,
}

#[derive(Debug, Default)]
pub struct ImportOutcome {
    pub total: i64,
    pub created: i64,
    pub updated: i64,
    pub skipped: i64,
    pub errors: i64,
    pub report: Vec<ImportRowReport>,
}

fn parse_price_cents(raw: &str) -> Option<i64> {
    let raw = raw.trim().trim_start_matches('$');
    if raw.is_empty() {
        return None;
    }
    // Exact decimal parsing, no floats for money.
    let (negative, raw) = match raw.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, raw),
    };
    let (whole, fraction) = match raw.split_once('.') {
        Some((w, f)) => (w, f),
        None => (raw, ""),
    };
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    if !whole.chars().all(|c| c.is_ascii_digit()) || !fraction.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let whole: i64 = if whole.is_empty() { 0 } else { whole.parse().ok()? };
    let mut fraction = fraction.to_string();
    while fraction.len() < 2 {
        fraction.push('0');
    }
    let round_up = fraction.len() > 2 && fraction.as_bytes()[2] >= b'5';
    let fraction: i64 = fraction[..2].parse().ok()?;
    let cents = whole * 100 + fraction + i64::from(round_up);
    Some(if negative { -cents } else { cents })
}

fn parse_bool(raw: &str, default: bool) -> Option<bool> {
    match raw.trim().to_lowercase().as_str() {
        "" => Some(default),
        "true" | "1" | "yes" => Some(true),
        "false" | "0" | "no" => Some(false),
        _ => None,
    }
}

fn cell<'a>(row: &'a HashMap<String, String>, key: &str) -> &'a str {
    row.get(key).map(|v| v.trim()).unwrap_or("")
}

/// Validate and apply product rows. Existing products match by slug,
/// then SKU. In dry-run mode everything is validated and counted but
/// nothing is written. Stock goes through inventory so per-source
/// truth and the mirror column stay consistent.
pub async fn import_products(rows: Vec<HashMap<String, String>>, dry_run: bool) -> ImportOutcome {
    let mut outcome = ImportOutcome::default();
    let categories: HashMap<String, i64> = Category::query()
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|c| (c.slug, c.id))
        .collect();
    let brands: HashMap<String, i64> = Brand::query()
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|b| (b.slug, b.id))
        .collect();
    let existing = Product::query().get().await.unwrap_or_default();
    let mut by_slug: HashMap<String, Product> = existing.iter().map(|p| (p.slug.clone(), p.clone())).collect();
    let mut by_sku: HashMap<String, Product> = existing
        .iter()
        .filter_map(|p| p.sku.clone().map(|sku| (sku, p.clone())))
        .collect();
    let mut seen_slugs: HashSet<String> = HashSet::new();

    for (index, row) in rows.iter().enumerate() {
        let row_number = index + 2; // header is row 1
        outcome.total += 1;
        let fail = |outcome: &mut ImportOutcome, message: String| {
            outcome.errors += 1;
            outcome.report.push(ImportRowReport {
                row: row_number,
                status: "error".into(),
                message,
            });
        };

        let name = cell(row, "name");
        if name.is_empty() {
            fail(&mut outcome, "name is required".into());
            continue;
        }
        let slug_raw = cell(row, "slug");
        let slug = if slug_raw.is_empty() {
            slugify(name)
        } else {
            slugify(slug_raw)
        };
        if slug.is_empty() {
            fail(&mut outcome, "slug could not be derived from name".into());
            continue;
        }
        if !seen_slugs.insert(slug.clone()) {
            outcome.skipped += 1;
            outcome.report.push(ImportRowReport {
                row: row_number,
                status: "skipped".into(),
                message: format!("duplicate slug '{slug}' in file"),
            });
            continue;
        }
        let price = match parse_price_cents(cell(row, "price")) {
            Some(price) if price >= 0 => price,
            _ => {
                fail(&mut outcome, format!("invalid price '{}'", cell(row, "price")));
                continue;
            }
        };
        let compare_at = if cell(row, "compare_at_price").is_empty() {
            None
        } else {
            match parse_price_cents(cell(row, "compare_at_price")) {
                Some(price) if price >= 0 => Some(price),
                _ => {
                    fail(
                        &mut outcome,
                        format!("invalid compare_at_price '{}'", cell(row, "compare_at_price")),
                    );
                    continue;
                }
            }
        };
        let stock: i64 = if cell(row, "stock").is_empty() {
            0
        } else {
            match cell(row, "stock").parse() {
                Ok(stock) if stock >= 0 => stock,
                _ => {
                    fail(&mut outcome, format!("invalid stock '{}'", cell(row, "stock")));
                    continue;
                }
            }
        };
        let weight: Option<i64> = if cell(row, "weight_grams").is_empty() {
            None
        } else {
            match cell(row, "weight_grams").parse() {
                Ok(weight) if weight >= 0 => Some(weight),
                _ => {
                    fail(
                        &mut outcome,
                        format!("invalid weight_grams '{}'", cell(row, "weight_grams")),
                    );
                    continue;
                }
            }
        };
        let category_slug = cell(row, "category_slug");
        let category_id = if category_slug.is_empty() {
            match categories.get("uncategorized") {
                Some(id) => *id,
                None => {
                    fail(&mut outcome, "category_slug is required".into());
                    continue;
                }
            }
        } else {
            match categories.get(category_slug) {
                Some(id) => *id,
                None => {
                    fail(&mut outcome, format!("unknown category_slug '{category_slug}'"));
                    continue;
                }
            }
        };
        let brand_slug = cell(row, "brand_slug");
        let brand_id = if brand_slug.is_empty() {
            None
        } else {
            match brands.get(brand_slug) {
                Some(id) => Some(*id),
                None => {
                    fail(&mut outcome, format!("unknown brand_slug '{brand_slug}'"));
                    continue;
                }
            }
        };
        let product_type = {
            let raw = cell(row, "product_type");
            if raw.is_empty() { "simple" } else { raw }
        };
        if !crate::models::PRODUCT_TYPES.contains(&product_type) {
            fail(&mut outcome, format!("unknown product_type '{product_type}'"));
            continue;
        }
        let is_featured = match parse_bool(cell(row, "is_featured"), false) {
            Some(value) => value,
            None => {
                fail(
                    &mut outcome,
                    format!("invalid is_featured '{}'", cell(row, "is_featured")),
                );
                continue;
            }
        };
        let is_active = match parse_bool(cell(row, "is_active"), true) {
            Some(value) => value,
            None => {
                fail(&mut outcome, format!("invalid is_active '{}'", cell(row, "is_active")));
                continue;
            }
        };
        let sku = {
            let raw = cell(row, "sku");
            if raw.is_empty() { None } else { Some(raw.to_string()) }
        };
        let optional = |key: &str| {
            let raw = cell(row, key);
            if raw.is_empty() { None } else { Some(raw.to_string()) }
        };

        let existing_product = by_slug
            .get(&slug)
            .cloned()
            .or_else(|| sku.as_ref().and_then(|sku| by_sku.get(sku).cloned()));

        if dry_run {
            if existing_product.is_some() {
                outcome.updated += 1;
                outcome.report.push(ImportRowReport {
                    row: row_number,
                    status: "updated".into(),
                    message: format!("would update '{slug}'"),
                });
            } else {
                outcome.created += 1;
                outcome.report.push(ImportRowReport {
                    row: row_number,
                    status: "created".into(),
                    message: format!("would create '{slug}'"),
                });
            }
            continue;
        }

        let result: laravel::Result<Product> = async {
            match &existing_product {
                Some(product) => {
                    Product::query()
                        .filter(Product::id.eq(product.id))
                        .update()
                        .category_id(category_id)
                        .brand_id(brand_id)
                        .product_type(product_type.to_string())
                        .name(name.to_string())
                        .slug(slug.clone())
                        .description(optional("description"))
                        .price_cents(price)
                        .compare_at_price_cents(compare_at)
                        .sku(sku.clone())
                        .image_url(optional("image_url"))
                        .meta_title(optional("meta_title"))
                        .meta_description(optional("meta_description"))
                        .weight_grams(weight)
                        .is_featured(is_featured)
                        .is_active(is_active)
                        .await?;
                    Ok(Product::find(product.id).await?.unwrap_or_else(|| product.clone()))
                }
                None => {
                    create!(Product {
                        category_id,
                        brand_id,
                        product_type: product_type.to_string(),
                        name: name.to_string(),
                        slug: slug.clone(),
                        description: optional("description"),
                        price_cents: price,
                        compare_at_price_cents: compare_at,
                        stock: 0_i64,
                        sku: sku.clone(),
                        image_url: optional("image_url"),
                        meta_title: optional("meta_title"),
                        meta_description: optional("meta_description"),
                        weight_grams: weight,
                        is_featured,
                        is_active,
                    })
                    .await
                }
            }
        }
        .await;

        match result {
            Ok(product) => {
                let pool = inventory::Pool::product(product.id);
                if let Err(error) = inventory::set_available(pool, stock, "import").await {
                    fail(&mut outcome, format!("stock update failed: {error}"));
                    continue;
                }
                let updated = existing_product.is_some();
                if updated {
                    outcome.updated += 1;
                } else {
                    outcome.created += 1;
                }
                outcome.report.push(ImportRowReport {
                    row: row_number,
                    status: if updated { "updated".into() } else { "created".into() },
                    message: format!("{} '{slug}'", if updated { "updated" } else { "created" }),
                });
                by_slug.insert(slug.clone(), product.clone());
                if let Some(sku) = &product.sku {
                    by_sku.insert(sku.clone(), product);
                }
            }
            Err(error) => fail(&mut outcome, format!("save failed: {error}")),
        }
    }
    outcome
}

/// Parse an uploaded spreadsheet into heading-keyed rows via facade
/// excel (CSV and XLSX share the reader).
pub fn parse_import_rows(bytes: &[u8], format: &str) -> Result<Vec<HashMap<String, String>>, String> {
    let excel = Excel::default();
    let sheet = excel
        .read(bytes, format)
        .map_err(|e| format!("could not read {format} file: {e}"))?;
    let first = sheet.sheets.first().ok_or_else(|| "file has no sheets".to_string())?;
    let headings: Vec<String> = first.headings().iter().map(|h| h.trim().to_lowercase()).collect();
    if !headings.iter().any(|h| h == "name") || !headings.iter().any(|h| h == "price") {
        return Err("file must have at least 'name' and 'price' columns".into());
    }
    Ok(first
        .rows_as_maps()
        .into_iter()
        .map(|row| {
            row.into_iter()
                .map(|(key, value)| (key.trim().to_lowercase(), value))
                .collect()
        })
        .filter(|row: &HashMap<String, String>| row.values().any(|v| !v.trim().is_empty()))
        .collect())
}

/// Run an import to completion and persist counts + report on the run.
pub async fn execute_import(run: &ImportRun, bytes: &[u8]) -> laravel::Result<()> {
    let _ = ImportRun::query()
        .filter(ImportRun::id.eq(run.id))
        .update()
        .status("running".to_string())
        .await;
    match parse_import_rows(bytes, &run.format) {
        Ok(rows) => {
            let outcome = import_products(rows, run.dry_run).await;
            let report = serde_json::to_string(&outcome.report).unwrap_or_else(|_| "[]".into());
            ImportRun::query()
                .filter(ImportRun::id.eq(run.id))
                .update()
                .status("completed".to_string())
                .total_rows(outcome.total)
                .created_count(outcome.created)
                .updated_count(outcome.updated)
                .skipped_count(outcome.skipped)
                .error_count(outcome.errors)
                .report(Some(report))
                .await?;
            notify_admins(
                "import",
                "Product import finished",
                &format!(
                    "{}: {} created, {} updated, {} skipped, {} errors{}",
                    run.filename,
                    outcome.created,
                    outcome.updated,
                    outcome.skipped,
                    outcome.errors,
                    if run.dry_run { " (dry run)" } else { "" }
                ),
                Some("/admin/import-export"),
                Some(&format!("import:{}", run.id)),
                Some("import_export.manage"),
            )
            .await;
        }
        Err(message) => {
            let report = serde_json::json!([{
                "row": 0, "status": "error", "message": message,
            }])
            .to_string();
            ImportRun::query()
                .filter(ImportRun::id.eq(run.id))
                .update()
                .status("failed".to_string())
                .error_count(1_i64)
                .report(Some(report))
                .await?;
        }
    }
    Ok(())
}

// ---------- Reports ----------

#[derive(Debug, Clone, Default)]
pub struct ReportFilter {
    pub from: Option<String>, // YYYY-MM-DD inclusive
    pub to: Option<String>,   // YYYY-MM-DD inclusive
    pub channel_id: Option<i64>,
}

impl ReportFilter {
    fn includes(&self, created_at: Timestamp, channel_id: Option<i64>) -> bool {
        let day = created_at.format("%Y-%m-%d");
        if self.from.as_deref().is_some_and(|from| day.as_str() < from) {
            return false;
        }
        if self.to.as_deref().is_some_and(|to| day.as_str() > to) {
            return false;
        }
        if self.channel_id.is_some_and(|channel| channel_id != Some(channel)) {
            return false;
        }
        true
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ReportTable {
    pub key: String,
    pub title: String,
    pub headings: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// Numeric series for the dashboard/report bars (label, value).
    pub series: Vec<(String, i64)>,
}

fn table(key: &str, title: &str, headings: &[&str], rows: Vec<Vec<String>>, series: Vec<(String, i64)>) -> ReportTable {
    ReportTable {
        key: key.into(),
        title: title.into(),
        headings: headings.iter().map(|h| h.to_string()).collect(),
        rows,
        series,
    }
}

async fn filtered_orders(filter: &ReportFilter) -> Vec<Order> {
    Order::query()
        .order_by(Order::id.asc())
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|o| filter.includes(o.created_at, o.channel_id))
        .collect()
}

fn is_sale(order: &Order) -> bool {
    order.status != "cancelled"
}

/// Every report the admin can view/export. Sales count non-cancelled
/// orders; money is base-currency cents rendered as decimals.
pub async fn report(key: &str, filter: &ReportFilter) -> Option<ReportTable> {
    match key {
        "sales_by_period" => {
            let orders = filtered_orders(filter).await;
            let mut by_day: BTreeMap<String, (i64, i64, i64)> = BTreeMap::new();
            for order in orders.iter().filter(|o| is_sale(o)) {
                let entry = by_day.entry(order.created_at.format("%Y-%m-%d")).or_default();
                entry.0 += 1;
                entry.1 += order.total_cents;
                entry.2 += order.tax_cents;
            }
            let series = by_day
                .iter()
                .map(|(day, (_, total, _))| (day.clone(), *total))
                .collect();
            let rows = by_day
                .into_iter()
                .map(|(day, (count, total, tax))| vec![day, count.to_string(), cents(total), cents(tax)])
                .collect();
            Some(table(
                key,
                "Sales by day",
                &["date", "orders", "revenue", "tax"],
                rows,
                series,
            ))
        }
        "sales_by_product" => {
            let orders = filtered_orders(filter).await;
            let order_ids: HashSet<i64> = orders.iter().filter(|o| is_sale(o)).map(|o| o.id).collect();
            let items = OrderItem::query().get().await.unwrap_or_default();
            let mut by_product: HashMap<String, (i64, i64)> = HashMap::new();
            for item in items.iter().filter(|i| order_ids.contains(&i.order_id)) {
                let entry = by_product.entry(item.product_name.clone()).or_default();
                entry.0 += item.quantity;
                entry.1 += item.line_total_cents;
            }
            let mut sorted: Vec<_> = by_product.into_iter().collect();
            sorted.sort_by_key(|a| std::cmp::Reverse(a.1.1));
            let series = sorted
                .iter()
                .take(10)
                .map(|(name, (_, total))| (name.clone(), *total))
                .collect();
            let rows = sorted
                .into_iter()
                .map(|(name, (qty, total))| vec![name, qty.to_string(), cents(total)])
                .collect();
            Some(table(
                key,
                "Sales by product",
                &["product", "quantity", "revenue"],
                rows,
                series,
            ))
        }
        "sales_by_category" => {
            let orders = filtered_orders(filter).await;
            let order_ids: HashSet<i64> = orders.iter().filter(|o| is_sale(o)).map(|o| o.id).collect();
            let products: HashMap<i64, i64> = Product::query()
                .get()
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|p| (p.id, p.category_id))
                .collect();
            let categories: HashMap<i64, String> = Category::query()
                .get()
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|c| (c.id, c.name))
                .collect();
            let items = OrderItem::query().get().await.unwrap_or_default();
            let mut by_category: HashMap<String, (i64, i64)> = HashMap::new();
            for item in items.iter().filter(|i| order_ids.contains(&i.order_id)) {
                let name = item
                    .product_id
                    .and_then(|pid| products.get(&pid))
                    .and_then(|cid| categories.get(cid))
                    .cloned()
                    .unwrap_or_else(|| "Unknown".into());
                let entry = by_category.entry(name).or_default();
                entry.0 += item.quantity;
                entry.1 += item.line_total_cents;
            }
            let mut sorted: Vec<_> = by_category.into_iter().collect();
            sorted.sort_by_key(|a| std::cmp::Reverse(a.1.1));
            let series = sorted.iter().map(|(name, (_, total))| (name.clone(), *total)).collect();
            let rows = sorted
                .into_iter()
                .map(|(name, (qty, total))| vec![name, qty.to_string(), cents(total)])
                .collect();
            Some(table(
                key,
                "Sales by category",
                &["category", "quantity", "revenue"],
                rows,
                series,
            ))
        }
        "sales_by_channel" => {
            let orders = filtered_orders(filter).await;
            let channels: HashMap<i64, String> = Channel::query()
                .get()
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|c| (c.id, c.name))
                .collect();
            let mut by_channel: HashMap<String, (i64, i64)> = HashMap::new();
            for order in orders.iter().filter(|o| is_sale(o)) {
                let name = order
                    .channel_id
                    .and_then(|id| channels.get(&id).cloned())
                    .unwrap_or_else(|| "Default".into());
                let entry = by_channel.entry(name).or_default();
                entry.0 += 1;
                entry.1 += order.total_cents;
            }
            let mut sorted: Vec<_> = by_channel.into_iter().collect();
            sorted.sort_by_key(|a| std::cmp::Reverse(a.1.1));
            let series = sorted.iter().map(|(name, (_, total))| (name.clone(), *total)).collect();
            let rows = sorted
                .into_iter()
                .map(|(name, (count, total))| vec![name, count.to_string(), cents(total)])
                .collect();
            Some(table(
                key,
                "Sales by channel",
                &["channel", "orders", "revenue"],
                rows,
                series,
            ))
        }
        "tax" => {
            let orders = filtered_orders(filter).await;
            let mut by_rate: BTreeMap<i64, (i64, i64)> = BTreeMap::new();
            let order_ids: HashSet<i64> = orders.iter().filter(|o| is_sale(o)).map(|o| o.id).collect();
            let items = OrderItem::query().get().await.unwrap_or_default();
            for item in items.iter().filter(|i| order_ids.contains(&i.order_id)) {
                let entry = by_rate.entry(item.tax_rate_basis_points.unwrap_or(0)).or_default();
                entry.0 += item.line_total_cents;
                entry.1 += item.tax_cents;
            }
            let series = by_rate
                .iter()
                .map(|(rate, (_, tax))| (format!("{:.2}%", *rate as f64 / 100.0), *tax))
                .collect();
            let rows = by_rate
                .into_iter()
                .map(|(rate, (taxable, tax))| vec![format!("{:.2}%", rate as f64 / 100.0), cents(taxable), cents(tax)])
                .collect();
            Some(table(
                key,
                "Tax collected",
                &["rate", "taxable_sales", "tax"],
                rows,
                series,
            ))
        }
        "shipping" => {
            let orders = filtered_orders(filter).await;
            let mut by_method: HashMap<String, (i64, i64)> = HashMap::new();
            for order in orders.iter().filter(|o| is_sale(o)) {
                let name = order
                    .shipping_method_title
                    .clone()
                    .or_else(|| order.shipping_method_code.clone())
                    .unwrap_or_else(|| "None".into());
                let entry = by_method.entry(name).or_default();
                entry.0 += 1;
                entry.1 += order.shipping_cents;
            }
            let mut sorted: Vec<_> = by_method.into_iter().collect();
            sorted.sort_by_key(|a| std::cmp::Reverse(a.1.1));
            let series = sorted.iter().map(|(name, (_, total))| (name.clone(), *total)).collect();
            let rows = sorted
                .into_iter()
                .map(|(name, (count, total))| vec![name, count.to_string(), cents(total)])
                .collect();
            Some(table(
                key,
                "Shipping charged",
                &["method", "orders", "shipping_revenue"],
                rows,
                series,
            ))
        }
        "refunds" => {
            let orders = filtered_orders(filter).await;
            let order_numbers: HashMap<i64, String> = orders.iter().map(|o| (o.id, o.number.clone())).collect();
            let refunds = Refund::query()
                .order_by(Refund::id.desc())
                .get()
                .await
                .unwrap_or_default()
                .into_iter()
                .filter(|r| filter.includes(r.created_at, None))
                .filter(|r| filter.channel_id.is_none() || order_numbers.contains_key(&r.order_id))
                .collect::<Vec<_>>();
            let series = vec![(
                "refunded".to_string(),
                refunds.iter().map(|r| r.amount_cents).sum::<i64>(),
            )];
            let rows = refunds
                .iter()
                .map(|r| {
                    vec![
                        r.number.clone(),
                        date(r.created_at),
                        order_numbers.get(&r.order_id).cloned().unwrap_or_default(),
                        r.status.clone(),
                        cents(r.amount_cents),
                        opt(&r.reason),
                    ]
                })
                .collect();
            Some(table(
                key,
                "Refunds",
                &["number", "date", "order", "status", "amount", "reason"],
                rows,
                series,
            ))
        }
        "customers_new" => {
            let users = User::query()
                .order_by(User::id.desc())
                .get()
                .await
                .unwrap_or_default()
                .into_iter()
                .filter(|u| filter.includes(u.created_at, None))
                .collect::<Vec<_>>();
            let mut by_day: BTreeMap<String, i64> = BTreeMap::new();
            for user in &users {
                *by_day.entry(user.created_at.format("%Y-%m-%d")).or_default() += 1;
            }
            let series = by_day.into_iter().collect();
            let rows = users
                .iter()
                .map(|u| vec![date(u.created_at), u.name.clone(), u.email.clone(), u.role.clone()])
                .collect();
            Some(table(
                key,
                "New customers",
                &["joined", "name", "email", "role"],
                rows,
                series,
            ))
        }
        "customers_top" => {
            let orders = filtered_orders(filter).await;
            let mut by_customer: HashMap<String, (String, i64, i64)> = HashMap::new();
            for order in orders.iter().filter(|o| is_sale(o)) {
                let entry = by_customer
                    .entry(order.customer_email.clone())
                    .or_insert_with(|| (order.customer_name.clone(), 0, 0));
                entry.1 += 1;
                entry.2 += order.total_cents;
            }
            let mut sorted: Vec<_> = by_customer.into_iter().collect();
            sorted.sort_by_key(|a| std::cmp::Reverse(a.1.2));
            let series = sorted
                .iter()
                .take(10)
                .map(|(_, (name, _, total))| (name.clone(), *total))
                .collect();
            let rows = sorted
                .into_iter()
                .take(100)
                .map(|(email, (name, count, total))| vec![name, email, count.to_string(), cents(total)])
                .collect();
            Some(table(
                key,
                "Top customers",
                &["name", "email", "orders", "revenue"],
                rows,
                series,
            ))
        }
        "abandoned_carts" => {
            // A cart counts as abandoned when it still holds items and
            // has not been touched for 24 hours; checkout empties the
            // cart, so anything left with items never converted.
            let cutoff = laravel::now().minus(24.hours()).timestamp();
            let carts = Cart::query().get().await.unwrap_or_default();
            let items = CartItem::query().get().await.unwrap_or_default();
            let mut by_cart: HashMap<i64, (i64, i64)> = HashMap::new();
            for item in &items {
                let entry = by_cart.entry(item.cart_id).or_default();
                entry.0 += item.quantity;
                entry.1 += item.quantity * item.unit_price_cents;
            }
            let users: HashMap<i64, String> = User::query()
                .get()
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|u| (u.id, u.email))
                .collect();
            let mut rows = Vec::new();
            let mut total_value = 0_i64;
            for cart in carts
                .iter()
                .filter(|c| c.updated_at <= cutoff)
                .filter(|c| filter.includes(c.updated_at, None))
            {
                let Some((qty, value)) = by_cart.get(&cart.id).copied() else {
                    continue;
                };
                if qty == 0 {
                    continue;
                }
                total_value += value;
                rows.push(vec![
                    cart.id.to_string(),
                    date(cart.updated_at),
                    cart.user_id
                        .and_then(|id| users.get(&id).cloned())
                        .unwrap_or_else(|| "guest".into()),
                    qty.to_string(),
                    cents(value),
                ]);
            }
            Some(table(
                key,
                "Abandoned carts (items held, untouched 24h+)",
                &["cart", "last_active", "customer", "items", "value"],
                rows,
                vec![("abandoned_value".into(), total_value)],
            ))
        }
        "low_stock" => {
            let pools = inventory::low_stock_pools().await;
            let mut rows = Vec::new();
            for (product, variant, available) in &pools {
                rows.push(vec![
                    product.name.clone(),
                    variant
                        .as_ref()
                        .and_then(|v| v.sku.clone())
                        .or_else(|| product.sku.clone())
                        .unwrap_or_default(),
                    variant.as_ref().map(|v| v.id.to_string()).unwrap_or_default(),
                    available.to_string(),
                    product.low_stock_threshold.to_string(),
                ]);
            }
            Some(table(
                key,
                "Low stock",
                &["product", "sku", "variant_id", "available", "threshold"],
                rows,
                vec![("low_stock_pools".into(), pools.len() as i64)],
            ))
        }
        "search_terms" => {
            let terms = SearchTerm::query()
                .order_by(SearchTerm::searches.desc())
                .get()
                .await
                .unwrap_or_default()
                .into_iter()
                .filter(|t| t.last_searched_at.map(|at| filter.includes(at, None)).unwrap_or(true))
                .collect::<Vec<_>>();
            let series = terms.iter().take(10).map(|t| (t.term.clone(), t.searches)).collect();
            let rows = terms
                .iter()
                .map(|t| {
                    vec![
                        t.term.clone(),
                        t.searches.to_string(),
                        t.zero_result_searches.to_string(),
                        t.last_results_count.to_string(),
                        t.last_searched_at.map(date).unwrap_or_default(),
                    ]
                })
                .collect();
            Some(table(
                key,
                "Search terms",
                &[
                    "term",
                    "searches",
                    "zero_result_searches",
                    "last_results",
                    "last_searched",
                ],
                rows,
                series,
            ))
        }
        "coupon_usage" => {
            let orders = filtered_orders(filter).await;
            let mut used: HashMap<String, (i64, i64)> = HashMap::new();
            for order in orders.iter().filter(|o| is_sale(o)) {
                if let Some(code) = &order.coupon_code {
                    let entry = used.entry(code.clone()).or_default();
                    entry.0 += 1;
                    entry.1 += order.discount_cents;
                }
            }
            let coupons = Coupon::query().get().await.unwrap_or_default();
            let mut rows = Vec::new();
            let mut series = Vec::new();
            for coupon in &coupons {
                let (count, discount) = used.get(&coupon.code).copied().unwrap_or_default();
                series.push((coupon.code.clone(), discount));
                rows.push(vec![
                    coupon.code.clone(),
                    coupon.kind.clone(),
                    count.to_string(),
                    coupon.used_count.to_string(),
                    cents(discount),
                    coupon.is_active.to_string(),
                ]);
            }
            Some(table(
                key,
                "Coupon usage",
                &[
                    "code",
                    "kind",
                    "orders_in_range",
                    "used_count_total",
                    "discount_in_range",
                    "active",
                ],
                rows,
                series,
            ))
        }
        _ => None,
    }
}

pub const REPORT_KEYS: &[(&str, &str)] = &[
    ("sales_by_period", "Sales by day"),
    ("sales_by_product", "Sales by product"),
    ("sales_by_category", "Sales by category"),
    ("sales_by_channel", "Sales by channel"),
    ("tax", "Tax collected"),
    ("shipping", "Shipping charged"),
    ("refunds", "Refunds"),
    ("customers_new", "New customers"),
    ("customers_top", "Top customers"),
    ("abandoned_carts", "Abandoned carts"),
    ("low_stock", "Low stock"),
    ("search_terms", "Search terms"),
    ("coupon_usage", "Coupon usage"),
];

/// Daily revenue series for the dashboard chart (last 14 days).
pub async fn dashboard_sales_series() -> Vec<(String, i64)> {
    let from = laravel::now().minus(13.days()).format("%Y-%m-%d");
    let filter = ReportFilter {
        from: Some(from),
        to: None,
        channel_id: None,
    };
    report("sales_by_period", &filter)
        .await
        .map(|table| table.series)
        .unwrap_or_default()
}
