use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Category;

#[model]
pub struct Product {
    pub id: i64,
    pub category_id: i64,
    pub brand_id: Option<i64>,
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
    pub is_featured: bool,
    #[default]
    pub is_active: bool,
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
            name,
            slug,
            description: Some(fake.sentence()),
            price_cents: 2900i64,
            compare_at_price_cents: None::<i64>,
            stock: 10i64,
            sku: None::<String>,
            image_url: None::<String>,
            is_featured: false,
            is_active: true,
        })
    }
}
