use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Category;

pub const PRODUCT_TYPES: &[&str] = &[
    "simple",
    "configurable",
    "virtual",
    "downloadable",
    "grouped",
    "bundle",
    "booking",
    "gift_card",
];

#[model]
pub struct Product {
    pub id: i64,
    pub category_id: i64,
    pub brand_id: Option<i64>,
    #[default]
    pub product_type: String,
    #[default]
    pub attribute_family_id: Option<i64>,
    #[default]
    pub tax_category_id: Option<i64>,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub price_cents: i64,
    pub compare_at_price_cents: Option<i64>,
    #[default]
    pub stock: i64,
    pub sku: Option<String>,
    pub image_url: Option<String>,
    #[default]
    pub meta_title: Option<String>,
    #[default]
    pub meta_description: Option<String>,
    #[default]
    pub meta_keywords: Option<String>,
    #[default]
    pub weight_grams: Option<i64>,
    #[default]
    pub low_stock_threshold: i64,
    #[default]
    pub backorder_policy: String,
    #[default]
    pub is_featured: bool,
    #[default]
    pub is_active: bool,
    #[default]
    pub seller_id: Option<i64>,
    #[default]
    pub approval_status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        let name = fake.words(3);
        let slug = name.to_lowercase().replace(' ', "-");

        create!(Product {
            category_id: 1i64,
            brand_id: None::<i64>,
            product_type: "simple".to_string(),
            attribute_family_id: None::<i64>,
            tax_category_id: None::<i64>,
            name,
            slug,
            description: Some(fake.sentence()),
            price_cents: 2900i64,
            compare_at_price_cents: None::<i64>,
            stock: 10i64,
            sku: None::<String>,
            image_url: None::<String>,
            meta_title: None::<String>,
            meta_description: None::<String>,
            meta_keywords: None::<String>,
            weight_grams: None::<i64>,
            low_stock_threshold: 5i64,
            backorder_policy: "deny".to_string(),
            is_featured: false,
            is_active: true,
        })
    }
}

impl Product {
    pub fn is_configurable(&self) -> bool {
        self.product_type == "configurable"
    }

    pub fn allows_backorders(&self) -> bool {
        matches!(self.backorder_policy.as_str(), "allow" | "notify")
    }

    /// Storefront-sellable ignoring seller suspension (checked async in
    /// crate::marketplace): active and approved. House products are
    /// approved by default.
    pub fn is_sellable(&self) -> bool {
        self.is_active && self.approval_status == "approved"
    }

    pub fn needs_shipping(&self) -> bool {
        !matches!(
            self.product_type.as_str(),
            "virtual" | "downloadable" | "booking" | "gift_card"
        )
    }
}
