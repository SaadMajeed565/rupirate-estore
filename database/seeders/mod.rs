//! Demo seed data for Rupirate E-Store.
//!
//! Idempotent: every record is looked up by its natural key (slug, code,
//! email) before creating, so `db:seed` can run repeatedly without
//! duplicating the demo catalog. Demo accounts (password `password`):
//! `admin@example.com` (admin), `customer@example.com` (customer) and
//! `seller@example.com` (approved demo seller).

use laravel::db::seeder;
use laravel::model::create;
use laravel::time::{Dates, ToSpan};

use crate::models::{
    Address, AttributeFamily, AttributeFamilyAttribute, AttributeOption, Banner, BookingBlackout, BookingSchedule,
    Brand, CatalogAttribute, Category, CategoryCommission, Channel, CmsBlock, CmsPage, Company, CompanyMember, Coupon,
    CustomerGroup, GiftCard, GroupPrice, InventorySource, LoyaltyTransaction, Order, OrderItem, PriceRule, Product,
    ProductComponent, ProductDownload, ProductRelation, ProductReview, ProductVariant, Quote, Seller, ShippingMethod,
    ShippingZone, ShippingZoneRegion, StoreCurrency, StoreLocale, StoreSetting, SubscriptionPlan, TaxCategory, TaxRate,
    TierPrice, User,
};

async fn user(email: &str, name: &str, role: &str) -> laravel::Result<User> {
    if let Some(existing) = User::query().filter(User::email.eq(email.to_string())).first().await? {
        return Ok(existing);
    }
    create!(User::factory() {
        name: name.to_string(),
        email: email.to_string(),
        role: role.to_string(),
    })
    .await
}

async fn category(name: &str, slug: &str, description: &str, image: &str, position: i64) -> laravel::Result<Category> {
    if let Some(existing) = Category::query()
        .filter(Category::slug.eq(slug.to_string()))
        .first()
        .await?
    {
        return Ok(existing);
    }
    create!(Category {
        parent_id: None::<i64>,
        name: name.to_string(),
        slug: slug.to_string(),
        description: Some(description.to_string()),
        image_url: Some(image.to_string()),
        position,
        is_active: true,
    })
    .await
}

async fn brand(name: &str, slug: &str, description: &str) -> laravel::Result<Brand> {
    if let Some(existing) = Brand::query().filter(Brand::slug.eq(slug.to_string())).first().await? {
        return Ok(existing);
    }
    create!(Brand {
        name: name.to_string(),
        slug: slug.to_string(),
        description: Some(description.to_string()),
        is_active: true,
    })
    .await
}

struct DemoProduct {
    category_id: i64,
    brand_id: Option<i64>,
    product_type: &'static str,
    family_id: Option<i64>,
    tax_category_id: Option<i64>,
    name: &'static str,
    slug: &'static str,
    description: &'static str,
    price_cents: i64,
    compare_at: Option<i64>,
    stock: i64,
    sku: &'static str,
    image: &'static str,
    weight_grams: Option<i64>,
    featured: bool,
}

async fn product(demo: DemoProduct) -> laravel::Result<Product> {
    if let Some(existing) = Product::query()
        .filter(Product::slug.eq(demo.slug.to_string()))
        .first()
        .await?
    {
        return Ok(existing);
    }
    create!(Product {
        category_id: demo.category_id,
        brand_id: demo.brand_id,
        product_type: demo.product_type.to_string(),
        attribute_family_id: demo.family_id,
        tax_category_id: demo.tax_category_id,
        name: demo.name.to_string(),
        slug: demo.slug.to_string(),
        description: Some(demo.description.to_string()),
        price_cents: demo.price_cents,
        compare_at_price_cents: demo.compare_at,
        stock: demo.stock,
        sku: Some(demo.sku.to_string()),
        image_url: Some(demo.image.to_string()),
        meta_title: Some(format!("{} | Rupirate E-Store", demo.name)),
        meta_description: Some(demo.description.to_string()),
        meta_keywords: None::<String>,
        weight_grams: demo.weight_grams,
        low_stock_threshold: 5_i64,
        backorder_policy: "deny".to_string(),
        is_featured: demo.featured,
        is_active: true,
    })
    .await
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // Platform defaults (locale/currency/channel, shipping + payments,
    // inventory source) come from the same lazy seeders the store uses.
    crate::store_context::ensure_defaults().await;
    crate::checkout_methods::ensure_defaults().await;
    let default_source = crate::inventory::ensure_default_source().await?;
    if InventorySource::query()
        .filter(InventorySource::code.eq("lahore".to_string()))
        .first()
        .await?
        .is_none()
    {
        create!(InventorySource {
            name: "Lahore warehouse".to_string(),
            code: "lahore".to_string(),
            address: Some("14 Industrial Estate, Lahore".to_string()),
            country: Some("PK".to_string()),
            priority: 1_i64,
            is_default: false,
            is_active: true,
        })
        .await?;
    }
    let _ = default_source;

    let admin = user("admin@example.com", "Demo Admin", "admin").await?;
    let customer = user("customer@example.com", "Demo Customer", "customer").await?;

    if Address::query()
        .filter(Address::user_id.eq(customer.id))
        .first()
        .await?
        .is_none()
    {
        create!(Address {
            user_id: customer.id,
            label: Some("Home".to_string()),
            name: "Demo Customer".to_string(),
            phone: None::<String>,
            line1: "12 Garden Town".to_string(),
            line2: None::<String>,
            city: "Lahore".to_string(),
            state: Some("Punjab".to_string()),
            postal_code: "54000".to_string(),
            country: "PK".to_string(),
            is_default_shipping: true,
            is_default_billing: true,
        })
        .await?;
    }

    // Locales, currencies, channel.
    if StoreLocale::query()
        .filter(StoreLocale::code.eq("ur".to_string()))
        .first()
        .await?
        .is_none()
    {
        create!(StoreLocale {
            code: "ur".to_string(),
            name: "Urdu".to_string(),
            direction: "rtl".to_string(),
            is_default: false,
            is_active: true,
            position: 1_i64,
        })
        .await?;
    }
    for (code, name, symbol, rate, position) in [
        ("PKR", "Pakistani rupee", "Rs", "278.50", 1_i64),
        ("EUR", "Euro", "€", "0.92", 2_i64),
    ] {
        if StoreCurrency::query()
            .filter(StoreCurrency::code.eq(code.to_string()))
            .first()
            .await?
            .is_none()
        {
            create!(StoreCurrency {
                code: code.to_string(),
                name: name.to_string(),
                symbol: symbol.to_string(),
                exchange_rate: rate.to_string(),
                is_base: false,
                is_active: true,
                position,
            })
            .await?;
        }
    }
    if Channel::query()
        .filter(Channel::code.eq("pk".to_string()))
        .first()
        .await?
        .is_none()
    {
        create!(Channel {
            name: "Pakistan store".to_string(),
            code: "pk".to_string(),
            hostname: Some("pk.localhost".to_string()),
            default_locale_code: Some("ur".to_string()),
            default_currency_code: Some("PKR".to_string()),
            root_category_id: None::<i64>,
            // Per-channel theme demo (Phase 6d): PK channel runs Harbor.
            theme_code: Some("harbor".to_string()),
            is_default: false,
            is_active: true,
        })
        .await?;
    }

    // Tax: standard category with US + PK rates.
    let tax_category = match TaxCategory::query()
        .filter(TaxCategory::code.eq("standard".to_string()))
        .first()
        .await?
    {
        Some(existing) => existing,
        None => {
            create!(TaxCategory {
                name: "Standard".to_string(),
                code: "standard".to_string(),
                description: Some("Standard-rate goods".to_string()),
            })
            .await?
        }
    };
    for (name, basis_points, country) in [("US sales tax", 825_i64, "US"), ("Pakistan GST", 1800_i64, "PK")] {
        if TaxRate::query()
            .filter(TaxRate::tax_category_id.eq(tax_category.id) & TaxRate::country.eq(Some(country.to_string())))
            .first()
            .await?
            .is_none()
        {
            create!(TaxRate {
                tax_category_id: tax_category.id,
                name: name.to_string(),
                percent_basis_points: basis_points,
                country: Some(country.to_string()),
                state: None::<String>,
                postcode: None::<String>,
                is_active: true,
                position: 0_i64,
            })
            .await?;
        }
    }
    let _ = StoreSetting::set("store_country", "PK").await;
    let _ = StoreSetting::set("store_name", "Rupirate").await;

    // Shipping zone + express method (standard/free come from defaults).
    let zone = match ShippingZone::query()
        .filter(ShippingZone::code.eq("pakistan".to_string()))
        .first()
        .await?
    {
        Some(existing) => existing,
        None => {
            let zone = create!(ShippingZone {
                name: "Pakistan".to_string(),
                code: "pakistan".to_string(),
                is_active: true,
                position: 0_i64,
            })
            .await?;
            create!(ShippingZoneRegion {
                shipping_zone_id: zone.id,
                country: Some("PK".to_string()),
                state: None::<String>,
                postcode_from: None::<String>,
                postcode_to: None::<String>,
            })
            .await?;
            zone
        }
    };
    if ShippingMethod::query()
        .filter(ShippingMethod::code.eq("express-pk".to_string()))
        .first()
        .await?
        .is_none()
    {
        create!(ShippingMethod {
            code: "express-pk".to_string(),
            title: "Express (Pakistan)".to_string(),
            description: Some("Next working day in major cities.".to_string()),
            kind: "flat".to_string(),
            shipping_zone_id: Some(zone.id),
            amount_cents: 1499_i64,
            per_item_cents: 0_i64,
            min_order_cents: None::<i64>,
            max_order_cents: None::<i64>,
            is_active: true,
            position: 2_i64,
        })
        .await?;
    }

    // Catalog structure.
    let home = category(
        "Home & Living",
        "home-living",
        "Warm, useful pieces for every room.",
        "https://images.unsplash.com/photo-1523275335684-37898b6baf30?auto=format&fit=crop&w=1600&q=80",
        0,
    )
    .await?;
    let accessories = category(
        "Accessories",
        "accessories",
        "Small details that make a difference.",
        "https://images.unsplash.com/photo-1526170375885-4d8ecf77b99f?auto=format&fit=crop&w=1600&q=80",
        1,
    )
    .await?;
    let workspace = category(
        "Workspace",
        "workspace",
        "Tools for focused, beautiful work.",
        "https://images.unsplash.com/photo-1497215728101-856f4ea42174?auto=format&fit=crop&w=1600&q=80",
        2,
    )
    .await?;
    let apparel = category(
        "Apparel",
        "apparel",
        "Everyday clothing in natural fabrics.",
        "https://images.unsplash.com/photo-1521572163474-6864f9cf17ab?auto=format&fit=crop&w=1600&q=80",
        3,
    )
    .await?;
    let digital = category(
        "Digital",
        "digital",
        "Guides and downloads, delivered instantly.",
        "https://images.unsplash.com/photo-1516321318423-f06f85e504b3?auto=format&fit=crop&w=1600&q=80",
        4,
    )
    .await?;

    let rupirate_goods = brand(
        "Rupirate Goods",
        "rupirate-goods",
        "House label for everyday essentials.",
    )
    .await?;
    let atelier = brand(
        "Atelier North",
        "atelier-north",
        "Small-batch leather and canvas goods.",
    )
    .await?;

    // Attributes + family for configurable products.
    let mut attribute_ids = Vec::new();
    for (code, name, options) in [
        (
            "color",
            "Color",
            vec![
                ("Sand", "sand", Some("#d8c7a8")),
                ("Slate", "slate", Some("#5b6770")),
                ("Clay", "clay", Some("#b56a4c")),
            ],
        ),
        (
            "size",
            "Size",
            vec![("Small", "s", None), ("Medium", "m", None), ("Large", "l", None)],
        ),
    ] {
        let attribute = match CatalogAttribute::query()
            .filter(CatalogAttribute::code.eq(code.to_string()))
            .first()
            .await?
        {
            Some(existing) => existing,
            None => {
                create!(CatalogAttribute {
                    code: code.to_string(),
                    name: name.to_string(),
                    kind: "select".to_string(),
                    is_configurable: true,
                    is_filterable: true,
                    is_required: false,
                    position: attribute_ids.len() as i64,
                })
                .await?
            }
        };
        for (position, (label, value, swatch)) in options.into_iter().enumerate() {
            if AttributeOption::query()
                .filter(
                    AttributeOption::catalog_attribute_id.eq(attribute.id)
                        & AttributeOption::value.eq(value.to_string()),
                )
                .first()
                .await?
                .is_none()
            {
                create!(AttributeOption {
                    catalog_attribute_id: attribute.id,
                    label: label.to_string(),
                    value: value.to_string(),
                    swatch: swatch.map(str::to_string),
                    position: position as i64,
                })
                .await?;
            }
        }
        attribute_ids.push(attribute.id);
    }
    let family = match AttributeFamily::query()
        .filter(AttributeFamily::code.eq("apparel".to_string()))
        .first()
        .await?
    {
        Some(existing) => existing,
        None => {
            create!(AttributeFamily {
                name: "Apparel".to_string(),
                code: "apparel".to_string(),
                position: 0_i64,
            })
            .await?
        }
    };
    for (position, attribute_id) in attribute_ids.iter().enumerate() {
        if AttributeFamilyAttribute::query()
            .filter(
                AttributeFamilyAttribute::attribute_family_id.eq(family.id)
                    & AttributeFamilyAttribute::catalog_attribute_id.eq(*attribute_id),
            )
            .first()
            .await?
            .is_none()
        {
            create!(AttributeFamilyAttribute {
                attribute_family_id: family.id,
                catalog_attribute_id: *attribute_id,
                group_name: "General".to_string(),
                position: position as i64,
            })
            .await?;
        }
    }

    let tax = Some(tax_category.id);
    let mug = product(DemoProduct {
        category_id: home.id,
        brand_id: Some(rupirate_goods.id),
        product_type: "simple",
        family_id: None,
        tax_category_id: tax,
        name: "Ceramic Mug",
        slug: "ceramic-mug",
        description: "A matte ceramic mug with a comfortable handle and clean finish.",
        price_cents: 2800,
        compare_at: Some(3400),
        stock: 24,
        sku: "MUG-001",
        image: "https://images.unsplash.com/photo-1514228742587-6b1558fcca3d?auto=format&fit=crop&w=1600&q=80",
        weight_grams: Some(350),
        featured: true,
    })
    .await?;
    let throw = product(DemoProduct {
        category_id: home.id,
        brand_id: Some(rupirate_goods.id),
        product_type: "simple",
        family_id: None,
        tax_category_id: tax,
        name: "Linen Throw",
        slug: "linen-throw",
        description: "Soft linen throw for slow mornings and cozy evenings.",
        price_cents: 6900,
        compare_at: None,
        stock: 12,
        sku: "THROW-001",
        image: "https://images.unsplash.com/photo-1522758971460-1d21eed7dc1d?auto=format&fit=crop&w=1600&q=80",
        weight_grams: Some(900),
        featured: true,
    })
    .await?;
    let wallet = product(DemoProduct {
        category_id: accessories.id,
        brand_id: Some(atelier.id),
        product_type: "simple",
        family_id: None,
        tax_category_id: tax,
        name: "Leather Wallet",
        slug: "leather-wallet",
        description: "Slim leather wallet with room for essentials.",
        price_cents: 5400,
        compare_at: Some(6200),
        stock: 18,
        sku: "WALLET-001",
        image: "https://images.unsplash.com/photo-1627123424574-724758594e93?auto=format&fit=crop&w=1600&q=80",
        weight_grams: Some(120),
        featured: true,
    })
    .await?;
    let tote = product(DemoProduct {
        category_id: accessories.id,
        brand_id: Some(atelier.id),
        product_type: "simple",
        family_id: None,
        tax_category_id: tax,
        name: "Everyday Tote",
        slug: "everyday-tote",
        description: "A durable tote bag built for daily carry.",
        price_cents: 4800,
        compare_at: None,
        stock: 20,
        sku: "TOTE-001",
        image: "https://images.unsplash.com/photo-1544816155-12df9643f363?auto=format&fit=crop&w=1600&q=80",
        weight_grams: Some(400),
        featured: false,
    })
    .await?;
    let lamp = product(DemoProduct {
        category_id: workspace.id,
        brand_id: Some(rupirate_goods.id),
        product_type: "simple",
        family_id: None,
        tax_category_id: tax,
        name: "Desk Lamp",
        slug: "desk-lamp",
        description: "Warm, focused light for your workspace.",
        price_cents: 8900,
        compare_at: None,
        stock: 9,
        sku: "LAMP-001",
        image: "https://images.unsplash.com/photo-1507473885765-e6ed057f782c?auto=format&fit=crop&w=1600&q=80",
        weight_grams: Some(1400),
        featured: true,
    })
    .await?;
    let notebooks = product(DemoProduct {
        category_id: workspace.id,
        brand_id: Some(rupirate_goods.id),
        product_type: "simple",
        family_id: None,
        tax_category_id: tax,
        name: "Notebook Set",
        slug: "notebook-set",
        description: "A set of clean, minimal notebooks for ideas and plans.",
        price_cents: 2200,
        compare_at: None,
        stock: 30,
        sku: "NOTE-001",
        image: "https://images.unsplash.com/photo-1517842645767-c639042777db?auto=format&fit=crop&w=1600&q=80",
        weight_grams: Some(300),
        featured: false,
    })
    .await?;

    // Configurable product with variants.
    let shirt = product(DemoProduct {
        category_id: apparel.id,
        brand_id: Some(rupirate_goods.id),
        product_type: "configurable",
        family_id: Some(family.id),
        tax_category_id: tax,
        name: "Everyday Shirt",
        slug: "everyday-shirt",
        description: "A breathable everyday shirt. Pick a colour and size.",
        price_cents: 4500,
        compare_at: Some(5500),
        stock: 0,
        sku: "SHIRT-001",
        image: "https://images.unsplash.com/photo-1521572163474-6864f9cf17ab?auto=format&fit=crop&w=1600&q=80",
        weight_grams: Some(250),
        featured: true,
    })
    .await?;
    for (position, (name, sku, price, stock, options)) in [
        (
            "Sand / Medium",
            "SHIRT-SAND-M",
            4500_i64,
            14_i64,
            "{\"color\":\"sand\",\"size\":\"m\"}",
        ),
        (
            "Sand / Large",
            "SHIRT-SAND-L",
            4700,
            9,
            "{\"color\":\"sand\",\"size\":\"l\"}",
        ),
        (
            "Slate / Medium",
            "SHIRT-SLATE-M",
            4500,
            11,
            "{\"color\":\"slate\",\"size\":\"m\"}",
        ),
        (
            "Clay / Small",
            "SHIRT-CLAY-S",
            4300,
            0,
            "{\"color\":\"clay\",\"size\":\"s\"}",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        if ProductVariant::query()
            .filter(ProductVariant::sku.eq(Some(sku.to_string())))
            .first()
            .await?
            .is_none()
        {
            create!(ProductVariant {
                product_id: shirt.id,
                sku: Some(sku.to_string()),
                name: name.to_string(),
                price_cents: price,
                compare_at_price_cents: None::<i64>,
                stock,
                image_url: None::<String>,
                options: Some(options.to_string()),
                is_active: true,
                position: position as i64,
            })
            .await?;
        }
    }

    // Grouped, bundle, downloadable, virtual.
    let grouped = product(DemoProduct {
        category_id: workspace.id,
        brand_id: Some(rupirate_goods.id),
        product_type: "grouped",
        family_id: None,
        tax_category_id: tax,
        name: "Workspace Starter Set",
        slug: "workspace-starter-set",
        description: "Build your desk: lamp, notebooks and a mug, in the quantities you need.",
        price_cents: 0,
        compare_at: None,
        stock: 0,
        sku: "SET-WORKSPACE",
        image: "https://images.unsplash.com/photo-1497215728101-856f4ea42174?auto=format&fit=crop&w=1600&q=80",
        weight_grams: None,
        featured: false,
    })
    .await?;
    let bundle = product(DemoProduct {
        category_id: home.id,
        brand_id: Some(rupirate_goods.id),
        product_type: "bundle",
        family_id: None,
        tax_category_id: tax,
        name: "Slow Morning Bundle",
        slug: "slow-morning-bundle",
        description: "Ceramic mug and linen throw together, for slow mornings.",
        price_cents: 8500,
        compare_at: Some(9700),
        stock: 0,
        sku: "BUNDLE-MORNING",
        image: "https://images.unsplash.com/photo-1514228742587-6b1558fcca3d?auto=format&fit=crop&w=1600&q=80",
        weight_grams: Some(1250),
        featured: true,
    })
    .await?;
    for (parent, component, kind, quantity) in [
        (grouped.id, lamp.id, "grouped", 1_i64),
        (grouped.id, notebooks.id, "grouped", 1),
        (grouped.id, mug.id, "grouped", 1),
        (bundle.id, mug.id, "bundle", 1),
        (bundle.id, throw.id, "bundle", 1),
    ] {
        if ProductComponent::query()
            .filter(
                ProductComponent::product_id.eq(parent)
                    & ProductComponent::component_product_id.eq(component)
                    & ProductComponent::kind.eq(kind.to_string()),
            )
            .first()
            .await?
            .is_none()
        {
            create!(ProductComponent {
                product_id: parent,
                component_product_id: component,
                kind: kind.to_string(),
                quantity,
                is_required: true,
                position: 0_i64,
            })
            .await?;
        }
    }

    let guide = product(DemoProduct {
        category_id: digital.id,
        brand_id: Some(rupirate_goods.id),
        product_type: "downloadable",
        family_id: None,
        tax_category_id: None,
        name: "Store Owner Guide",
        slug: "store-owner-guide",
        description: "A practical PDF guide to running your store, delivered after payment.",
        price_cents: 1900,
        compare_at: None,
        stock: 0,
        sku: "GUIDE-001",
        image: "https://images.unsplash.com/photo-1516321318423-f06f85e504b3?auto=format&fit=crop&w=1600&q=80",
        weight_grams: None,
        featured: false,
    })
    .await?;
    if ProductDownload::query()
        .filter(ProductDownload::product_id.eq(guide.id))
        .first()
        .await?
        .is_none()
    {
        create!(ProductDownload {
            product_id: guide.id,
            name: "Store Owner Guide (PDF)".to_string(),
            url: "https://example.com/downloads/store-owner-guide.pdf".to_string(),
            downloads_limit: Some(5_i64),
            position: 0_i64,
        })
        .await?;
    }
    let _consult = product(DemoProduct {
        category_id: digital.id,
        brand_id: Some(rupirate_goods.id),
        product_type: "virtual",
        family_id: None,
        tax_category_id: None,
        name: "Setup Consultation",
        slug: "setup-consultation",
        description: "A one-hour setup consultation for your store. No shipping.",
        price_cents: 9900,
        compare_at: None,
        stock: 0,
        sku: "CONSULT-001",
        image: "https://images.unsplash.com/photo-1552664730-d307ca884978?auto=format&fit=crop&w=1600&q=80",
        weight_grams: None,
        featured: false,
    })
    .await?;

    // Relations.
    for (from, to, kind) in [
        (mug.id, throw.id, "related"),
        (wallet.id, tote.id, "related"),
        (lamp.id, notebooks.id, "cross_sell"),
        (shirt.id, tote.id, "up_sell"),
    ] {
        if ProductRelation::query()
            .filter(
                ProductRelation::product_id.eq(from)
                    & ProductRelation::related_product_id.eq(to)
                    & ProductRelation::kind.eq(kind.to_string()),
            )
            .first()
            .await?
            .is_none()
        {
            create!(ProductRelation {
                product_id: from,
                related_product_id: to,
                kind: kind.to_string(),
                position: 0_i64,
            })
            .await?;
        }
    }

    // Customer groups + group price. The default group must exist so
    // guests never fall into a priced group.
    if CustomerGroup::query()
        .filter(CustomerGroup::code.eq("general".to_string()))
        .first()
        .await?
        .is_none()
    {
        create!(CustomerGroup {
            name: "General".to_string(),
            code: "general".to_string(),
            description: Some("Default group for guests and new customers.".to_string()),
            is_default: true,
            position: 0_i64,
        })
        .await?;
    }
    let wholesale = match CustomerGroup::query()
        .filter(CustomerGroup::code.eq("wholesale".to_string()))
        .first()
        .await?
    {
        Some(existing) => existing,
        None => {
            create!(CustomerGroup {
                name: "Wholesale".to_string(),
                code: "wholesale".to_string(),
                description: Some("Trade customers with group pricing.".to_string()),
                is_default: false,
                position: 1_i64,
            })
            .await?
        }
    };
    if GroupPrice::query()
        .filter(GroupPrice::customer_group_id.eq(wholesale.id) & GroupPrice::product_id.eq(mug.id))
        .first()
        .await?
        .is_none()
    {
        create!(GroupPrice {
            customer_group_id: wholesale.id,
            product_id: mug.id,
            kind: "percent".to_string(),
            percent_basis_points: Some(2000_i64),
            price_cents: None::<i64>,
        })
        .await?;
    }

    // Reviews (approved) on featured products.
    for (product_id, author, rating, title, body) in [
        (
            mug.id,
            "Ayesha",
            5_i64,
            "My daily mug",
            "Comfortable handle, matte finish still looks new.",
        ),
        (
            shirt.id,
            "Bilal",
            4,
            "Good fit",
            "True to size and the fabric breathes well.",
        ),
        (
            lamp.id,
            "Maria",
            5,
            "Perfect desk light",
            "Warm light, sturdy base, no glare on screen.",
        ),
    ] {
        if ProductReview::query()
            .filter(ProductReview::product_id.eq(product_id) & ProductReview::author_name.eq(author.to_string()))
            .first()
            .await?
            .is_none()
        {
            create!(ProductReview {
                product_id,
                user_id: None::<i64>,
                author_name: author.to_string(),
                rating,
                title: Some(title.to_string()),
                body: body.to_string(),
                status: "approved".to_string(),
                is_verified_purchase: true,
                helpful_count: 0_i64,
            })
            .await?;
        }
    }

    // Coupon + price rules.
    if Coupon::query()
        .filter(Coupon::code.eq("WELCOME10".to_string()))
        .first()
        .await?
        .is_none()
    {
        create!(Coupon {
            code: "WELCOME10".to_string(),
            kind: "percent".to_string(),
            value: 10_i64,
            min_order_cents: 0_i64,
            usage_limit: None::<i64>,
            used_count: 0_i64,
            is_active: true,
            starts_at: None,
            ends_at: None,
        })
        .await?;
    }
    for (kind, name, action_kind, action_value, category_id, min_subtotal) in [
        (
            "catalog",
            "Home & Living 5% off",
            "percent_item",
            5_i64,
            Some(home.id),
            0_i64,
        ),
        ("cart", "Free shipping over $100", "free_shipping", 0, None, 10_000),
    ] {
        if PriceRule::query()
            .filter(PriceRule::name.eq(name.to_string()))
            .first()
            .await?
            .is_none()
        {
            create!(PriceRule {
                kind: kind.to_string(),
                name: name.to_string(),
                description: None::<String>,
                priority: 0_i64,
                stop_processing: false,
                is_active: true,
                starts_at: None,
                ends_at: None,
                category_id,
                product_id: None::<i64>,
                customer_group_id: None::<i64>,
                min_subtotal_cents: min_subtotal,
                min_quantity: 0_i64,
                action_kind: action_kind.to_string(),
                action_value,
                buy_quantity: 0_i64,
                get_quantity: 0_i64,
                get_product_id: None::<i64>,
            })
            .await?;
        }
    }

    // CMS pages, block, banner.
    for (slug, title, lead, body, position) in [
        (
            "about",
            "About Rupirate E-Store",
            "Useful goods, honestly priced.",
            "Rupirate E-Store is a demo storefront built with Laravel for Rust and rupirate packages. Every product here is seed data you can replace from the admin panel.",
            0_i64,
        ),
        (
            "shipping-returns",
            "Shipping & returns",
            "Clear delivery and easy returns.",
            "Orders ship from our warehouses with tracking. You can request a return from your account within 30 days of delivery.",
            1,
        ),
        (
            "privacy",
            "Privacy",
            "Your data stays yours.",
            "We store only what an order needs. Export or delete your data any time from Account, Privacy.",
            2,
        ),
    ] {
        if CmsPage::query()
            .filter(CmsPage::slug.eq(slug.to_string()) & CmsPage::channel_id.is_null() & CmsPage::locale_code.is_null())
            .first()
            .await?
            .is_none()
        {
            create!(CmsPage {
                slug: slug.to_string(),
                title: title.to_string(),
                lead: Some(lead.to_string()),
                body: body.to_string(),
                meta_title: Some(format!("{title} | Rupirate E-Store")),
                meta_description: Some(lead.to_string()),
                meta_keywords: None::<String>,
                channel_id: None::<i64>,
                locale_code: None::<String>,
                is_active: true,
                show_in_footer: true,
                position,
            })
            .await?;
        }
    }
    if CmsBlock::query()
        .filter(CmsBlock::code.eq("home-note".to_string()))
        .first()
        .await?
        .is_none()
    {
        create!(CmsBlock {
            code: "home-note".to_string(),
            title: "Made to be used daily".to_string(),
            content: "Every piece in the demo catalog is chosen for daily use: natural materials, repairable construction, honest pricing.".to_string(),
            channel_id: None::<i64>,
            locale_code: None::<String>,
            is_active: true,
            position: 0_i64,
        })
        .await?;
    }
    if Banner::query()
        .filter(Banner::title.eq("Welcome offer".to_string()))
        .first()
        .await?
        .is_none()
    {
        create!(Banner {
            title: "Welcome offer".to_string(),
            subtitle: Some("10% off your first order with code WELCOME10.".to_string()),
            image_url: None::<String>,
            link_url: Some("/products".to_string()),
            button_text: Some("Shop now".to_string()),
            channel_id: None::<i64>,
            locale_code: None::<String>,
            is_active: true,
            starts_at: None,
            ends_at: None,
            position: 0_i64,
        })
        .await?;
    }

    // Phase 6a demo data: a bookable workshop, a gift-card product with
    // a demo card, and a subscription plan on the notebook set.
    let workshop = product(DemoProduct {
        category_id: workspace.id,
        brand_id: Some(rupirate_goods.id),
        product_type: "booking",
        family_id: None,
        tax_category_id: tax,
        name: "Studio Workshop Seat",
        slug: "studio-workshop-seat",
        description: "A two-hour hands-on session in the Rupirate studio. Pick a slot and we will keep your seat.",
        price_cents: 4500,
        compare_at: None,
        stock: 0,
        sku: "BOOK-001",
        image: "https://images.unsplash.com/photo-1524178232363-1fb2b075b655?auto=format&fit=crop&w=1600&q=80",
        weight_grams: None,
        featured: true,
    })
    .await?;
    for weekday in 1..=5_i64 {
        if BookingSchedule::query()
            .filter(BookingSchedule::product_id.eq(workshop.id) & BookingSchedule::weekday.eq(weekday))
            .first()
            .await?
            .is_none()
        {
            create!(BookingSchedule {
                product_id: workshop.id,
                weekday,
                start_time: "10:00".to_string(),
                end_time: "16:00".to_string(),
                slot_duration_minutes: 120_i64,
                capacity: 8_i64,
                is_active: true,
            })
            .await?;
        }
    }
    if BookingBlackout::query()
        .filter(BookingBlackout::product_id.eq(workshop.id))
        .first()
        .await?
        .is_none()
    {
        create!(BookingBlackout {
            product_id: workshop.id,
            date: crate::extensions::date_string(crate::extensions::today().plus(10.days()),),
            reason: Some("Studio closed for maintenance".to_string()),
        })
        .await?;
    }
    let _gift_card_product = product(DemoProduct {
        category_id: home.id,
        brand_id: Some(rupirate_goods.id),
        product_type: "gift_card",
        family_id: None,
        tax_category_id: None,
        name: "Rupirate Gift Card",
        slug: "rupirate-gift-card",
        description: "Send a gift card by email. Choose the amount, add a message, and pick the delivery day.",
        price_cents: 5000,
        compare_at: None,
        stock: 0,
        sku: "GIFT-001",
        image: "https://images.unsplash.com/photo-1549465220-1a8b9238cd48?auto=format&fit=crop&w=1600&q=80",
        weight_grams: None,
        featured: true,
    })
    .await?;
    if GiftCard::query()
        .filter(GiftCard::code.eq("GIFT-DEMO-2026-0001".to_string()))
        .first()
        .await?
        .is_none()
    {
        crate::extensions::issue_gift_card(crate::extensions::NewGiftCard {
            amount_cents: 5000,
            currency: "USD".to_string(),
            purchaser_user_id: Some(admin.id),
            recipient_email: Some(customer.email.clone()),
            recipient_name: Some("Demo Customer".to_string()),
            message: Some("Demo gift card — redeem it at checkout.".to_string()),
            deliver_at: None,
            expires_at: Some(crate::extensions::add_interval(laravel::now().timestamp(), "year", 1)),
            order_id: None,
            order_item_id: None,
            created_by_admin: true,
            code: Some("GIFT-DEMO-2026-0001".to_string()),
        })
        .await?;
    }
    if SubscriptionPlan::query()
        .filter(SubscriptionPlan::product_id.eq(notebooks.id))
        .first()
        .await?
        .is_none()
    {
        create!(SubscriptionPlan {
            product_id: notebooks.id,
            name: "Monthly notebooks".to_string(),
            interval_unit: "month".to_string(),
            interval_count: 1_i64,
            trial_days: 14_i64,
            discount_basis_points: 1000_i64,
            is_active: true,
            position: 0_i64,
        })
        .await?;
    }

    // One paid demo order so the admin order workspace has real data.
    if Order::query()
        .filter(Order::number.eq("RS-DEMO-1".to_string()))
        .first()
        .await?
        .is_none()
    {
        let order = create!(Order {
            number: "RS-DEMO-1".to_string(),
            user_id: Some(customer.id),
            customer_name: "Demo Customer".to_string(),
            customer_email: customer.email.clone(),
            status: "processing".to_string(),
            payment_status: "paid".to_string(),
            currency: "USD".to_string(),
            subtotal_cents: 8200_i64,
            shipping_cents: 999_i64,
            total_cents: 9199_i64,
            shipping_address: Some("12 Garden Town, Lahore 54000, PK".to_string()),
            coupon_code: None::<String>,
            discount_cents: 0_i64,
            tax_cents: 0_i64,
            payment_method_code: Some("bank_transfer".to_string()),
            payment_method_title: Some("Bank transfer".to_string()),
            shipping_method_code: Some("standard".to_string()),
            shipping_method_title: Some("Standard shipping".to_string()),
            paid_at: Some(laravel::now().timestamp()),
        })
        .await?;
        for (product, quantity, unit_price) in [(&mug, 1_i64, 2800_i64), (&wallet, 1, 5400)] {
            create!(OrderItem {
                order_id: order.id,
                product_id: Some(product.id),
                product_name: product.name.clone(),
                variant_id: None::<i64>,
                variant_name: None::<String>,
                sku: product.sku.clone(),
                quantity,
                unit_price_cents: unit_price,
                line_total_cents: unit_price * quantity,
                tax_cents: 0_i64,
            })
            .await?;
        }
        let _ = crate::sales::ensure_invoice(&order).await;
    }

    // Phase 6b demo data: loyalty points for the demo customer, a demo
    // company (customer buys, a second user approves) with credit terms
    // and an approval threshold, quantity tiers, and a priced quote.
    if LoyaltyTransaction::query()
        .filter(LoyaltyTransaction::user_id.eq(customer.id))
        .first()
        .await?
        .is_none()
    {
        crate::b2b::adjust_points(customer.id, 500, Some("Welcome points from the demo seed".to_string())).await?;
    }
    let approver = user("approver@example.com", "Demo Approver", "customer").await?;
    let demo_company = match Company::query()
        .filter(Company::code.eq("CO-DEMO".to_string()))
        .first()
        .await?
    {
        Some(existing) => existing,
        None => {
            create!(Company {
                name: "Demo Trading Co".to_string(),
                code: "CO-DEMO".to_string(),
                tax_id: Some("NTN-1234567".to_string()),
                email: Some("accounts@demo-trading.example".to_string()),
                phone: None::<String>,
                billing_address: Some("12 Garden Town, Lahore 54000, PK".to_string()),
                shipping_address: Some("12 Garden Town, Lahore 54000, PK".to_string()),
                credit_limit_cents: 500_000_i64,
                payment_terms_days: 30_i64,
                approval_threshold_cents: Some(50_000_i64),
                customer_group_id: Some(wholesale.id),
                is_active: true,
            })
            .await?
        }
    };
    for (member_user, role) in [(&customer, "buyer"), (&approver, "approver")] {
        if CompanyMember::query()
            .filter(CompanyMember::company_id.eq(demo_company.id) & CompanyMember::user_id.eq(member_user.id))
            .first()
            .await?
            .is_none()
        {
            create!(CompanyMember {
                company_id: demo_company.id,
                user_id: member_user.id,
                role: role.to_string(),
                is_active: true,
            })
            .await?;
        }
    }
    for (product_id, min_quantity, percent_bp) in [(mug.id, 10_i64, 1000_i64), (notebooks.id, 25, 1500)] {
        if TierPrice::query()
            .filter(TierPrice::product_id.eq(product_id) & TierPrice::min_quantity.eq(min_quantity))
            .first()
            .await?
            .is_none()
        {
            create!(TierPrice {
                product_id,
                customer_group_id: None::<i64>,
                company_id: None::<i64>,
                min_quantity,
                price_cents: None::<i64>,
                percent_basis_points: Some(percent_bp),
                is_active: true,
            })
            .await?;
        }
    }
    if Quote::query()
        .filter(Quote::user_id.eq(customer.id))
        .first()
        .await?
        .is_none()
    {
        let quote = crate::b2b::create_quote_request(
            &customer,
            Some(demo_company.id),
            Some("Bulk order for the office — best price please.".to_string()),
            "USD",
            vec![(mug.clone(), None, None, 20, mug.price_cents)],
        )
        .await?;
        // Price it so the demo account shows an accept-ready quote.
        let items = crate::b2b::quote_items(quote.id).await;
        let mut subtotal = 0_i64;
        for mut item in items {
            let price = mug.price_cents * 85 / 100;
            subtotal += price * item.quantity;
            laravel::model::update!(item {
                unit_price_cents: Some(price),
                line_total_cents: price * item.quantity,
            })
            .await?;
        }
        let mut quote = quote;
        laravel::model::update!(quote {
            status: "quoted".to_string(),
            subtotal_cents: subtotal,
            total_cents: subtotal,
            valid_until: Some(crate::b2b::days_from_now(14)),
            admin_note: Some("15% bulk discount applied.".to_string()),
            responded_by: Some(admin.id),
            responded_at: Some(laravel::now().timestamp()),
        })
        .await?;
    }

    // Phase 6c demo data: an approved seller with live products, a
    // category commission rate, and one paid seller order so the
    // commission ledger and seller balance have real rows.
    let seller_user = user("seller@example.com", "Demo Seller", "customer").await?;
    let demo_seller = match Seller::query()
        .filter(Seller::slug.eq("demo-crafts".to_string()))
        .first()
        .await?
    {
        Some(existing) => existing,
        None => {
            create!(Seller {
                user_id: seller_user.id,
                store_name: "Demo Crafts".to_string(),
                slug: "demo-crafts".to_string(),
                description: Some("Handmade goods from an independent demo seller.".to_string()),
                email: Some(seller_user.email.clone()),
                payout_email: Some(seller_user.email.clone()),
                status: "approved".to_string(),
                commission_basis_points: None::<i64>,
                approved_at: Some(laravel::now().timestamp()),
            })
            .await?
        }
    };
    if CategoryCommission::query()
        .filter(CategoryCommission::category_id.eq(home.id))
        .first()
        .await?
        .is_none()
    {
        create!(CategoryCommission {
            category_id: home.id,
            commission_basis_points: 1200_i64,
        })
        .await?;
    }
    let mut seller_products = Vec::new();
    for (name, slug, price_cents, stock, sku) in [
        (
            "Handwoven Basket",
            "handwoven-basket",
            4200_i64,
            25_i64,
            "DEMO-CRAFT-001",
        ),
        ("Clay Vase", "clay-vase", 3600, 18, "DEMO-CRAFT-002"),
    ] {
        let existing = Product::query()
            .filter(Product::slug.eq(slug.to_string()))
            .first()
            .await?;
        let row = match existing {
            Some(row) => row,
            None => {
                create!(Product {
                    category_id: home.id,
                    product_type: "simple".to_string(),
                    name: name.to_string(),
                    slug: slug.to_string(),
                    description: Some(format!("{name} by Demo Crafts, an independent seller on Rupirate.")),
                    price_cents,
                    stock,
                    sku: Some(sku.to_string()),
                    image_url: Some(
                        "https://images.unsplash.com/photo-1459411552884-841db9b3cc2a?auto=format&fit=crop&w=1600&q=80"
                            .to_string(),
                    ),
                    is_featured: false,
                    is_active: true,
                    seller_id: Some(demo_seller.id),
                    approval_status: "approved".to_string(),
                })
                .await?
            }
        };
        let _ = crate::inventory::set_available(crate::inventory::Pool::product(row.id), row.stock, "demo seed").await;
        seller_products.push(row);
    }
    if Order::query()
        .filter(Order::number.eq("RS-DEMO-SELLER-1".to_string()))
        .first()
        .await?
        .is_none()
    {
        let basket = &seller_products[0];
        let order = create!(Order {
            number: "RS-DEMO-SELLER-1".to_string(),
            user_id: Some(customer.id),
            customer_name: "Demo Customer".to_string(),
            customer_email: customer.email.clone(),
            status: "processing".to_string(),
            payment_status: "paid".to_string(),
            currency: "USD".to_string(),
            subtotal_cents: basket.price_cents,
            shipping_cents: 999_i64,
            total_cents: basket.price_cents + 999,
            shipping_address: Some("12 Garden Town, Lahore 54000, PK".to_string()),
            coupon_code: None::<String>,
            discount_cents: 0_i64,
            tax_cents: 0_i64,
            payment_method_code: Some("bank_transfer".to_string()),
            payment_method_title: Some("Bank transfer".to_string()),
            shipping_method_code: Some("standard".to_string()),
            shipping_method_title: Some("Standard shipping".to_string()),
            paid_at: Some(laravel::now().timestamp()),
        })
        .await?;
        create!(OrderItem {
            order_id: order.id,
            product_id: Some(basket.id),
            product_name: basket.name.clone(),
            variant_id: None::<i64>,
            variant_name: None::<String>,
            sku: basket.sku.clone(),
            quantity: 1_i64,
            unit_price_cents: basket.price_cents,
            line_total_cents: basket.price_cents,
            tax_cents: 0_i64,
            seller_id: Some(demo_seller.id),
            seller_name: Some(demo_seller.store_name.clone()),
        })
        .await?;
        let _ = crate::sales::ensure_invoice(&order).await;
        // Credits the seller at the category rate (12%) + ledger row.
        let _ = crate::marketplace::on_order_paid(&order).await;
    }

    Ok(())
}
