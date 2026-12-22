use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::admin::ensure_permission;
use crate::models::{AttributeFamily, AttributeFamilyAttribute, CatalogAttribute, Product, User};

#[laravel::query]
pub struct FamilyFilters {
    #[validate(max_length(100))]
    pub q: Option<String>,
    #[validate(one_of(["position", "name", "newest", "oldest"]))]
    pub sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreFamily {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(100), unique(AttributeFamily::code))]
    pub code: String,
    #[serde(default)]
    pub position: i64,
    #[serde(default)]
    #[validate(bail, max_items(200), each(exists(CatalogAttribute::id)))]
    pub attribute_ids: Vec<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateFamily {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(100), unique(AttributeFamily::code, ignore = route("attribute_family")))]
    pub code: String,
    #[serde(default)]
    pub position: i64,
    #[serde(default)]
    #[validate(bail, max_items(200), each(exists(CatalogAttribute::id)))]
    pub attribute_ids: Vec<i64>,
}

async fn sync_attributes(family_id: i64, attribute_ids: Vec<i64>) -> laravel::Result<()> {
    let existing = AttributeFamilyAttribute::query()
        .filter(AttributeFamilyAttribute::attribute_family_id.eq(family_id))
        .get()
        .await?;
    let groups: HashMap<i64, String> = existing
        .into_iter()
        .map(|link| (link.catalog_attribute_id, link.group_name))
        .collect();

    AttributeFamilyAttribute::query()
        .filter(AttributeFamilyAttribute::attribute_family_id.eq(family_id))
        .delete()
        .await?;

    let mut seen = std::collections::HashSet::new();
    let mut position = 0_i64;
    for attribute_id in attribute_ids {
        if !seen.insert(attribute_id) {
            continue;
        }
        let _ = create!(AttributeFamilyAttribute {
            attribute_family_id: family_id,
            catalog_attribute_id: attribute_id,
            group_name: groups
                .get(&attribute_id)
                .cloned()
                .unwrap_or_else(|| "General".to_string()),
            position,
        })
        .await?;
        position += 1;
    }
    Ok(())
}

async fn all_attributes() -> Vec<CatalogAttribute> {
    CatalogAttribute::query()
        .order_by(CatalogAttribute::position.asc())
        .order_by(CatalogAttribute::name.asc())
        .get()
        .await
        .unwrap_or_default()
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<FamilyFilters>,
) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;
    let q = filters.q.clone().unwrap_or_default().trim().to_string();
    let sort = filters.sort.clone().unwrap_or_else(|| "position".to_string());
    let mut query = AttributeFamily::query().with_count(AttributeFamily::attributes);
    if !q.is_empty() {
        query = query.filter(AttributeFamily::name.contains(q.clone()) | AttributeFamily::code.contains(q.clone()));
    }
    query = match sort.as_str() {
        "name" => query
            .order_by(AttributeFamily::name.asc())
            .order_by(AttributeFamily::id.asc()),
        "newest" => query
            .order_by(AttributeFamily::created_at.desc())
            .order_by(AttributeFamily::id.desc()),
        "oldest" => query
            .order_by(AttributeFamily::created_at.asc())
            .order_by(AttributeFamily::id.asc()),
        _ => query
            .order_by(AttributeFamily::position.asc())
            .order_by(AttributeFamily::id.asc()),
    };
    let families = query.paginate(15).await?.with_query_string();
    Ok(inertia::render(
        "Admin/Families/Index",
        props! {
            families,
            filters => serde_json::json!({ "q": q, "sort": sort }),
        },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;
    let attributes = all_attributes().await;
    Ok(inertia::render("Admin/Families/Create", props! { attributes }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreFamily>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;
    let attribute_ids = input.attribute_ids;
    let family = create!(AttributeFamily {
        name: input.name,
        code: input.code,
        position: input.position,
    })
    .await?;
    sync_attributes(family.id, attribute_ids).await?;
    Ok(Redirect::to("/admin/families").with("status", "Attribute family created."))
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    attribute_family: AttributeFamily,
) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;
    let attributes = all_attributes().await;
    let assigned_attribute_ids: Vec<i64> = AttributeFamilyAttribute::query()
        .filter(AttributeFamilyAttribute::attribute_family_id.eq(attribute_family.id))
        .order_by(AttributeFamilyAttribute::position.asc())
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|link| link.catalog_attribute_id)
        .collect();
    Ok(inertia::render(
        "Admin/Families/Edit",
        props! {
            family => attribute_family,
            attributes,
            assignedAttributeIds => assigned_attribute_ids,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut attribute_family: AttributeFamily,
    Valid(input): Valid<UpdateFamily>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;
    let attribute_ids = input.attribute_ids;
    let name = input.name;
    let code = input.code;
    let position = input.position;
    laravel::model::update!(attribute_family { name, code, position }).await?;
    sync_attributes(attribute_family.id, attribute_ids).await?;
    Ok(Redirect::to(format!("/admin/families/{}/edit", attribute_family.id))
        .with("status", "Attribute family updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    attribute_family: AttributeFamily,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;
    Product::query()
        .filter(Product::attribute_family_id.eq(attribute_family.id))
        .update()
        .attribute_family_id(None::<i64>)
        .await?;
    attribute_family.delete().await?;
    Ok(Redirect::to("/admin/families").with("status", "Attribute family deleted."))
}
