use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::admin::ensure_permission;
use crate::models::{
    AttributeFamily, AttributeOption, Brand, CatalogAttribute, Category, Channel, ChannelProduct, Product,
    ProductAttribute, ProductComponent, ProductDownload, ProductImage, ProductRelation, ProductTranslation,
    ProductVariant, TaxCategory, User,
};
use crate::store_context;
use crate::variants;
use laravel::validation::invalid;

fn default_true() -> bool {
    true
}

fn default_product_type() -> String {
    "simple".to_string()
}

fn default_backorder_policy() -> String {
    "deny".to_string()
}

fn default_low_stock_threshold() -> i64 {
    5
}

/// Push form stock values into per-source inventory (delta lands on the
/// default source as an adjustment; see crate::inventory).
async fn sync_inventory_stock(product: &Product) -> laravel::Result<()> {
    crate::inventory::set_available(
        crate::inventory::Pool::product(product.id),
        product.stock,
        "product form",
    )
    .await?;
    let variants = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product.id))
        .get()
        .await?;
    for variant in variants {
        crate::inventory::set_available(
            crate::inventory::Pool::variant(product.id, variant.id),
            variant.stock,
            "variant form",
        )
        .await?;
    }
    Ok(())
}

fn validate_variant_options(variants: &[ProductVariantInput]) -> laravel::Result<()> {
    for variant in variants {
        if let Some(options) = variant.options.as_deref().filter(|o| !o.trim().is_empty()) {
            match serde_json::from_str::<serde_json::Value>(options) {
                Ok(serde_json::Value::Object(_)) => {}
                _ => invalid!(variants => "Variant options must be a JSON object, e.g. {\"color\":\"red\"}."),
            }
        }
    }
    Ok(())
}

async fn sync_variants(product_id: i64, variants: Vec<ProductVariantInput>) -> laravel::Result<()> {
    let existing = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product_id))
        .get()
        .await?;
    let kept_ids: Vec<i64> = variants.iter().filter_map(|v| v.id).collect();
    for variant in existing {
        if !kept_ids.contains(&variant.id) {
            variant.delete().await?;
        }
    }
    for (i, input) in variants.into_iter().enumerate() {
        let sku = input.sku.filter(|s| !s.trim().is_empty());
        let name = input.name.trim().to_string();
        let price_cents = input.price_cents;
        let compare_at_price_cents = input.compare_at_price_cents;
        let stock = input.stock;
        let image_url = input.image_url.filter(|s| !s.trim().is_empty());
        let options = input.options.filter(|s| !s.trim().is_empty());
        let is_active = input.is_active;
        let position = i as i64;
        let mut updated = false;
        if let Some(id) = input.id
            && let Some(mut variant) = ProductVariant::find(id).await?
            && variant.product_id == product_id
        {
            laravel::model::update!(variant {
                sku: sku.clone(),
                name: name.clone(),
                price_cents,
                compare_at_price_cents,
                stock,
                image_url: image_url.clone(),
                options: options.clone(),
                is_active,
                position
            })
            .await?;
            updated = true;
        }
        if !updated {
            let _ = create!(ProductVariant {
                product_id,
                sku,
                name,
                price_cents,
                compare_at_price_cents,
                stock,
                image_url,
                options,
                is_active,
                position,
            })
            .await?;
        }
    }
    Ok(())
}

async fn families() -> Vec<AttributeFamily> {
    AttributeFamily::query()
        .order_by(AttributeFamily::position.asc())
        .order_by(AttributeFamily::name.asc())
        .get()
        .await
        .unwrap_or_default()
}

async fn sync_product_channels(product_id: i64, channel_ids: Vec<i64>) -> laravel::Result<()> {
    ChannelProduct::query()
        .filter(ChannelProduct::product_id.eq(product_id))
        .delete()
        .await?;
    let mut seen = std::collections::HashSet::new();
    for channel_id in channel_ids {
        if seen.insert(channel_id) && Channel::find(channel_id).await?.is_some() {
            let _ = create!(ChannelProduct { channel_id, product_id }).await?;
        }
    }
    Ok(())
}

async fn sync_product_translations(product_id: i64, translations: Vec<TranslationInput>) -> laravel::Result<()> {
    ProductTranslation::query()
        .filter(ProductTranslation::product_id.eq(product_id))
        .delete()
        .await?;
    for translation in translations {
        let name = translation.name.filter(|value| !value.trim().is_empty());
        let description = translation.description.filter(|value| !value.trim().is_empty());
        if name.is_none() && description.is_none() {
            continue;
        }
        let _ = create!(ProductTranslation {
            product_id,
            locale_code: translation.locale_code.trim().to_string(),
            name,
            description,
        })
        .await?;
    }
    Ok(())
}

async fn platform_props() -> (Vec<Channel>, Vec<crate::models::StoreLocale>, Vec<TaxCategory>) {
    store_context::ensure_defaults().await;
    let channels = Channel::query()
        .order_by(Channel::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let locales = store_context::active_locales().await;
    let tax_categories = TaxCategory::query()
        .order_by(TaxCategory::name.asc())
        .get()
        .await
        .unwrap_or_default();
    (channels, locales, tax_categories)
}

async fn all_products(exclude_id: Option<i64>) -> Vec<serde_json::Value> {
    let products = Product::query()
        .order_by(Product::name.asc())
        .get()
        .await
        .unwrap_or_default();
    products
        .into_iter()
        .filter(|product| Some(product.id) != exclude_id)
        .map(|product| {
            serde_json::json!({
                "id": product.id,
                "name": product.name,
                "slug": product.slug,
                "product_type": product.product_type,
                "price_cents": product.price_cents,
                "stock": product.stock,
            })
        })
        .collect()
}

async fn configurable_attributes() -> Vec<serde_json::Value> {
    let attributes = CatalogAttribute::query()
        .filter(CatalogAttribute::is_configurable.eq(true))
        .order_by(CatalogAttribute::position.asc())
        .order_by(CatalogAttribute::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut payload = Vec::new();
    for attribute in attributes {
        let options = AttributeOption::query()
            .filter(AttributeOption::catalog_attribute_id.eq(attribute.id))
            .order_by(AttributeOption::position.asc())
            .get()
            .await
            .unwrap_or_default();
        payload.push(serde_json::json!({
            "id": attribute.id,
            "code": attribute.code,
            "name": attribute.name,
            "options": options.iter().map(|option| serde_json::json!({
                "id": option.id, "label": option.label, "value": option.value,
            })).collect::<Vec<_>>(),
        }));
    }
    payload
}

fn validate_no_self_reference(
    product_id: Option<i64>,
    relations: &[ProductRelationInput],
    components: &[ProductComponentInput],
) -> laravel::Result<()> {
    if let Some(product_id) = product_id {
        if relations
            .iter()
            .any(|relation| relation.related_product_id == product_id)
        {
            invalid!(relations => "A product cannot be related to itself.");
        }
        if components
            .iter()
            .any(|component| component.component_product_id == product_id)
        {
            invalid!(components => "A product cannot contain itself as a component.");
        }
    }
    Ok(())
}

async fn sync_relations(product_id: i64, relations: Vec<ProductRelationInput>) -> laravel::Result<()> {
    ProductRelation::query()
        .filter(ProductRelation::product_id.eq(product_id))
        .delete()
        .await?;
    let mut seen: Vec<(i64, String)> = Vec::new();
    for relation in relations {
        let key = (relation.related_product_id, relation.kind.clone());
        if relation.related_product_id == product_id || seen.contains(&key) {
            continue;
        }
        seen.push(key);
        let _ = create!(ProductRelation {
            product_id,
            related_product_id: relation.related_product_id,
            kind: relation.kind,
            position: seen.len() as i64 - 1,
        })
        .await?;
    }
    Ok(())
}

async fn sync_components(
    product_id: i64,
    product_type: &str,
    components: Vec<ProductComponentInput>,
) -> laravel::Result<()> {
    ProductComponent::query()
        .filter(ProductComponent::product_id.eq(product_id))
        .delete()
        .await?;
    if !matches!(product_type, "grouped" | "bundle") {
        return Ok(());
    }
    let mut seen: Vec<i64> = Vec::new();
    for component in components {
        if component.component_product_id == product_id || seen.contains(&component.component_product_id) {
            continue;
        }
        seen.push(component.component_product_id);
        let _ = create!(ProductComponent {
            product_id,
            component_product_id: component.component_product_id,
            kind: product_type.to_string(),
            quantity: component.quantity.max(1),
            is_required: component.is_required,
            position: seen.len() as i64 - 1,
        })
        .await?;
    }
    Ok(())
}

async fn sync_downloads(
    product_id: i64,
    product_type: &str,
    downloads: Vec<ProductDownloadInput>,
) -> laravel::Result<()> {
    ProductDownload::query()
        .filter(ProductDownload::product_id.eq(product_id))
        .delete()
        .await?;
    if product_type != "downloadable" {
        return Ok(());
    }
    for (i, download) in downloads
        .into_iter()
        .filter(|download| !download.name.trim().is_empty() && !download.url.trim().is_empty())
        .enumerate()
    {
        let _ = create!(ProductDownload {
            product_id,
            name: download.name.trim().to_string(),
            url: download.url.trim().to_string(),
            downloads_limit: download.downloads_limit,
            position: i as i64,
        })
        .await?;
    }
    Ok(())
}

#[laravel::query]
pub struct ProductFilters {
    #[validate(max_length(100))]
    pub q: Option<String>,
    pub category: Option<i64>,
    #[validate(one_of(["active", "inactive", "featured", "low_stock", "out_of_stock"]))]
    pub status: Option<String>,
    #[validate(one_of(["newest", "oldest", "name", "price_asc", "price_desc", "stock_asc", "stock_desc"]))]
    pub sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreProduct {
    #[validate(required, exists(Category::id))]
    pub category_id: i64,
    #[validate(exists(Brand::id))]
    pub brand_id: Option<i64>,
    #[serde(default = "default_product_type")]
    #[validate(one_of(["simple", "configurable", "virtual", "downloadable", "grouped", "bundle", "booking"]))]
    pub product_type: String,
    #[validate(exists(AttributeFamily::id))]
    pub attribute_family_id: Option<i64>,
    #[validate(exists(TaxCategory::id))]
    pub tax_category_id: Option<i64>,
    #[serde(default)]
    pub channel_ids: Vec<i64>,
    #[serde(default)]
    pub translations: Vec<TranslationInput>,
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(255), unique(Product::slug))]
    pub slug: String,
    #[validate(max_length(5000))]
    pub description: Option<String>,
    #[validate(required, min_value(0))]
    pub price_cents: i64,
    #[validate(min_value(0))]
    pub compare_at_price_cents: Option<i64>,
    #[validate(required, min_value(0))]
    pub stock: i64,
    #[validate(max_length(100))]
    pub sku: Option<String>,
    #[validate(max_length(500))]
    pub image_url: Option<String>,
    #[serde(default)]
    pub gallery_urls: Vec<String>,
    #[serde(default)]
    pub attributes: Vec<ProductAttributeInput>,
    #[validate(max_length(255))]
    pub meta_title: Option<String>,
    #[validate(max_length(2000))]
    pub meta_description: Option<String>,
    #[validate(max_length(500))]
    pub meta_keywords: Option<String>,
    #[validate(min_value(0))]
    pub weight_grams: Option<i64>,
    #[serde(default = "default_low_stock_threshold")]
    #[validate(min_value(0))]
    pub low_stock_threshold: i64,
    #[serde(default = "default_backorder_policy")]
    #[validate(one_of(["deny", "allow", "notify"]))]
    pub backorder_policy: String,
    #[serde(default)]
    pub variants: Vec<ProductVariantInput>,
    #[serde(default)]
    pub relations: Vec<ProductRelationInput>,
    #[serde(default)]
    pub components: Vec<ProductComponentInput>,
    #[serde(default)]
    pub downloads: Vec<ProductDownloadInput>,
    #[serde(default)]
    pub is_featured: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TranslationInput {
    #[validate(required, max_length(35))]
    pub locale_code: String,
    #[validate(max_length(255))]
    pub name: Option<String>,
    #[validate(max_length(5000))]
    pub description: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProductAttributeInput {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, max_length(255))]
    pub value: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProductVariantInput {
    pub id: Option<i64>,
    #[validate(max_length(100))]
    pub sku: Option<String>,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, min_value(0))]
    pub price_cents: i64,
    #[validate(min_value(0))]
    pub compare_at_price_cents: Option<i64>,
    #[serde(default)]
    #[validate(min_value(0))]
    pub stock: i64,
    #[validate(max_length(500))]
    pub image_url: Option<String>,
    #[validate(max_length(2000))]
    pub options: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProduct {
    #[validate(required, exists(Category::id))]
    pub category_id: i64,
    #[validate(exists(Brand::id))]
    pub brand_id: Option<i64>,
    #[serde(default = "default_product_type")]
    #[validate(one_of(["simple", "configurable", "virtual", "downloadable", "grouped", "bundle", "booking"]))]
    pub product_type: String,
    #[validate(exists(AttributeFamily::id))]
    pub attribute_family_id: Option<i64>,
    #[validate(exists(TaxCategory::id))]
    pub tax_category_id: Option<i64>,
    #[serde(default)]
    pub channel_ids: Vec<i64>,
    #[serde(default)]
    pub translations: Vec<TranslationInput>,
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(255), unique(Product::slug, ignore = route("product")))]
    pub slug: String,
    #[validate(max_length(5000))]
    pub description: Option<String>,
    #[validate(required, min_value(0))]
    pub price_cents: i64,
    #[validate(min_value(0))]
    pub compare_at_price_cents: Option<i64>,
    #[validate(required, min_value(0))]
    pub stock: i64,
    #[validate(max_length(100))]
    pub sku: Option<String>,
    #[validate(max_length(500))]
    pub image_url: Option<String>,
    #[serde(default)]
    pub gallery_urls: Vec<String>,
    #[serde(default)]
    pub attributes: Vec<ProductAttributeInput>,
    #[validate(max_length(255))]
    pub meta_title: Option<String>,
    #[validate(max_length(2000))]
    pub meta_description: Option<String>,
    #[validate(max_length(500))]
    pub meta_keywords: Option<String>,
    #[validate(min_value(0))]
    pub weight_grams: Option<i64>,
    #[serde(default = "default_low_stock_threshold")]
    #[validate(min_value(0))]
    pub low_stock_threshold: i64,
    #[serde(default = "default_backorder_policy")]
    #[validate(one_of(["deny", "allow", "notify"]))]
    pub backorder_policy: String,
    #[serde(default)]
    pub variants: Vec<ProductVariantInput>,
    #[serde(default)]
    pub relations: Vec<ProductRelationInput>,
    #[serde(default)]
    pub components: Vec<ProductComponentInput>,
    #[serde(default)]
    pub downloads: Vec<ProductDownloadInput>,
    #[serde(default)]
    pub is_featured: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProductRelationInput {
    #[validate(required, exists(Product::id))]
    pub related_product_id: i64,
    #[serde(default = "default_relation_kind")]
    #[validate(one_of(["related", "up_sell", "cross_sell"]))]
    pub kind: String,
}

fn default_relation_kind() -> String {
    "related".to_string()
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProductComponentInput {
    #[validate(required, exists(Product::id))]
    pub component_product_id: i64,
    #[serde(default = "one")]
    #[validate(min_value(1))]
    pub quantity: i64,
    #[serde(default)]
    pub is_required: bool,
}

fn one() -> i64 {
    1
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProductDownloadInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(500))]
    pub url: String,
    #[validate(min_value(1))]
    pub downloads_limit: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct GenerateVariants {
    #[validate(bail, required, max_items(10), each(exists(CatalogAttribute::id)))]
    pub attribute_ids: Vec<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkProducts {
    #[validate(required, one_of(["activate", "deactivate", "feature", "unfeature", "delete"]))]
    pub action: String,
    #[validate(bail, required, max_items(100), each(exists(Product::id)))]
    pub ids: Vec<i64>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ProductFilters>,
) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;

    let q = filters.q.clone().unwrap_or_default().trim().to_string();
    let status = filters.status.clone().unwrap_or_default();
    let sort = filters.sort.clone().unwrap_or_else(|| "newest".to_string());
    let category = filters.category;

    let mut query = Product::query().with(Product::category);

    if let Some(category_id) = category {
        query = query.filter(Product::category_id.eq(category_id));
    }
    if !q.is_empty() {
        query = query.filter(
            Product::name.contains(q.clone()) | Product::slug.contains(q.clone()) | Product::sku.contains(q.clone()),
        );
    }
    match status.as_str() {
        "active" => query = query.filter(Product::is_active.eq(true)),
        "inactive" => query = query.filter(Product::is_active.eq(false)),
        "featured" => query = query.filter(Product::is_featured.eq(true)),
        "low_stock" => query = query.filter(Product::stock.le(10i64)),
        "out_of_stock" => query = query.filter(Product::stock.eq(0i64)),
        _ => {}
    }
    query = match sort.as_str() {
        "oldest" => query.order_by(Product::created_at.asc()).order_by(Product::id.asc()),
        "name" => query.order_by(Product::name.asc()).order_by(Product::id.asc()),
        "price_asc" => query.order_by(Product::price_cents.asc()).order_by(Product::id.asc()),
        "price_desc" => query.order_by(Product::price_cents.desc()).order_by(Product::id.asc()),
        "stock_asc" => query.order_by(Product::stock.asc()).order_by(Product::id.asc()),
        "stock_desc" => query.order_by(Product::stock.desc()).order_by(Product::id.asc()),
        _ => query.order_by(Product::created_at.desc()).order_by(Product::id.desc()),
    };

    let products = query.paginate(15).await?.with_query_string();
    let categories = Category::query()
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();

    Ok(inertia::render(
        "Admin/Products/Index",
        props! {
            products,
            categories,
            filters => serde_json::json!({
                "q": q,
                "category": category,
                "status": status,
                "sort": sort,
            }),
        },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;

    let categories = Category::query()
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let brands = Brand::query()
        .order_by(Brand::name.asc())
        .get()
        .await
        .unwrap_or_default();

    let families = families().await;
    let all_products = all_products(None).await;
    let configurable_attributes = configurable_attributes().await;
    let (channels, locales, tax_categories) = platform_props().await;
    Ok(inertia::render(
        "Admin/Products/Create",
        props! { categories, brands, families, channels, locales, "taxCategories" => tax_categories, "allProducts" => all_products, "configurableAttributes" => configurable_attributes },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreProduct>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;
    validate_variant_options(&input.variants)?;
    validate_no_self_reference(None, &input.relations, &input.components)?;
    let variants = input.variants;
    let relations = input.relations;
    let components = input.components;
    let downloads = input.downloads;
    let channel_ids = input.channel_ids.clone();
    let translations = input.translations;
    let product_type = input.product_type.clone();

    let product = create!(Product {
        category_id: input.category_id,
        brand_id: input.brand_id,
        product_type: input.product_type,
        attribute_family_id: input.attribute_family_id,
        tax_category_id: input.tax_category_id,
        name: input.name,
        slug: input.slug,
        description: input.description,
        price_cents: input.price_cents,
        compare_at_price_cents: input.compare_at_price_cents,
        stock: input.stock,
        sku: input.sku,
        image_url: input.image_url,
        meta_title: input.meta_title,
        meta_description: input.meta_description,
        meta_keywords: input.meta_keywords,
        weight_grams: input.weight_grams,
        low_stock_threshold: input.low_stock_threshold,
        backorder_policy: input.backorder_policy,
        is_featured: input.is_featured,
        is_active: input.is_active,
    })
    .await?;

    sync_variants(product.id, variants).await?;
    sync_inventory_stock(&product).await?;
    sync_relations(product.id, relations).await?;
    sync_components(product.id, &product_type, components).await?;
    sync_downloads(product.id, &product_type, downloads).await?;
    sync_product_channels(product.id, channel_ids).await?;
    sync_product_translations(product.id, translations).await?;
    for (i, url) in input
        .gallery_urls
        .into_iter()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .enumerate()
    {
        let _ = create!(ProductImage {
            product_id: product.id,
            url,
            position: i as i64
        })
        .await?;
    }
    for (i, attr) in input
        .attributes
        .into_iter()
        .filter(|a| !a.name.trim().is_empty() && !a.value.trim().is_empty())
        .enumerate()
    {
        let _ = create!(ProductAttribute {
            product_id: product.id,
            name: attr.name.trim().to_string(),
            value: attr.value.trim().to_string(),
            position: i as i64
        })
        .await?;
    }

    Ok(Redirect::to("/admin/products").with("status", "Product created."))
}

pub async fn edit(Authenticated(user): Authenticated<User>, product: Product) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;

    let categories = Category::query()
        .order_by(Category::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let brands = Brand::query()
        .order_by(Brand::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let images = ProductImage::query()
        .filter(ProductImage::product_id.eq(product.id))
        .order_by(ProductImage::position.asc())
        .get()
        .await
        .unwrap_or_default();
    let attributes = ProductAttribute::query()
        .filter(ProductAttribute::product_id.eq(product.id))
        .order_by(ProductAttribute::position.asc())
        .get()
        .await
        .unwrap_or_default();

    let families = families().await;
    let all_products = all_products(Some(product.id)).await;
    let configurable_attributes = configurable_attributes().await;
    let relations = ProductRelation::query()
        .filter(ProductRelation::product_id.eq(product.id))
        .order_by(ProductRelation::position.asc())
        .get()
        .await
        .unwrap_or_default();
    let components = ProductComponent::query()
        .filter(ProductComponent::product_id.eq(product.id))
        .order_by(ProductComponent::position.asc())
        .get()
        .await
        .unwrap_or_default();
    let downloads = ProductDownload::query()
        .filter(ProductDownload::product_id.eq(product.id))
        .order_by(ProductDownload::position.asc())
        .get()
        .await
        .unwrap_or_default();
    let variants = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product.id))
        .order_by(ProductVariant::position.asc())
        .order_by(ProductVariant::id.asc())
        .get()
        .await
        .unwrap_or_default();

    let (channels, locales, tax_categories) = platform_props().await;
    let channel_ids: Vec<i64> = ChannelProduct::query()
        .filter(ChannelProduct::product_id.eq(product.id))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| row.channel_id)
        .collect();
    let translations = ProductTranslation::query()
        .filter(ProductTranslation::product_id.eq(product.id))
        .get()
        .await
        .unwrap_or_default();
    Ok(inertia::render(
        "Admin/Products/Edit",
        props! { product, categories, brands, families, images, attributes, variants, relations, components, downloads, channels, locales, translations, "taxCategories" => tax_categories, "channelIds" => channel_ids, "allProducts" => all_products, "configurableAttributes" => configurable_attributes },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut product: Product,
    Valid(input): Valid<UpdateProduct>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;
    validate_variant_options(&input.variants)?;
    validate_no_self_reference(Some(product.id), &input.relations, &input.components)?;
    let variants = input.variants;
    let relations = input.relations;
    let components = input.components;
    let downloads = input.downloads;
    let channel_ids = input.channel_ids.clone();
    let translations = input.translations;

    let category_id = input.category_id;
    let brand_id = input.brand_id;
    let product_type = input.product_type;
    let attribute_family_id = input.attribute_family_id;
    let tax_category_id = input.tax_category_id;
    let name = input.name;
    let old_slug = product.slug.clone();
    let slug = input.slug;
    let description = input.description;
    let price_cents = input.price_cents;
    let compare_at_price_cents = input.compare_at_price_cents;
    let stock = input.stock;
    let sku = input.sku;
    let image_url = input.image_url;
    let meta_title = input.meta_title;
    let meta_description = input.meta_description;
    let meta_keywords = input.meta_keywords;
    let weight_grams = input.weight_grams;
    let low_stock_threshold = input.low_stock_threshold;
    let backorder_policy = input.backorder_policy;
    let is_featured = input.is_featured;
    let is_active = input.is_active;

    laravel::model::update!(product {
        category_id,
        brand_id,
        product_type,
        attribute_family_id,
        tax_category_id,
        name,
        slug,
        description,
        price_cents,
        compare_at_price_cents,
        stock,
        sku,
        image_url,
        meta_title,
        meta_description,
        meta_keywords,
        weight_grams,
        low_stock_threshold,
        backorder_policy,
        is_featured,
        is_active
    })
    .await?;
    if old_slug != product.slug {
        crate::marketing::record_slug_redirect(
            &format!("/products/{old_slug}"),
            &format!("/products/{}", product.slug),
        )
        .await;
    }

    sync_variants(product.id, variants).await?;
    sync_inventory_stock(&product).await?;
    sync_relations(product.id, relations).await?;
    sync_components(product.id, &product.product_type.clone(), components).await?;
    sync_downloads(product.id, &product.product_type.clone(), downloads).await?;
    sync_product_channels(product.id, channel_ids).await?;
    sync_product_translations(product.id, translations).await?;
    ProductImage::query()
        .filter(ProductImage::product_id.eq(product.id))
        .delete()
        .await?;
    for (i, url) in input
        .gallery_urls
        .into_iter()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .enumerate()
    {
        let _ = create!(ProductImage {
            product_id: product.id,
            url,
            position: i as i64
        })
        .await?;
    }
    ProductAttribute::query()
        .filter(ProductAttribute::product_id.eq(product.id))
        .delete()
        .await?;
    for (i, attr) in input
        .attributes
        .into_iter()
        .filter(|a| !a.name.trim().is_empty() && !a.value.trim().is_empty())
        .enumerate()
    {
        let _ = create!(ProductAttribute {
            product_id: product.id,
            name: attr.name.trim().to_string(),
            value: attr.value.trim().to_string(),
            position: i as i64
        })
        .await?;
    }

    crate::webhooks::dispatch_event("product.updated", crate::webhooks::product_payload(&product)).await;

    Ok(Redirect::to(format!("/admin/products/{}/edit", product.slug)).with("status", "Product updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, product: Product) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;

    product.delete().await?;

    Ok(Redirect::to("/admin/products").with("status", "Product deleted."))
}

pub async fn bulk(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<BulkProducts>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;

    let action = input.action.clone();
    let ids = input.ids.clone();
    let matched = Product::query().filter(Product::id.is_in(ids.clone()));

    match action.as_str() {
        "activate" => {
            matched.update().is_active(true).await?;
        }
        "deactivate" => {
            matched.update().is_active(false).await?;
        }
        "feature" => {
            matched.update().is_featured(true).await?;
        }
        "unfeature" => {
            matched.update().is_featured(false).await?;
        }
        "delete" => {
            matched.delete().await?;
        }
        _ => {}
    }

    if action != "delete" {
        let updated = Product::query()
            .filter(Product::id.is_in(ids))
            .get()
            .await
            .unwrap_or_default();
        for product in &updated {
            crate::webhooks::dispatch_event("product.updated", crate::webhooks::product_payload(product)).await;
        }
    }

    Ok(Redirect::back().with("status", "Products updated."))
}

/// Generate variants from the selected configurable attributes' options.
/// Existing variants whose options match a combination are kept untouched.
pub async fn generate_variants(
    Authenticated(user): Authenticated<User>,
    product: Product,
    Valid(input): Valid<GenerateVariants>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;

    let mut attributes: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for attribute_id in &input.attribute_ids {
        let Some(attribute) = CatalogAttribute::find(*attribute_id).await? else {
            continue;
        };
        if !attribute.is_configurable {
            continue;
        }
        let options = AttributeOption::query()
            .filter(AttributeOption::catalog_attribute_id.eq(attribute.id))
            .order_by(AttributeOption::position.asc())
            .get()
            .await?;
        attributes.push((
            attribute.code.clone(),
            options.into_iter().map(|option| (option.label, option.value)).collect(),
        ));
    }

    let combinations = variants::combinations(&attributes);
    if combinations.is_empty() {
        return Ok(Redirect::to(format!("/admin/products/{}/edit", product.slug)).with(
            "status",
            "Select configurable attributes with options to generate variants.",
        ));
    }

    let existing = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product.id))
        .get()
        .await?;
    let existing_keys: Vec<Option<String>> = existing
        .iter()
        .map(|variant| variants::options_key(variant.options.as_deref()))
        .collect();
    let mut position = existing.iter().map(|variant| variant.position).max().unwrap_or(-1) + 1;
    let mut created = 0;
    for combination in &combinations {
        if existing_keys.contains(&variants::options_key(Some(&combination.options))) {
            continue;
        }
        let _ = create!(ProductVariant {
            product_id: product.id,
            sku: None::<String>,
            name: combination.name.clone(),
            price_cents: product.price_cents,
            compare_at_price_cents: product.compare_at_price_cents,
            stock: 0_i64,
            image_url: None::<String>,
            options: Some(combination.options.clone()),
            is_active: true,
            position,
        })
        .await?;
        position += 1;
        created += 1;
    }

    Ok(Redirect::to(format!("/admin/products/{}/edit", product.slug)).with(
        "status",
        format!(
            "Generated {created} new variant(s); {} combination(s) already existed.",
            combinations.len() - created
        ),
    ))
}

#[laravel::query]
pub struct ProductExportIds {
    #[validate(max_length(2000))]
    pub ids: Option<String>,
}

/// CSV export of the datagrid selection (Phase 6d).
pub async fn bulk_export(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ProductExportIds>,
) -> laravel::Result<laravel::http::Response> {
    ensure_permission(&user, "catalog.manage").await?;
    let ids: Vec<i64> = query
        .ids
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .filter_map(|part| part.trim().parse::<i64>().ok())
        .take(500)
        .collect();
    let products = Product::query()
        .filter(Product::id.is_in(ids))
        .order_by(Product::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut csv = String::from("ID,Name,Slug,SKU,Type,Price Cents,Stock,Active,Featured\n");
    for product in &products {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{}\n",
            product.id,
            product.name.replace(',', " "),
            product.slug,
            product.sku.as_deref().unwrap_or_default(),
            product.product_type,
            product.price_cents,
            product.stock,
            product.is_active,
            product.is_featured,
        ));
    }
    Ok(laravel::http::Response::new(csv)
        .with_header("Content-Type", "text/csv; charset=utf-8")
        .with_header("Content-Disposition", "attachment; filename=\"products-selected.csv\""))
}
