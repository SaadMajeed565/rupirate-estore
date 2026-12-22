use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "locales")]
pub struct StoreLocale {
    pub id: i64,
    pub code: String,
    pub name: String,
    #[default]
    pub direction: String,
    #[default]
    pub is_default: bool,
    #[default]
    pub is_active: bool,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "currencies")]
pub struct StoreCurrency {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub symbol: String,
    #[default]
    pub exchange_rate: String,
    #[default]
    pub is_base: bool,
    #[default]
    pub is_active: bool,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Channel {
    pub id: i64,
    pub name: String,
    pub code: String,
    pub hostname: Option<String>,
    pub default_locale_code: Option<String>,
    pub default_currency_code: Option<String>,
    pub root_category_id: Option<i64>,
    #[default]
    pub theme_code: Option<String>,
    #[default]
    pub is_default: bool,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ChannelProduct {
    pub id: i64,
    pub channel_id: i64,
    pub product_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "channel_categories")]
pub struct ChannelCategory {
    pub id: i64,
    pub channel_id: i64,
    pub category_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ProductTranslation {
    pub id: i64,
    pub product_id: i64,
    pub locale_code: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct CategoryTranslation {
    pub id: i64,
    pub category_id: i64,
    pub locale_code: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "tax_categories")]
pub struct TaxCategory {
    pub id: i64,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct TaxRate {
    pub id: i64,
    pub tax_category_id: i64,
    pub name: String,
    #[default]
    pub percent_basis_points: i64,
    pub country: Option<String>,
    pub state: Option<String>,
    pub postcode: Option<String>,
    #[default]
    pub is_active: bool,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
