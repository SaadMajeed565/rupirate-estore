use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::admin::ensure_permission;
use crate::models::{AttributeOption, CatalogAttribute, User};

#[laravel::query]
pub struct AttributeFilters {
    #[validate(max_length(100))]
    pub q: Option<String>,
    #[validate(one_of(["text", "textarea", "select", "multiselect", "boolean", "price", "date", "image", "file"]))]
    pub kind: Option<String>,
    #[validate(one_of(["position", "name", "newest", "oldest"]))]
    pub sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AttributeOptionInput {
    #[validate(max_length(255))]
    pub label: Option<String>,
    #[validate(max_length(255))]
    pub value: Option<String>,
    #[validate(max_length(255))]
    pub swatch: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreAttribute {
    #[transform(lowercase)]
    #[validate(required, max_length(100), unique(CatalogAttribute::code))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, one_of(["text", "textarea", "select", "multiselect", "boolean", "price", "date", "image", "file"]))]
    pub kind: String,
    #[serde(default)]
    pub is_configurable: bool,
    #[serde(default)]
    pub is_filterable: bool,
    #[serde(default)]
    pub is_required: bool,
    #[serde(default)]
    pub position: i64,
    #[serde(default)]
    pub options: Vec<AttributeOptionInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAttribute {
    #[transform(lowercase)]
    #[validate(required, max_length(100), unique(CatalogAttribute::code, ignore = route("catalog_attribute")))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, one_of(["text", "textarea", "select", "multiselect", "boolean", "price", "date", "image", "file"]))]
    pub kind: String,
    #[serde(default)]
    pub is_configurable: bool,
    #[serde(default)]
    pub is_filterable: bool,
    #[serde(default)]
    pub is_required: bool,
    #[serde(default)]
    pub position: i64,
    #[serde(default)]
    pub options: Vec<AttributeOptionInput>,
}

async fn sync_options(attribute_id: i64, options: Vec<AttributeOptionInput>) -> laravel::Result<()> {
    AttributeOption::query()
        .filter(AttributeOption::catalog_attribute_id.eq(attribute_id))
        .delete()
        .await?;
    for (i, option) in options.into_iter().enumerate() {
        let label = option.label.unwrap_or_default().trim().to_string();
        let value = option.value.unwrap_or_default().trim().to_string();
        if label.is_empty() && value.is_empty() {
            continue;
        }
        let label = if label.is_empty() { value.clone() } else { label };
        let value = if value.is_empty() {
            label.to_lowercase().replace(' ', "-")
        } else {
            value
        };
        let _ = create!(AttributeOption {
            catalog_attribute_id: attribute_id,
            label,
            value,
            swatch: option.swatch.filter(|s| !s.trim().is_empty()),
            position: i as i64,
        })
        .await?;
    }
    Ok(())
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<AttributeFilters>,
) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;
    let q = filters.q.clone().unwrap_or_default().trim().to_string();
    let kind = filters.kind.clone().unwrap_or_default();
    let sort = filters.sort.clone().unwrap_or_else(|| "position".to_string());

    let mut query = CatalogAttribute::query().with_count(CatalogAttribute::options);
    if !q.is_empty() {
        query = query.filter(CatalogAttribute::name.contains(q.clone()) | CatalogAttribute::code.contains(q.clone()));
    }
    if !kind.is_empty() {
        query = query.filter(CatalogAttribute::kind.eq(kind.clone()));
    }
    query = match sort.as_str() {
        "name" => query
            .order_by(CatalogAttribute::name.asc())
            .order_by(CatalogAttribute::id.asc()),
        "newest" => query
            .order_by(CatalogAttribute::created_at.desc())
            .order_by(CatalogAttribute::id.desc()),
        "oldest" => query
            .order_by(CatalogAttribute::created_at.asc())
            .order_by(CatalogAttribute::id.asc()),
        _ => query
            .order_by(CatalogAttribute::position.asc())
            .order_by(CatalogAttribute::id.asc()),
    };
    let attributes = query.paginate(15).await?.with_query_string();
    Ok(inertia::render(
        "Admin/Attributes/Index",
        props! {
            attributes,
            filters => serde_json::json!({ "q": q, "kind": kind, "sort": sort }),
        },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;
    Ok(inertia::render("Admin/Attributes/Create", props! {}))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreAttribute>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;
    let options = input.options;
    let attribute = create!(CatalogAttribute {
        code: input.code,
        name: input.name,
        kind: input.kind,
        is_configurable: input.is_configurable,
        is_filterable: input.is_filterable,
        is_required: input.is_required,
        position: input.position,
    })
    .await?;
    sync_options(attribute.id, options).await?;
    Ok(Redirect::to("/admin/catalog-structure?tab=attributes").with("status", "Attribute created."))
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    catalog_attribute: CatalogAttribute,
) -> laravel::Result<Page> {
    ensure_permission(&user, "catalog.manage").await?;
    let options = AttributeOption::query()
        .filter(AttributeOption::catalog_attribute_id.eq(catalog_attribute.id))
        .order_by(AttributeOption::position.asc())
        .order_by(AttributeOption::id.asc())
        .get()
        .await
        .unwrap_or_default();
    Ok(inertia::render(
        "Admin/Attributes/Edit",
        props! { attribute => catalog_attribute, options },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut catalog_attribute: CatalogAttribute,
    Valid(input): Valid<UpdateAttribute>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;
    let options = input.options;
    let code = input.code;
    let name = input.name;
    let kind = input.kind;
    let is_configurable = input.is_configurable;
    let is_filterable = input.is_filterable;
    let is_required = input.is_required;
    let position = input.position;
    laravel::model::update!(catalog_attribute {
        code,
        name,
        kind,
        is_configurable,
        is_filterable,
        is_required,
        position
    })
    .await?;
    sync_options(catalog_attribute.id, options).await?;
    Ok(Redirect::to(format!("/admin/attributes/{}/edit", catalog_attribute.id)).with("status", "Attribute updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    catalog_attribute: CatalogAttribute,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;
    catalog_attribute.delete().await?;
    Ok(Redirect::to("/admin/catalog-structure?tab=attributes").with("status", "Attribute deleted."))
}
