use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Category, Product, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Saad Majeed",
        email: "saadmajeed.dev@gmail.com",
        role: "admin".to_string(),
    })
    .await
    .ok();

    let home = create!(Category {
        parent_id: None::<i64>,
        name: "Home & Living".to_string(),
        slug: "home-living".to_string(),
        description: Some("Warm, useful pieces for every room.".to_string()),
        image_url: Some(
            "https://images.unsplash.com/photo-1523275335684-37898b6baf30?auto=format&fit=crop&w=1600&q=80".to_string()
        ),
        position: 0_i64,
        is_active: true,
    })
    .await?;

    let accessories = create!(Category {
        parent_id: None::<i64>,
        name: "Accessories".to_string(),
        slug: "accessories".to_string(),
        description: Some("Small details that make a difference.".to_string()),
        image_url: Some(
            "https://images.unsplash.com/photo-1526170375885-4d8ecf77b99f?auto=format&fit=crop&w=1600&q=80".to_string()
        ),
        position: 1_i64,
        is_active: true,
    })
    .await?;

    let workspace = create!(Category {
        parent_id: None::<i64>,
        name: "Workspace".to_string(),
        slug: "workspace".to_string(),
        description: Some("Tools for focused, beautiful work.".to_string()),
        image_url: Some(
            "https://images.unsplash.com/photo-1497215728101-856f4ea42174?auto=format&fit=crop&w=1600&q=80".to_string()
        ),
        position: 2_i64,
        is_active: true,
    })
    .await?;

    let products = vec![
        (
            home.id,
            "Ceramic Mug",
            "ceramic-mug",
            "A matte ceramic mug with a comfortable handle and clean finish.",
            2800i64,
            Some(3400i64),
            24i64,
            true,
            "https://images.unsplash.com/photo-1514228742587-6b1558fcca3d?auto=format&fit=crop&w=1600&q=80",
        ),
        (
            home.id,
            "Linen Throw",
            "linen-throw",
            "Soft linen throw for slow mornings and cozy evenings.",
            6900i64,
            None::<i64>,
            12i64,
            true,
            "https://images.unsplash.com/photo-1522758971460-1d21eed7dc1d?auto=format&fit=crop&w=1600&q=80",
        ),
        (
            accessories.id,
            "Leather Wallet",
            "leather-wallet",
            "Slim leather wallet with room for essentials.",
            5400i64,
            Some(6200i64),
            18i64,
            true,
            "https://images.unsplash.com/photo-1627123424574-724758594e93?auto=format&fit=crop&w=1600&q=80",
        ),
        (
            accessories.id,
            "Everyday Tote",
            "everyday-tote",
            "A durable tote bag built for daily carry.",
            4800i64,
            None::<i64>,
            20i64,
            false,
            "https://images.unsplash.com/photo-1544816155-12df9643f363?auto=format&fit=crop&w=1600&q=80",
        ),
        (
            workspace.id,
            "Desk Lamp",
            "desk-lamp",
            "Warm, focused light for your workspace.",
            8900i64,
            None::<i64>,
            9i64,
            true,
            "https://images.unsplash.com/photo-1507473885765-e6ed057f782c?auto=format&fit=crop&w=1600&q=80",
        ),
        (
            workspace.id,
            "Notebook Set",
            "notebook-set",
            "A set of clean, minimal notebooks for ideas and plans.",
            2200i64,
            None::<i64>,
            30i64,
            false,
            "https://images.unsplash.com/photo-1517842645767-c639042777db?auto=format&fit=crop&w=1600&q=80",
        ),
    ];

    for (category_id, name, slug, description, price_cents, compare_at, stock, featured, image_url) in products {
        create!(Product {
            category_id: category_id,
            brand_id: None::<i64>,
            name: name.to_string(),
            slug: slug.to_string(),
            description: Some(description.to_string()),
            price_cents: price_cents,
            compare_at_price_cents: compare_at,
            stock: stock,
            sku: None::<String>,
            image_url: Some(image_url.to_string()),
            is_featured: featured,
            is_active: true,
        })
        .await?;
    }

    Ok(())
}
