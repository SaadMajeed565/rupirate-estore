//! Admin for Phase 6a: booking schedules/blackouts/bookings,
//! subscription plans/subscriptions, gift cards.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::admin::ensure_permission;
use crate::models::{
    Booking, BookingBlackout, BookingSchedule, GiftCard, Product, SUBSCRIPTION_INTERVALS, Subscription,
    SubscriptionPlan, User,
};

async fn guard(user: &User) -> laravel::Result<()> {
    ensure_permission(user, "extensions.manage").await
}

fn flash(request: &Request, message: &str) {
    if let Ok(session) = request.session() {
        session.flash("status", message.to_string());
    }
}

#[laravel::query]
pub struct TabQuery {
    #[validate(max_length(32))]
    pub tab: Option<String>,
}

fn tab_or<'a>(query: &'a TabQuery, allowed: &[&str], fallback: &'a str) -> &'a str {
    match query.tab.as_deref() {
        Some(tab) if allowed.contains(&tab) => tab,
        _ => fallback,
    }
}

// ---------------------------------------------------------------- bookings

pub async fn bookings_index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<TabQuery>,
) -> laravel::Result<Page> {
    guard(&user).await?;
    let tab = tab_or(&query, &["calendar", "schedules"], "calendar");
    let products = Product::query()
        .filter(Product::product_type.eq("booking".to_string()))
        .order_by(Product::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let schedules = BookingSchedule::query()
        .order_by(BookingSchedule::product_id.asc())
        .order_by(BookingSchedule::weekday.asc())
        .order_by(BookingSchedule::start_time.asc())
        .get()
        .await
        .unwrap_or_default();
    let blackouts = BookingBlackout::query()
        .order_by(BookingBlackout::date.asc())
        .get()
        .await
        .unwrap_or_default();
    let rows = Booking::query()
        .order_by(Booking::slot_date.desc())
        .order_by(Booking::start_time.asc())
        .limit(200)
        .get()
        .await
        .unwrap_or_default();
    let mut bookings = Vec::new();
    for booking in rows {
        let product_name = Product::find(booking.product_id)
            .await
            .ok()
            .flatten()
            .map(|product| product.name)
            .unwrap_or_default();
        bookings.push(serde_json::json!({
            "id": booking.id,
            "product_name": product_name,
            "customer_name": booking.customer_name,
            "customer_email": booking.customer_email,
            "slot_date": booking.slot_date,
            "start_time": booking.start_time,
            "end_time": booking.end_time,
            "quantity": booking.quantity,
            "status": booking.status,
            "order_id": booking.order_id,
        }));
    }
    Ok(inertia::render(
        "Admin/Extensions/Bookings",
        props! {
            tab => tab,
            products => products.iter().map(|p| serde_json::json!({"id": p.id, "name": p.name})).collect::<Vec<_>>(),
            schedules,
            blackouts,
            bookings,
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct ScheduleForm {
    pub product_id: i64,
    pub weekday: i64,
    pub start_time: String,
    pub end_time: String,
    #[serde(default = "sixty")]
    pub slot_duration_minutes: i64,
    #[serde(default = "one")]
    pub capacity: i64,
}

fn sixty() -> i64 {
    60
}

fn one() -> i64 {
    1
}

pub async fn schedules_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<ScheduleForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let request = input.request();
    let valid = (1..=7).contains(&input.weekday)
        && input.start_time.len() == 5
        && input.end_time.len() == 5
        && input.end_time > input.start_time
        && input.slot_duration_minutes >= 5
        && input.capacity >= 1;
    if !valid {
        flash(
            request,
            "Check the schedule: weekday 1-7, end after start, duration at least 5 minutes.",
        );
        return Ok(Redirect::to("/admin/bookings?tab=schedules"));
    }
    let _ = create!(BookingSchedule {
        product_id: input.product_id,
        weekday: input.weekday,
        start_time: input.start_time.clone(),
        end_time: input.end_time.clone(),
        slot_duration_minutes: input.slot_duration_minutes,
        capacity: input.capacity,
        is_active: true,
    })
    .await?;
    flash(request, "Schedule added.");
    Ok(Redirect::to("/admin/bookings?tab=schedules"))
}

pub async fn schedules_destroy(
    Authenticated(user): Authenticated<User>,
    schedule: BookingSchedule,
    request: Request,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    schedule.delete().await?;
    flash(&request, "Schedule removed.");
    Ok(Redirect::to("/admin/bookings?tab=schedules"))
}

#[laravel::input]
#[validate(anyone)]
pub struct BlackoutForm {
    pub product_id: i64,
    pub date: String,
    #[serde(default)]
    pub reason: Option<String>,
}

pub async fn blackouts_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<BlackoutForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let request = input.request();
    if crate::extensions::parse_date(&input.date).is_none() {
        flash(request, "Enter a valid blackout date (YYYY-MM-DD).");
        return Ok(Redirect::to("/admin/bookings?tab=schedules"));
    }
    let exists = BookingBlackout::query()
        .filter(BookingBlackout::product_id.eq(input.product_id) & BookingBlackout::date.eq(input.date.clone()))
        .exists()
        .await?;
    if !exists {
        let _ = create!(BookingBlackout {
            product_id: input.product_id,
            date: input.date.clone(),
            reason: input.reason.clone(),
        })
        .await?;
    }
    flash(request, "Blackout date added.");
    Ok(Redirect::to("/admin/bookings?tab=schedules"))
}

pub async fn blackouts_destroy(
    Authenticated(user): Authenticated<User>,
    blackout: BookingBlackout,
    request: Request,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    blackout.delete().await?;
    flash(&request, "Blackout removed.");
    Ok(Redirect::to("/admin/bookings?tab=schedules"))
}

#[laravel::input]
#[validate(anyone)]
pub struct BookingStatusForm {
    pub status: String,
}

pub async fn bookings_update(
    Authenticated(user): Authenticated<User>,
    booking: Booking,
    input: ValidRequest<BookingStatusForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    if crate::models::BOOKING_STATUSES.contains(&input.status.as_str()) {
        let mut booking = booking;
        update!(booking {
            status: input.status.clone()
        })
        .await?;
    }
    flash(input.request(), "Booking updated.");
    Ok(Redirect::to("/admin/bookings?tab=calendar"))
}

// ------------------------------------------------------------ subscriptions

pub async fn subscriptions_index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<TabQuery>,
) -> laravel::Result<Page> {
    guard(&user).await?;
    let tab = tab_or(&query, &["subscribers", "plans"], "subscribers");
    let products = Product::query()
        .filter(Product::is_active.eq(true))
        .order_by(Product::name.asc())
        .limit(200)
        .get()
        .await
        .unwrap_or_default();
    let plans = SubscriptionPlan::query()
        .order_by(SubscriptionPlan::product_id.asc())
        .order_by(SubscriptionPlan::position.asc())
        .get()
        .await
        .unwrap_or_default();
    let rows = Subscription::query()
        .order_by(Subscription::created_at.desc())
        .limit(200)
        .get()
        .await
        .unwrap_or_default();
    let mut subscriptions = Vec::new();
    for subscription in rows {
        let product_name = Product::find(subscription.product_id)
            .await
            .ok()
            .flatten()
            .map(|product| product.name)
            .unwrap_or_default();
        let plan_name = SubscriptionPlan::find(subscription.plan_id)
            .await
            .ok()
            .flatten()
            .map(|plan| plan.name);
        subscriptions.push(serde_json::json!({
            "id": subscription.id,
            "product_name": product_name,
            "plan_name": plan_name,
            "customer_name": subscription.customer_name,
            "customer_email": subscription.customer_email,
            "status": subscription.status,
            "quantity": subscription.quantity,
            "unit_price_cents": subscription.unit_price_cents,
            "currency": subscription.currency,
            "payment_method_code": subscription.payment_method_code,
            "next_billing_at": subscription.next_billing_at,
            "failed_attempts": subscription.failed_attempts,
            "skip_next": subscription.skip_next,
            "last_order_id": subscription.last_order_id,
        }));
    }
    Ok(inertia::render(
        "Admin/Extensions/Subscriptions",
        props! {
            tab => tab,
            products => products.iter().map(|p| serde_json::json!({"id": p.id, "name": p.name})).collect::<Vec<_>>(),
            plans,
            subscriptions,
            intervals => SUBSCRIPTION_INTERVALS,
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct PlanForm {
    pub product_id: i64,
    pub name: String,
    #[serde(default = "month")]
    pub interval_unit: String,
    #[serde(default = "one")]
    pub interval_count: i64,
    #[serde(default)]
    pub trial_days: i64,
    #[serde(default)]
    pub discount_percent: i64,
}

fn month() -> String {
    "month".to_string()
}

pub async fn plans_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<PlanForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let request = input.request();
    if input.name.trim().is_empty() || !SUBSCRIPTION_INTERVALS.contains(&input.interval_unit.as_str()) {
        flash(request, "Give the plan a name and a valid interval.");
        return Ok(Redirect::to("/admin/subscriptions?tab=plans"));
    }
    let _ = create!(SubscriptionPlan {
        product_id: input.product_id,
        name: input.name.trim().to_string(),
        interval_unit: input.interval_unit.clone(),
        interval_count: input.interval_count.max(1),
        trial_days: input.trial_days.max(0),
        discount_basis_points: (input.discount_percent.clamp(0, 100)) * 100,
        is_active: true,
        position: 0_i64,
    })
    .await?;
    flash(request, "Subscription plan added.");
    Ok(Redirect::to("/admin/subscriptions?tab=plans"))
}

pub async fn plans_destroy(
    Authenticated(user): Authenticated<User>,
    plan: SubscriptionPlan,
    request: Request,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    // Deactivate rather than delete: live subscriptions reference the plan.
    let mut plan = plan;
    update!(plan { is_active: false }).await?;
    flash(&request, "Plan deactivated.");
    Ok(Redirect::to("/admin/subscriptions?tab=plans"))
}

#[laravel::input]
#[validate(anyone)]
pub struct SubscriptionStatusForm {
    pub status: String,
}

pub async fn subscriptions_update(
    Authenticated(user): Authenticated<User>,
    subscription: Subscription,
    input: ValidRequest<SubscriptionStatusForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    if crate::models::SUBSCRIPTION_STATUSES.contains(&input.status.as_str()) {
        let mut subscription = subscription;
        update!(subscription {
            status: input.status.clone()
        })
        .await?;
    }
    flash(input.request(), "Subscription updated.");
    Ok(Redirect::to("/admin/subscriptions?tab=subscribers"))
}

// --------------------------------------------------------------- gift cards

pub async fn gift_cards_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    guard(&user).await?;
    let cards = GiftCard::query()
        .order_by(GiftCard::created_at.desc())
        .limit(200)
        .get()
        .await
        .unwrap_or_default();
    Ok(inertia::render(
        "Admin/Extensions/GiftCards",
        props! { giftCards => cards },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct GiftCardIssueForm {
    pub amount_cents: i64,
    #[serde(default)]
    pub recipient_email: Option<String>,
    #[serde(default)]
    pub recipient_name: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
}

pub async fn gift_cards_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<GiftCardIssueForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let request = input.request();
    if !(100..=100_000).contains(&input.amount_cents) {
        flash(request, "Amount must be between 1.00 and 1,000.00.");
        return Ok(Redirect::to("/admin/gift-cards"));
    }
    let card = crate::extensions::issue_gift_card(crate::extensions::NewGiftCard {
        amount_cents: input.amount_cents,
        currency: "USD".to_string(),
        purchaser_user_id: None,
        recipient_email: input.recipient_email.clone().filter(|email| email.contains('@')),
        recipient_name: input.recipient_name.clone(),
        message: input.message.clone(),
        deliver_at: None,
        expires_at: Some(crate::extensions::add_interval(laravel::now().timestamp(), "year", 1)),
        order_id: None,
        order_item_id: None,
        created_by_admin: true,
        code: None,
    })
    .await?;
    let _ = crate::extensions::deliver_due_gift_cards().await;
    flash(request, &format!("Gift card {} issued.", card.code));
    Ok(Redirect::to("/admin/gift-cards"))
}

#[laravel::input]
#[validate(anyone)]
pub struct GiftCardAdjustForm {
    pub action: String,
    #[serde(default)]
    pub amount_cents: i64,
    #[serde(default)]
    pub note: Option<String>,
}

pub async fn gift_cards_update(
    Authenticated(user): Authenticated<User>,
    card: GiftCard,
    input: ValidRequest<GiftCardAdjustForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let mut card = card;
    match input.action.as_str() {
        "adjust" => {
            crate::extensions::adjust_gift_card(&mut card, input.amount_cents, input.note.clone()).await?;
            flash(input.request(), "Gift card balance adjusted.");
        }
        "void" => {
            crate::extensions::void_gift_card(&mut card).await?;
            flash(input.request(), "Gift card voided.");
        }
        _ => flash(input.request(), "Unknown action."),
    }
    Ok(Redirect::to("/admin/gift-cards"))
}

// ------------------------------------------------- Phase 6b: loyalty admin

pub async fn loyalty_index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<TabQuery>,
) -> laravel::Result<Page> {
    guard(&user).await?;
    let tab = tab_or(&query, &["balances", "settings"], "balances");
    let settings = crate::b2b::loyalty_settings().await;
    let groups = crate::models::CustomerGroup::query()
        .order_by(crate::models::CustomerGroup::position.asc())
        .get()
        .await
        .unwrap_or_default();
    let accounts = crate::models::LoyaltyAccount::query()
        .order_by(crate::models::LoyaltyAccount::points_balance.desc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    let mut account_rows = Vec::new();
    for account in accounts {
        let owner = User::find(account.user_id).await.ok().flatten();
        account_rows.push(serde_json::json!({
            "id": account.id,
            "user_id": account.user_id,
            "name": owner.as_ref().map(|u| u.name.clone()),
            "email": owner.as_ref().map(|u| u.email.clone()),
            "points_balance": account.points_balance,
            "lifetime_earned": account.lifetime_earned,
            "lifetime_redeemed": account.lifetime_redeemed,
        }));
    }
    let transactions = crate::models::LoyaltyTransaction::query()
        .order_by(crate::models::LoyaltyTransaction::id.desc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    Ok(inertia::render(
        "Admin/Extensions/Loyalty",
        props! {
            tab => tab,
            settings => serde_json::json!({
                "enabled": settings.enabled,
                "earn_points_per_100_cents": settings.earn_points_per_100_cents,
                "point_value_cents": settings.point_value_cents,
                "min_redeem_points": settings.min_redeem_points,
                "max_redeem_percent": settings.max_redeem_percent,
                "expiry_days": settings.expiry_days,
            }),
            groups => groups.iter().map(|group| serde_json::json!({
                "id": group.id,
                "name": group.name,
                "code": group.code,
                "loyalty_multiplier_bp": group.loyalty_multiplier_bp,
            })).collect::<Vec<_>>(),
            accounts => account_rows,
            transactions => transactions.iter().map(|row| serde_json::json!({
                "id": row.id,
                "user_id": row.user_id,
                "kind": row.kind,
                "points": row.points,
                "balance_after": row.balance_after,
                "order_id": row.order_id,
                "note": row.note,
                "created_at": row.created_at,
            })).collect::<Vec<_>>(),
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct LoyaltySettingsForm {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "one")]
    pub earn_points_per_100_cents: i64,
    #[serde(default = "one")]
    pub point_value_cents: i64,
    #[serde(default)]
    pub min_redeem_points: i64,
    #[serde(default)]
    pub max_redeem_percent: i64,
    #[serde(default)]
    pub expiry_days: i64,
}

pub async fn loyalty_settings_update(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<LoyaltySettingsForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    use crate::models::StoreSetting;
    StoreSetting::set("loyalty_enabled", if input.enabled { "1" } else { "0" }).await?;
    StoreSetting::set(
        "loyalty_earn_points_per_100_cents",
        &input.earn_points_per_100_cents.max(0).to_string(),
    )
    .await?;
    StoreSetting::set("loyalty_point_value_cents", &input.point_value_cents.max(1).to_string()).await?;
    StoreSetting::set("loyalty_min_redeem_points", &input.min_redeem_points.max(0).to_string()).await?;
    StoreSetting::set(
        "loyalty_max_redeem_percent",
        &input.max_redeem_percent.clamp(0, 100).to_string(),
    )
    .await?;
    StoreSetting::set("loyalty_expiry_days", &input.expiry_days.max(0).to_string()).await?;
    flash(input.request(), "Loyalty settings saved.");
    Ok(Redirect::to("/admin/loyalty?tab=settings"))
}

#[laravel::input]
#[validate(anyone)]
pub struct LoyaltyAdjustForm {
    pub email: String,
    pub points: i64,
    #[serde(default)]
    pub note: Option<String>,
}

pub async fn loyalty_adjust(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<LoyaltyAdjustForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let request = input.request();
    let email = input.email.trim().to_lowercase();
    let Some(customer) = User::query().filter(User::email.eq(email)).first().await? else {
        flash(request, "No customer with that email.");
        return Ok(Redirect::to("/admin/loyalty?tab=balances"));
    };
    if input.points == 0 {
        flash(request, "Enter a non-zero points adjustment.");
        return Ok(Redirect::to("/admin/loyalty?tab=balances"));
    }
    let applied = crate::b2b::adjust_points(
        customer.id,
        input.points,
        input
            .note
            .clone()
            .filter(|note| !note.trim().is_empty())
            .or_else(|| Some("Admin adjustment".to_string())),
    )
    .await?;
    flash(
        request,
        &format!(
            "Adjusted {} by {:+} points (balance {}).",
            customer.email,
            applied,
            crate::b2b::points_balance(customer.id).await
        ),
    );
    Ok(Redirect::to("/admin/loyalty?tab=balances"))
}

#[laravel::input]
#[validate(anyone)]
pub struct LoyaltyMultiplierForm {
    pub multiplier_percent: i64,
}

pub async fn loyalty_group_update(
    Authenticated(user): Authenticated<User>,
    group: crate::models::CustomerGroup,
    input: ValidRequest<LoyaltyMultiplierForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let mut group = group;
    let bp = input.multiplier_percent.clamp(0, 1000) * 100;
    update!(group {
        loyalty_multiplier_bp: bp
    })
    .await?;
    flash(input.request(), "Group earn multiplier saved.");
    Ok(Redirect::to("/admin/loyalty?tab=settings"))
}

// ------------------------------------------------ Phase 6b: companies admin

async fn company_admin_json(company: &crate::models::Company) -> serde_json::Value {
    let members = crate::b2b::company_members(company.id).await;
    serde_json::json!({
        "id": company.id,
        "name": company.name,
        "code": company.code,
        "tax_id": company.tax_id,
        "email": company.email,
        "phone": company.phone,
        "billing_address": company.billing_address,
        "shipping_address": company.shipping_address,
        "credit_limit_cents": company.credit_limit_cents,
        "credit_outstanding_cents": crate::b2b::credit_outstanding_cents(company.id).await,
        "credit_available_cents": crate::b2b::credit_available_cents(company).await,
        "payment_terms_days": company.payment_terms_days,
        "approval_threshold_cents": company.approval_threshold_cents,
        "customer_group_id": company.customer_group_id,
        "is_active": company.is_active,
        "members": members.iter().map(|(member, member_user)| serde_json::json!({
            "id": member.id,
            "user_id": member.user_id,
            "name": member_user.as_ref().map(|u| u.name.clone()),
            "email": member_user.as_ref().map(|u| u.email.clone()),
            "role": member.role,
            "is_active": member.is_active,
        })).collect::<Vec<_>>(),
    })
}

pub async fn companies_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    companies_page(user, None).await
}

pub async fn companies_show(
    Authenticated(user): Authenticated<User>,
    company: crate::models::Company,
) -> laravel::Result<Page> {
    companies_page(user, Some(company)).await
}

/// List (no selection) and detail (one company, with its orders)
/// share the guard and queries; the page renders one or the other.
async fn companies_page(user: User, selected: Option<crate::models::Company>) -> laravel::Result<Page> {
    guard(&user).await?;
    let rows = crate::models::Company::query()
        .order_by(crate::models::Company::name.asc())
        .limit(200)
        .get()
        .await
        .unwrap_or_default();
    let mut companies = Vec::new();
    for company in &rows {
        companies.push(company_admin_json(company).await);
    }
    let groups = crate::models::CustomerGroup::query()
        .order_by(crate::models::CustomerGroup::position.asc())
        .get()
        .await
        .unwrap_or_default();
    let overdue = crate::models::Order::query()
        .filter(crate::models::Order::payment_method_code.eq(Some("company_credit".to_string())))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(crate::b2b::is_overdue)
        .map(|order| {
            serde_json::json!({
                "id": order.id,
                "number": order.number,
                "company_name": order.company_name,
                "total_cents": order.total_cents,
                "currency": order.currency,
                "payment_due_at": order.payment_due_at,
                "purchase_order_number": order.purchase_order_number,
            })
        })
        .collect::<Vec<_>>();
    let company_orders = match &selected {
        Some(company) => crate::models::Order::query()
            .filter(crate::models::Order::company_id.eq(Some(company.id)))
            .order_by(crate::models::Order::id.desc())
            .limit(50)
            .get()
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|order| {
                serde_json::json!({
                    "id": order.id,
                    "number": order.number,
                    "status": order.status,
                    "payment_status": order.payment_status,
                    "total_cents": order.total_cents,
                    "currency": order.currency,
                    "payment_due_at": order.payment_due_at,
                    "purchase_order_number": order.purchase_order_number,
                    "created_at": order.created_at,
                })
            })
            .collect::<Vec<_>>(),
        None => Vec::new(),
    };
    Ok(inertia::render(
        "Admin/Extensions/Companies",
        props! {
            selectedCompanyId => selected.as_ref().map(|company| company.id),
            companyOrders => company_orders,
            companies => companies,
            groups => groups.iter().map(|group| serde_json::json!({
                "id": group.id, "name": group.name, "code": group.code,
            })).collect::<Vec<_>>(),
            overdueOrders => overdue,
            roles => crate::models::COMPANY_ROLES,
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct CompanyAdminForm {
    pub name: String,
    #[serde(default)]
    pub tax_id: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub billing_address: Option<String>,
    #[serde(default)]
    pub shipping_address: Option<String>,
    #[serde(default)]
    pub credit_limit_cents: i64,
    #[serde(default = "thirty")]
    pub payment_terms_days: i64,
    #[serde(default)]
    pub approval_threshold_cents: Option<i64>,
    #[serde(default)]
    pub customer_group_id: Option<i64>,
    #[serde(default = "yes")]
    pub is_active: bool,
}

fn thirty() -> i64 {
    30
}

fn yes() -> bool {
    true
}

fn clean_admin(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

pub async fn companies_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<CompanyAdminForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    if input.name.trim().is_empty() {
        flash(input.request(), "Give the company a name.");
        return Ok(Redirect::to("/admin/companies"));
    }
    let code = format!(
        "CO-{}",
        laravel::str::random(8)
            .to_uppercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
    );
    let company = create!(crate::models::Company {
        name: input.name.trim().to_string(),
        code,
        tax_id: clean_admin(&input.tax_id),
        email: clean_admin(&input.email),
        phone: clean_admin(&input.phone),
        billing_address: clean_admin(&input.billing_address),
        shipping_address: clean_admin(&input.shipping_address),
        credit_limit_cents: input.credit_limit_cents.max(0),
        payment_terms_days: input.payment_terms_days.clamp(0, 365),
        approval_threshold_cents: input.approval_threshold_cents.filter(|value| *value > 0),
        customer_group_id: input.customer_group_id,
        is_active: input.is_active,
    })
    .await?;
    flash(input.request(), "Company created.");
    Ok(Redirect::to(format!("/admin/companies/{}", company.id)))
}

pub async fn companies_update(
    Authenticated(user): Authenticated<User>,
    company: crate::models::Company,
    input: ValidRequest<CompanyAdminForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let mut company = company;
    update!(company {
        name: input.name.trim().to_string(),
        tax_id: clean_admin(&input.tax_id),
        email: clean_admin(&input.email),
        phone: clean_admin(&input.phone),
        billing_address: clean_admin(&input.billing_address),
        shipping_address: clean_admin(&input.shipping_address),
        credit_limit_cents: input.credit_limit_cents.max(0),
        payment_terms_days: input.payment_terms_days.clamp(0, 365),
        approval_threshold_cents: input.approval_threshold_cents.filter(|value| *value > 0),
        customer_group_id: input.customer_group_id,
        is_active: input.is_active,
    })
    .await?;
    flash(input.request(), "Company saved.");
    Ok(Redirect::to(format!("/admin/companies/{}", company.id)))
}

#[laravel::input]
#[validate(anyone)]
pub struct CompanyMemberAdminForm {
    pub email: String,
    #[serde(default = "buyer")]
    pub role: String,
}

fn buyer() -> String {
    "buyer".to_string()
}

pub async fn company_members_store(
    Authenticated(user): Authenticated<User>,
    company: crate::models::Company,
    input: ValidRequest<CompanyMemberAdminForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let request = input.request();
    if !crate::models::COMPANY_ROLES.contains(&input.role.as_str()) {
        flash(request, "Choose a valid role.");
        return Ok(Redirect::to(format!("/admin/companies/{}", company.id)));
    }
    let email = input.email.trim().to_lowercase();
    let Some(member_user) = User::query().filter(User::email.eq(email)).first().await? else {
        flash(request, "No account with that email yet.");
        return Ok(Redirect::to(format!("/admin/companies/{}", company.id)));
    };
    if crate::b2b::company_for_user(member_user.id).await.is_some() {
        flash(request, "That person already belongs to a company.");
        return Ok(Redirect::to(format!("/admin/companies/{}", company.id)));
    }
    let _ = create!(crate::models::CompanyMember {
        company_id: company.id,
        user_id: member_user.id,
        role: input.role.clone(),
        is_active: true,
    })
    .await?;
    flash(request, "Member added.");
    Ok(Redirect::to(format!("/admin/companies/{}", company.id)))
}

#[laravel::input]
#[validate(anyone)]
pub struct CompanyMemberAdminAction {
    pub action: String,
    #[serde(default)]
    pub role: Option<String>,
}

pub async fn company_members_update(
    Authenticated(user): Authenticated<User>,
    member: crate::models::CompanyMember,
    input: ValidRequest<CompanyMemberAdminAction>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let company_id = member.company_id;
    let mut member = member;
    match input.action.as_str() {
        "role" => {
            let role = input.role.clone().unwrap_or_default();
            if crate::models::COMPANY_ROLES.contains(&role.as_str()) {
                update!(member { role }).await?;
            }
        }
        "remove" => {
            member.delete().await?;
        }
        "toggle" => {
            let next = !member.is_active;
            update!(member { is_active: next }).await?;
        }
        _ => {}
    }
    flash(input.request(), "Member updated.");
    Ok(Redirect::to(format!("/admin/companies/{}", company_id)))
}

// --------------------------------------------------- Phase 6b: quotes admin

pub async fn quotes_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    guard(&user).await?;
    let rows = crate::models::Quote::query()
        .order_by(crate::models::Quote::id.desc())
        .limit(200)
        .get()
        .await
        .unwrap_or_default();
    let mut quotes = Vec::new();
    for quote in rows {
        let items = crate::b2b::quote_items(quote.id).await;
        let company_name = match quote.company_id {
            Some(company_id) => crate::models::Company::find(company_id)
                .await
                .ok()
                .flatten()
                .map(|company| company.name),
            None => None,
        };
        quotes.push(serde_json::json!({
            "id": quote.id,
            "number": quote.number,
            "company_name": company_name,
            "customer_name": quote.customer_name,
            "customer_email": quote.customer_email,
            "status": if quote.is_expired() && quote.status == "quoted" { "expired" } else { quote.status.as_str() },
            "message": quote.message,
            "admin_note": quote.admin_note,
            "currency": quote.currency,
            "subtotal_cents": quote.subtotal_cents,
            "discount_cents": quote.discount_cents,
            "shipping_cents": quote.shipping_cents,
            "tax_cents": quote.tax_cents,
            "total_cents": quote.total_cents,
            "valid_until": quote.valid_until,
            "order_id": quote.order_id,
            "created_at": quote.created_at,
            "items": items.iter().map(|item| serde_json::json!({
                "id": item.id,
                "name": item.name,
                "sku": item.sku,
                "quantity": item.quantity,
                "requested_unit_price_cents": item.requested_unit_price_cents,
                "unit_price_cents": item.unit_price_cents,
                "line_total_cents": item.line_total_cents,
            })).collect::<Vec<_>>(),
        }));
    }
    Ok(inertia::render("Admin/Extensions/Quotes", props! { quotes => quotes }))
}

#[laravel::input]
#[validate(anyone)]
pub struct QuoteRespondForm {
    pub action: String,
    #[serde(default)]
    pub item_ids: Vec<i64>,
    #[serde(default)]
    pub unit_prices_cents: Vec<i64>,
    #[serde(default)]
    pub discount_cents: i64,
    #[serde(default)]
    pub shipping_cents: i64,
    #[serde(default)]
    pub tax_cents: i64,
    #[serde(default = "fourteen")]
    pub valid_days: i64,
    #[serde(default)]
    pub admin_note: Option<String>,
}

fn fourteen() -> i64 {
    14
}

pub async fn quotes_respond(
    Authenticated(user): Authenticated<User>,
    quote: crate::models::Quote,
    input: ValidRequest<QuoteRespondForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let request = input.request();
    if !matches!(quote.status.as_str(), "requested" | "quoted") {
        flash(request, "That quote can no longer be changed.");
        return Ok(Redirect::to("/admin/quotes"));
    }
    let mut quote = quote;
    if input.action == "reject" {
        update!(quote {
            status: "rejected".to_string(),
            admin_note: clean_admin(&input.admin_note),
            responded_by: Some(user.id),
            responded_at: Some(laravel::now().timestamp()),
        })
        .await?;
        let _ = crate::mail::send_extension_email(
            &quote.customer_email,
            &quote.customer_name,
            &format!("Quote {} update", quote.number),
            "We could not quote this request",
            "Sorry — we cannot offer a quote for this request right now.",
            quote.admin_note.as_deref().unwrap_or(""),
            "/account/business?tab=quotes",
        )
        .await;
        flash(request, "Quote rejected.");
        return Ok(Redirect::to("/admin/quotes"));
    }

    let items = crate::b2b::quote_items(quote.id).await;
    let mut subtotal = 0_i64;
    for mut item in items {
        let price = input
            .item_ids
            .iter()
            .position(|id| *id == item.id)
            .and_then(|index| input.unit_prices_cents.get(index).copied())
            .unwrap_or(item.requested_unit_price_cents)
            .max(0);
        let line_total = price * item.quantity;
        subtotal += line_total;
        update!(item {
            unit_price_cents: Some(price),
            line_total_cents: line_total,
        })
        .await?;
    }
    let discount = input.discount_cents.clamp(0, subtotal);
    let shipping = input.shipping_cents.max(0);
    let tax = input.tax_cents.max(0);
    let total = (subtotal - discount + shipping + tax).max(0);
    let valid_until = crate::b2b::days_from_now(input.valid_days.clamp(1, 365));
    update!(quote {
        status: "quoted".to_string(),
        subtotal_cents: subtotal,
        discount_cents: discount,
        shipping_cents: shipping,
        tax_cents: tax,
        total_cents: total,
        valid_until: Some(valid_until),
        admin_note: clean_admin(&input.admin_note),
        responded_by: Some(user.id),
        responded_at: Some(laravel::now().timestamp()),
    })
    .await?;
    let _ = crate::mail::send_extension_email(
        &quote.customer_email,
        &quote.customer_name,
        &format!("Your quote {} is ready", quote.number),
        "Your quote is ready",
        &format!(
            "We priced your request at {} {:.2}. Accept it from your account before it expires.",
            quote.currency,
            total as f64 / 100.0
        ),
        quote.admin_note.as_deref().unwrap_or(""),
        "/account/business?tab=quotes",
    )
    .await;
    flash(request, "Quote sent to the customer.");
    Ok(Redirect::to("/admin/quotes"))
}

// ---------------------------------------------- Phase 6b: tier pricing admin

pub async fn tiers_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    guard(&user).await?;
    let products = Product::query()
        .filter(Product::is_active.eq(true))
        .order_by(Product::name.asc())
        .limit(200)
        .get()
        .await
        .unwrap_or_default();
    let tiers = crate::models::TierPrice::query()
        .order_by(crate::models::TierPrice::product_id.asc())
        .order_by(crate::models::TierPrice::min_quantity.asc())
        .get()
        .await
        .unwrap_or_default();
    let groups = crate::models::CustomerGroup::query().get().await.unwrap_or_default();
    let companies = crate::models::Company::query().get().await.unwrap_or_default();
    Ok(inertia::render(
        "Admin/Extensions/TierPrices",
        props! {
            products => products.iter().map(|p| serde_json::json!({
                "id": p.id, "name": p.name, "price_cents": p.price_cents,
            })).collect::<Vec<_>>(),
            tiers => tiers.iter().map(|tier| serde_json::json!({
                "id": tier.id,
                "product_id": tier.product_id,
                "product_name": products.iter().find(|p| p.id == tier.product_id).map(|p| p.name.clone()),
                "customer_group_id": tier.customer_group_id,
                "group_name": tier.customer_group_id.and_then(|id| groups.iter().find(|g| g.id == id).map(|g| g.name.clone())),
                "company_id": tier.company_id,
                "company_name": tier.company_id.and_then(|id| companies.iter().find(|c| c.id == id).map(|c| c.name.clone())),
                "min_quantity": tier.min_quantity,
                "price_cents": tier.price_cents,
                "percent_basis_points": tier.percent_basis_points,
                "is_active": tier.is_active,
            })).collect::<Vec<_>>(),
            groups => groups.iter().map(|g| serde_json::json!({ "id": g.id, "name": g.name })).collect::<Vec<_>>(),
            companies => companies.iter().map(|c| serde_json::json!({ "id": c.id, "name": c.name })).collect::<Vec<_>>(),
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct TierPriceForm {
    pub product_id: i64,
    #[serde(default = "one")]
    pub min_quantity: i64,
    #[serde(default)]
    pub price_cents: Option<i64>,
    #[serde(default)]
    pub percent_off: Option<i64>,
    #[serde(default)]
    pub customer_group_id: Option<i64>,
    #[serde(default)]
    pub company_id: Option<i64>,
}

pub async fn tiers_store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<TierPriceForm>,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    let request = input.request();
    if input.price_cents.is_none() && input.percent_off.is_none() {
        flash(request, "Give the tier a fixed price or a percent off.");
        return Ok(Redirect::to("/admin/promotions?tab=tier-prices"));
    }
    let _ = create!(crate::models::TierPrice {
        product_id: input.product_id,
        customer_group_id: input.customer_group_id,
        company_id: input.company_id,
        min_quantity: input.min_quantity.max(1),
        price_cents: input.price_cents.map(|price| price.max(0)),
        percent_basis_points: input.percent_off.map(|percent| percent.clamp(0, 100) * 100),
        is_active: true,
    })
    .await?;
    flash(request, "Tier price added.");
    Ok(Redirect::to("/admin/promotions?tab=tier-prices"))
}

pub async fn tiers_destroy(
    Authenticated(user): Authenticated<User>,
    tier: crate::models::TierPrice,
    request: Request,
) -> laravel::Result<Redirect> {
    guard(&user).await?;
    tier.delete().await?;
    flash(&request, "Tier price removed.");
    Ok(Redirect::to("/admin/promotions?tab=tier-prices"))
}
