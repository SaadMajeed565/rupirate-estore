//! Admin CRUD for shipping zones and methods (Phase 2b). Store domain
//! records; rate calculation lives in `crate::checkout_methods`.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::checkout_methods;
use crate::http::handlers::admin::ensure_permission;
use crate::models::{ShippingMethod, ShippingRateTier, ShippingZone, ShippingZoneRegion, User};

fn default_true() -> bool {
    true
}

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

// ---------- Zones ----------

#[laravel::input]
#[validate(authenticated)]
pub struct RegionInput {
    #[validate(max_length(80))]
    pub country: Option<String>,
    #[validate(max_length(120))]
    pub state: Option<String>,
    #[validate(max_length(30))]
    pub postcode_from: Option<String>,
    #[validate(max_length(30))]
    pub postcode_to: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ZoneForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(100))]
    pub code: String,
    #[serde(default = "default_true")]
    pub is_active: bool,
    #[serde(default)]
    pub position: i64,
    #[serde(default)]
    pub regions: Vec<RegionInput>,
}

async fn sync_regions(zone_id: i64, regions: Vec<RegionInput>) -> laravel::Result<()> {
    ShippingZoneRegion::query()
        .filter(ShippingZoneRegion::shipping_zone_id.eq(zone_id))
        .delete()
        .await?;
    for region in regions {
        let country = clean(region.country).map(|value| value.to_uppercase());
        let state = clean(region.state);
        let postcode_from = clean(region.postcode_from);
        let postcode_to = clean(region.postcode_to);
        if country.is_none() && state.is_none() && postcode_from.is_none() && postcode_to.is_none() {
            continue;
        }
        let _ = create!(ShippingZoneRegion {
            shipping_zone_id: zone_id,
            country,
            state,
            postcode_from,
            postcode_to,
        })
        .await?;
    }
    Ok(())
}

async fn zone_regions(zone_id: i64) -> Vec<ShippingZoneRegion> {
    ShippingZoneRegion::query()
        .filter(ShippingZoneRegion::shipping_zone_id.eq(zone_id))
        .order_by(ShippingZoneRegion::id.asc())
        .get()
        .await
        .unwrap_or_default()
}

pub async fn zones_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    checkout_methods::ensure_defaults().await;
    let zones = ShippingZone::query()
        .order_by(ShippingZone::position.asc())
        .order_by(ShippingZone::name.asc())
        .paginate(15)
        .await?
        .with_query_string();
    Ok(inertia::render("Admin/ShippingZones/Index", props! { zones }))
}

pub async fn zones_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(inertia::render("Admin/ShippingZones/Create", props! {}))
}

pub async fn zones_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ZoneForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    if ShippingZone::query()
        .filter(ShippingZone::code.eq(input.code.clone()))
        .exists()
        .await?
    {
        invalid!(code => "A shipping zone with this code already exists.");
    }
    let zone = create!(ShippingZone {
        name: input.name,
        code: input.code,
        is_active: input.is_active,
        position: input.position,
    })
    .await?;
    sync_regions(zone.id, input.regions).await?;
    Ok(Redirect::to("/admin/shipping-zones").with("status", "Shipping zone created."))
}

pub async fn zones_edit(Authenticated(user): Authenticated<User>, zone: ShippingZone) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    let regions = zone_regions(zone.id).await;
    Ok(inertia::render("Admin/ShippingZones/Edit", props! { zone, regions }))
}

pub async fn zones_update(
    Authenticated(user): Authenticated<User>,
    mut zone: ShippingZone,
    Valid(input): Valid<ZoneForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    if ShippingZone::query()
        .filter(ShippingZone::code.eq(input.code.clone()) & ShippingZone::id.ne(zone.id))
        .exists()
        .await?
    {
        invalid!(code => "A shipping zone with this code already exists.");
    }
    let name = input.name;
    let code = input.code;
    let is_active = input.is_active;
    let position = input.position;
    let zone_id = zone.id;
    laravel::model::update!(zone {
        name,
        code,
        is_active,
        position
    })
    .await?;
    sync_regions(zone_id, input.regions).await?;
    Ok(Redirect::to(format!("/admin/shipping-zones/{zone_id}/edit")).with("status", "Shipping zone updated."))
}

pub async fn zones_destroy(Authenticated(user): Authenticated<User>, zone: ShippingZone) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    // Methods pointing at the zone become available everywhere rather
    // than silently vanishing from checkout.
    ShippingMethod::query()
        .filter(ShippingMethod::shipping_zone_id.eq(zone.id))
        .update()
        .shipping_zone_id(None::<i64>)
        .await?;
    zone.delete().await?;
    Ok(Redirect::to("/admin/shipping-zones").with("status", "Shipping zone deleted."))
}

// ---------- Methods ----------

#[laravel::input]
#[validate(authenticated)]
pub struct TierInput {
    #[serde(default)]
    #[validate(min_value(0))]
    pub min_weight_grams: i64,
    #[validate(min_value(0))]
    pub max_weight_grams: Option<i64>,
    #[serde(default)]
    #[validate(min_value(0))]
    pub amount_cents: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct MethodForm {
    #[transform(lowercase)]
    #[validate(required, max_length(100))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(500))]
    pub description: Option<String>,
    #[validate(required, one_of(["flat", "free", "weight", "per_item", "pickup"]))]
    pub kind: String,
    pub shipping_zone_id: Option<i64>,
    #[serde(default)]
    #[validate(min_value(0))]
    pub amount_cents: i64,
    #[serde(default)]
    #[validate(min_value(0))]
    pub per_item_cents: i64,
    #[validate(min_value(0))]
    pub min_order_cents: Option<i64>,
    #[validate(min_value(0))]
    pub max_order_cents: Option<i64>,
    #[serde(default = "default_true")]
    pub is_active: bool,
    #[serde(default)]
    pub position: i64,
    #[serde(default)]
    pub tiers: Vec<TierInput>,
}

async fn sync_tiers(method_id: i64, tiers: Vec<TierInput>) -> laravel::Result<()> {
    ShippingRateTier::query()
        .filter(ShippingRateTier::shipping_method_id.eq(method_id))
        .delete()
        .await?;
    for (index, tier) in tiers.into_iter().enumerate() {
        if let Some(max) = tier.max_weight_grams
            && max < tier.min_weight_grams
        {
            invalid!(tiers => "A weight tier's maximum must be at least its minimum.");
        }
        let _ = create!(ShippingRateTier {
            shipping_method_id: method_id,
            min_weight_grams: tier.min_weight_grams,
            max_weight_grams: tier.max_weight_grams,
            amount_cents: tier.amount_cents,
            position: index as i64,
        })
        .await?;
    }
    Ok(())
}

async fn method_form_props(method: Option<ShippingMethod>) -> laravel::Result<Page> {
    checkout_methods::ensure_defaults().await;
    let zones = ShippingZone::query()
        .order_by(ShippingZone::position.asc())
        .order_by(ShippingZone::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let tiers = match &method {
        Some(method) => ShippingRateTier::query()
            .filter(ShippingRateTier::shipping_method_id.eq(method.id))
            .order_by(ShippingRateTier::min_weight_grams.asc())
            .get()
            .await
            .unwrap_or_default(),
        None => Vec::new(),
    };
    let page = if method.is_some() {
        "Admin/Shipping/Edit"
    } else {
        "Admin/Shipping/Create"
    };
    Ok(inertia::render(page, props! { method, zones, tiers }))
}

async fn validate_zone(zone_id: Option<i64>) -> laravel::Result<()> {
    if let Some(zone_id) = zone_id
        && ShippingZone::find(zone_id).await?.is_none()
    {
        invalid!(shipping_zone_id => "Choose an existing shipping zone.");
    }
    Ok(())
}

pub async fn methods_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    checkout_methods::ensure_defaults().await;
    let methods = ShippingMethod::query()
        .order_by(ShippingMethod::position.asc())
        .order_by(ShippingMethod::id.asc())
        .paginate(15)
        .await?
        .with_query_string();
    let zones = ShippingZone::query().get().await.unwrap_or_default();
    Ok(inertia::render("Admin/Shipping/Index", props! { methods, zones }))
}

pub async fn methods_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    method_form_props(None).await
}

pub async fn methods_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<MethodForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    validate_zone(input.shipping_zone_id).await?;
    if ShippingMethod::query()
        .filter(ShippingMethod::code.eq(input.code.clone()))
        .exists()
        .await?
    {
        invalid!(code => "A shipping method with this code already exists.");
    }
    let method = create!(ShippingMethod {
        code: input.code,
        title: input.title,
        description: clean(input.description),
        kind: input.kind,
        shipping_zone_id: input.shipping_zone_id,
        amount_cents: input.amount_cents,
        per_item_cents: input.per_item_cents,
        min_order_cents: input.min_order_cents,
        max_order_cents: input.max_order_cents,
        is_active: input.is_active,
        position: input.position,
    })
    .await?;
    sync_tiers(method.id, input.tiers).await?;
    Ok(Redirect::to("/admin/shipping").with("status", "Shipping method created."))
}

pub async fn methods_edit(Authenticated(user): Authenticated<User>, method: ShippingMethod) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;
    method_form_props(Some(method)).await
}

pub async fn methods_update(
    Authenticated(user): Authenticated<User>,
    mut method: ShippingMethod,
    Valid(input): Valid<MethodForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    validate_zone(input.shipping_zone_id).await?;
    if ShippingMethod::query()
        .filter(ShippingMethod::code.eq(input.code.clone()) & ShippingMethod::id.ne(method.id))
        .exists()
        .await?
    {
        invalid!(code => "A shipping method with this code already exists.");
    }
    let code = input.code;
    let title = input.title;
    let description = clean(input.description);
    let kind = input.kind;
    let shipping_zone_id = input.shipping_zone_id;
    let amount_cents = input.amount_cents;
    let per_item_cents = input.per_item_cents;
    let min_order_cents = input.min_order_cents;
    let max_order_cents = input.max_order_cents;
    let is_active = input.is_active;
    let position = input.position;
    let method_id = method.id;
    laravel::model::update!(method {
        code,
        title,
        description,
        kind,
        shipping_zone_id,
        amount_cents,
        per_item_cents,
        min_order_cents,
        max_order_cents,
        is_active,
        position
    })
    .await?;
    sync_tiers(method_id, input.tiers).await?;
    Ok(Redirect::to(format!("/admin/shipping/{method_id}/edit")).with("status", "Shipping method updated."))
}

pub async fn methods_destroy(
    Authenticated(user): Authenticated<User>,
    method: ShippingMethod,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    method.delete().await?;
    Ok(Redirect::to("/admin/shipping").with("status", "Shipping method deleted."))
}
