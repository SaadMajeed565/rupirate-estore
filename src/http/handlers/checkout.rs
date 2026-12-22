use laravel::auth::Auth;
use laravel::http::{Response, StatusCode, client};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::url;
use laravel::validation::{ValidRequest, invalid};
use rupirate::cashier::{BillingProvider, CashierConfig};

use crate::checkout_methods::{self, CartMeasure, Destination, ShippingQuote};
use crate::http::handlers::cart;
use crate::inventory::{self, Pool};
use crate::models::PaymentMethod;
use crate::models::{
    Address, CartItem, Coupon, Order, OrderItem, Product, ProductComponent, ProductVariant, StoreSetting, User,
};
use crate::orders::{release_order_reservation, restore_cart_from_order};
use crate::pricing;
use crate::store_context;

#[laravel::input]
#[validate(anyone)]
pub struct CheckoutForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(max_length(40))]
    pub phone: Option<String>,
    #[serde(default)]
    pub use_saved_address: bool,
    pub address_id: Option<i64>,
    #[validate(max_length(255))]
    pub line1: Option<String>,
    #[validate(max_length(255))]
    pub line2: Option<String>,
    #[validate(max_length(120))]
    pub city: Option<String>,
    #[validate(max_length(120))]
    pub state: Option<String>,
    #[validate(max_length(30))]
    pub postal_code: Option<String>,
    #[validate(max_length(80))]
    pub country: Option<String>,
    #[serde(default)]
    pub save_address: bool,
    #[validate(max_length(40))]
    pub payment_method: Option<String>,
    #[validate(max_length(100))]
    pub shipping_method: Option<String>,
    #[validate(max_length(64))]
    pub gift_card_code: Option<String>,
    #[serde(default)]
    pub loyalty_points: i64,
    #[validate(max_length(80))]
    pub purchase_order_number: Option<String>,
}

#[laravel::query]
pub struct ShippingRatesQuery {
    #[validate(max_length(80))]
    pub country: Option<String>,
    #[validate(max_length(120))]
    pub state: Option<String>,
    #[validate(max_length(30))]
    pub postal_code: Option<String>,
}

#[laravel::query]
pub struct ThanksQuery {
    pub order: Option<String>,
    pub session_id: Option<String>,
}

#[laravel::query]
pub struct CancelQuery {
    pub order: Option<String>,
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

async fn default_address(user_id: i64) -> Option<Address> {
    Address::query()
        .filter(Address::user_id.eq(user_id))
        .order_by(Address::is_default_shipping.desc())
        .order_by(Address::id.asc())
        .first()
        .await
        .ok()
        .flatten()
}

#[allow(clippy::too_many_arguments)]
async fn save_default_address(
    user_id: i64,
    name: &str,
    phone: Option<String>,
    line1: &str,
    line2: Option<String>,
    city: &str,
    state: Option<String>,
    postal_code: &str,
    country: &str,
) -> laravel::Result<()> {
    if let Some(mut address) = default_address(user_id).await {
        let name = name.to_string();
        let line1 = line1.to_string();
        let city = city.to_string();
        let postal_code = postal_code.to_string();
        let country = country.to_string();
        update!(address {
            name,
            phone,
            line1,
            line2,
            city,
            state,
            postal_code,
            country,
            is_default_shipping: true,
            is_default_billing: true
        })
        .await?;
    } else {
        let name = name.to_string();
        let line1 = line1.to_string();
        let city = city.to_string();
        let postal_code = postal_code.to_string();
        let country = country.to_string();
        let _ = create!(Address {
            user_id,
            name,
            phone,
            line1,
            line2,
            city,
            state,
            postal_code,
            country,
            is_default_shipping: true,
            is_default_billing: true,
        })
        .await?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn format_shipping_address(
    name: &str,
    phone: &Option<String>,
    line1: &str,
    line2: &Option<String>,
    city: &str,
    state: &Option<String>,
    postal_code: &str,
    country: &str,
) -> String {
    let mut out = String::new();
    out.push_str(name);
    out.push('\n');
    out.push_str(line1);
    if let Some(line2) = line2 {
        out.push_str(", ");
        out.push_str(line2);
    }
    out.push('\n');
    out.push_str(city);
    if let Some(state) = state {
        out.push_str(", ");
        out.push_str(state);
    }
    out.push(' ');
    out.push_str(postal_code);
    out.push('\n');
    out.push_str(country);
    if let Some(phone) = phone {
        out.push_str("\nPhone: ");
        out.push_str(phone);
    }
    out
}

fn simple_redirect(target: &str) -> Response {
    Response::new(Redirect::to(target))
}

fn flash_redirect(target: &str, message: &str) -> Response {
    Response::new(Redirect::to(target).with("status", message))
}

fn go_to_thanks(order: &Order) -> Response {
    simple_redirect(&format!("/checkout/thanks?order={}", order.number))
}

async fn send_confirmation_once(order_id: i64) {
    if let Err(error) = crate::mail::send_order_confirmation(order_id).await {
        tracing::error!(order_id, %error, "Failed to send order confirmation email");
        laravel::report(error);
    }
}

async fn stripe_secret() -> Option<String> {
    let config = laravel::config();
    let billing = config.section::<CashierConfig>();
    StoreSetting::stripe_secret_key().await.or_else(|| {
        let key = billing.secret_key.trim().to_string();
        (!key.is_empty()).then_some(key)
    })
}

async fn stripe_available() -> bool {
    let config = laravel::config();
    let billing = config.section::<CashierConfig>();
    stripe_secret().await.is_some() && billing.billing_provider().ok() == Some(BillingProvider::Stripe)
}

/// Registry methods a customer can actually pay with right now. Stripe
/// additionally needs cashier configured with a secret; Paddle rows exist
/// in the registry but cashier's Paddle checkout needs pre-created catalog
/// prices (no ad-hoc cart amounts), so it is not offered for cart orders.
pub async fn available_payment_methods(user: Option<&User>) -> Vec<PaymentMethod> {
    let stripe_ok = stripe_available().await;
    // Company credit is only offered to members of a company with a
    // credit limit (Phase 6b).
    let credit_ok = match user {
        Some(user) => crate::b2b::company_for_user(user.id)
            .await
            .is_some_and(|context| context.company.credit_enabled()),
        None => false,
    };
    checkout_methods::enabled_payment_methods()
        .await
        .into_iter()
        .filter(|method| match method.kind.as_str() {
            "stripe" => stripe_ok,
            "paddle" => false,
            "company_credit" => credit_ok,
            _ => true,
        })
        .collect()
}

fn payment_method_json(method: &PaymentMethod) -> serde_json::Value {
    serde_json::json!({
        "code": method.code,
        "title": method.title,
        "description": method.description,
        "instructions": method.instructions,
        "kind": method.kind,
    })
}

pub async fn shipping_rates(
    auth: Auth<User>,
    Query(query): Query<ShippingRatesQuery>,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    let user = auth.user().await.ok().flatten();
    let current = cart::current_cart(&request).await?;
    let validated = cart::validated_cart(current.id, user.as_ref()).await?;
    let measure = CartMeasure::from_lines(
        validated
            .lines
            .iter()
            .map(|line| (&line.product, line.item.quantity, line.item.unit_price_cents)),
    );
    let destination = Destination::new(
        query.country.as_deref(),
        query.state.as_deref(),
        query.postal_code.as_deref(),
    );
    let quotes = checkout_methods::shipping_quotes(&measure, &destination).await;
    Ok(Json(serde_json::json!({
        "needs_shipping": measure.needs_shipping,
        "methods": quotes.iter().map(ShippingQuote::to_json).collect::<Vec<_>>(),
    })))
}

pub async fn show(auth: Auth<User>, request: Request) -> laravel::Result<Page> {
    let user = auth.user().await.ok().flatten();
    let current = cart::current_cart(&request).await?;
    let validated = cart::validated_cart(current.id, user.as_ref()).await?;
    if validated.adjusted
        && let Ok(session) = request.session()
    {
        session.flash(
            "status",
            "Your cart was updated to reflect current availability and prices.",
        );
    }

    let subtotal = validated.subtotal_cents;
    let rule_outcome = cart::rule_outcome(&validated.lines, user.as_ref()).await;
    let rule_discount = rule_outcome.discount_cents;
    let resolved = cart::resolve_coupon(&request, (subtotal - rule_discount).max(0), true).await;
    let discount = resolved.discount_cents;
    let coupon_code = resolved
        .coupon
        .as_ref()
        .map(|coupon| coupon.code.clone())
        .unwrap_or_default();

    let context = store_context::resolve(&request).await;
    let currency = context.currency.code.clone();
    let measure = CartMeasure::from_lines(
        validated
            .lines
            .iter()
            .map(|line| (&line.product, line.item.quantity, line.item.unit_price_cents)),
    );
    let needs_shipping = measure.needs_shipping;
    let (tax, tax_inclusive) = cart::estimate_tax(&validated.lines, rule_discount + discount).await;

    let payload: Vec<serde_json::Value> = validated
        .lines
        .iter()
        .map(|line| {
            let item = &line.item;
            serde_json::json!({
                "id": item.id,
                "name": line.product.name,
                "variant_id": item.variant_id,
                "variant_name": item.variant_name,
                "quantity": item.quantity,
                "unit_price_cents": item.unit_price_cents,
                "line_total_cents": item.unit_price_cents * item.quantity,
            })
        })
        .collect();

    let saved_address = match &user {
        Some(u) => default_address(u.id).await,
        None => None,
    };
    let saved_addresses = match &user {
        Some(u) => Address::query()
            .filter(Address::user_id.eq(u.id))
            .order_by(Address::is_default_shipping.desc())
            .order_by(Address::id.asc())
            .get()
            .await
            .unwrap_or_default(),
        None => Vec::new(),
    };
    let account = user
        .as_ref()
        .map(|u| serde_json::json!({"name": u.name, "email": u.email, "phone": u.phone}));
    let destination = match &saved_address {
        Some(address) => Destination::new(
            Some(address.country.as_str()),
            address.state.as_deref(),
            Some(address.postal_code.as_str()),
        ),
        None => Destination::new(Some(store_context::store_country().await.as_str()), None, None),
    };
    let quotes = checkout_methods::shipping_quotes(&measure, &destination).await;
    let default_shipping = checkout_methods::default_quote(&quotes).cloned();
    let shipping = if rule_outcome.free_shipping {
        0
    } else {
        default_shipping.as_ref().map(|quote| quote.amount_cents).unwrap_or(0)
    };
    let total_before_gift =
        (subtotal - rule_discount - discount + shipping + if tax_inclusive { 0 } else { tax }).max(0);
    let gift_card_code = request
        .session()
        .ok()
        .and_then(|session| session.get::<String>("gift_card_code"))
        .unwrap_or_default();
    let gift_card_cents = if gift_card_code.trim().is_empty() {
        0
    } else {
        match crate::extensions::find_gift_card(&gift_card_code).await {
            Some(card) if card.is_redeemable() => card.balance_cents.min(total_before_gift),
            _ => 0,
        }
    };
    let total = total_before_gift - gift_card_cents;
    let payment_methods = available_payment_methods(user.as_ref()).await;

    // Phase 6b: loyalty balance + company context for the form.
    let loyalty_settings = crate::b2b::loyalty_settings().await;
    let loyalty_balance = match &user {
        Some(user) => crate::b2b::points_balance(user.id).await,
        None => 0,
    };
    let discounted_subtotal = (subtotal - rule_discount - discount).max(0);
    let (max_loyalty_points, max_loyalty_cents) =
        crate::b2b::redeemable(&loyalty_settings, loyalty_balance, loyalty_balance, discounted_subtotal);
    let loyalty = serde_json::json!({
        "enabled": loyalty_settings.enabled && user.is_some(),
        "balance": loyalty_balance,
        "point_value_cents": loyalty_settings.point_value_cents,
        "min_redeem_points": loyalty_settings.min_redeem_points,
        "max_redeem_percent": loyalty_settings.max_redeem_percent,
        "max_points": max_loyalty_points,
        "max_cents": max_loyalty_cents,
        "earn_points_per_100_cents": loyalty_settings.earn_points_per_100_cents,
    });
    let company = match &user {
        Some(user) => match crate::b2b::company_for_user(user.id).await {
            Some(context) => serde_json::json!({
                "id": context.company.id,
                "name": context.company.name,
                "role": context.member.role,
                "credit_limit_cents": context.company.credit_limit_cents,
                "credit_available_cents": crate::b2b::credit_available_cents(&context.company).await,
                "payment_terms_days": context.company.payment_terms_days,
                "approval_threshold_cents": context.company.approval_threshold_cents,
            }),
            None => serde_json::Value::Null,
        },
        None => serde_json::Value::Null,
    };

    Ok(inertia::render(
        "Checkout/Show",
        props! {
            items => payload,
            subtotalCents => subtotal,
            ruleDiscountCents => rule_discount,
            appliedRules => rule_outcome.applied.iter().map(|rule| rule.to_json()).collect::<Vec<_>>(),
            freeShippingRule => rule_outcome.free_shipping,
            shippingCents => shipping,
            discountCents => discount,
            couponCode => coupon_code,
            giftCardCode => gift_card_code,
            giftCardCents => gift_card_cents,
            taxCents => tax,
            taxInclusive => tax_inclusive,
            totalCents => total,
            displaySubtotalCents => context.convert(subtotal),
            displayTaxCents => context.convert(tax),
            displayTotalCents => context.convert(total),
            savedAddress => saved_address,
            savedAddresses => saved_addresses,
            account => account,
            currency,
            needsShipping => needs_shipping,
            shippingMethods => quotes.iter().map(ShippingQuote::to_json).collect::<Vec<_>>(),
            defaultShippingMethod => default_shipping.as_ref().map(|quote| quote.code.clone()),
            paymentMethods => payment_methods.iter().map(payment_method_json).collect::<Vec<_>>(),
            loyalty => loyalty,
            company => company,
        },
    ))
}

struct PlaceOrderInput<'a> {
    cart_id: i64,
    user_id: Option<i64>,
    customer_name: &'a str,
    customer_email: &'a str,
    shipping_address: &'a str,
    currency: &'a str,
    display_currency: &'a str,
    exchange_rate: &'a str,
    channel_id: Option<i64>,
    locale_code: &'a str,
    tax_country: &'a str,
    tax_state: Option<&'a str>,
    tax_postcode: Option<&'a str>,
    shipping: Option<&'a ShippingQuote>,
    payment_method: &'a PaymentMethod,
    coupon_code: &'a str,
    gift_card_code: &'a str,
    loyalty_points: i64,
    purchase_order_number: Option<&'a str>,
    company: Option<&'a crate::models::Company>,
    company_role: Option<&'a str>,
    order_number: &'a str,
    customer_group: Option<&'a crate::models::CustomerGroup>,
}

struct PlacedOrder {
    order: Order,
    items: Vec<OrderItem>,
    coupon_code: Option<String>,
}

enum PlaceOrderOutcome {
    Created(Box<PlacedOrder>),
    NeedsReview(String),
    CouponInvalid(String),
    GiftCardInvalid(String),
    EmptyCart,
}

async fn place_order(input: PlaceOrderInput<'_>) -> laravel::Result<PlaceOrderOutcome> {
    let cart_items = CartItem::query()
        .filter(CartItem::cart_id.eq(input.cart_id))
        .order_by(CartItem::id.desc())
        .get()
        .await?;
    if cart_items.is_empty() {
        return Ok(PlaceOrderOutcome::EmptyCart);
    }

    let pricing = pricing::Pricing {
        group_id: input.customer_group.map(|group| group.id),
        group_rules: pricing::rules_for_group(input.customer_group).await,
        catalog_rules: pricing::catalog_rules().await,
        tier_prices: pricing::tier_prices().await,
        company_id: input.company.map(|company| company.id),
    };
    let mut lines: Vec<(CartItem, Product, Option<ProductVariant>)> = Vec::new();
    // (unit_price, original_unit_price, variant_name) per line, with
    // Phase 6a extension pricing applied.
    let mut line_prices: Vec<(i64, i64, Option<String>)> = Vec::new();
    let mut base_prices: Vec<i64> = Vec::new();
    let mut subtotal: i64 = 0;
    let mut catalog_applied: Vec<crate::marketing::AppliedRule> = Vec::new();
    for item in cart_items {
        let Some(product) = Product::find(item.product_id).await? else {
            return Ok(PlaceOrderOutcome::NeedsReview(
                "Some items in your cart are no longer available. Please review your cart.".to_string(),
            ));
        };
        let variant = cart::resolve_variant(&product, item.variant_id).await?;
        let available_stock = cart::available_stock(&product, variant.as_ref()).await?;
        let variant_unavailable = variant.as_ref().map(|variant| !variant.is_active).unwrap_or(false)
            || (item.variant_id.is_some() && variant.is_none())
            || (product.is_configurable() && variant.is_none());
        if !crate::marketplace::product_sellable(&product).await || variant_unavailable || available_stock <= 0 {
            return Ok(PlaceOrderOutcome::NeedsReview(
                "Some items in your cart are no longer available. Please review your cart.".to_string(),
            ));
        }
        if item.quantity > available_stock {
            return Ok(PlaceOrderOutcome::NeedsReview(
                "Some items in your cart exceed the available stock. Please review your cart.".to_string(),
            ));
        }
        let (base_price, original_price, applied) = pricing.unit_price(&product, variant.as_ref(), item.quantity);
        let (unit_price, variant_name) = if cart::is_extension_line(&item, &product) {
            if item.subscription_plan_id.is_some() && input.user_id.is_none() {
                return Ok(PlaceOrderOutcome::NeedsReview(
                    "Please sign in to start a subscription.".to_string(),
                ));
            }
            match cart::extension_line(&item, &product, base_price).await {
                Some((price, name, available)) if item.quantity <= available => {
                    let name = if product.product_type == "gift_card" {
                        Some(
                            serde_json::json!({
                                "recipient_email": item.gift_recipient_email,
                                "recipient_name": item.gift_recipient_name,
                                "message": item.gift_message,
                                "deliver_date": item.gift_deliver_date,
                            })
                            .to_string(),
                        )
                    } else {
                        name
                    };
                    (price, name)
                }
                _ => {
                    return Ok(PlaceOrderOutcome::NeedsReview(
                        "A booking slot or subscription plan in your cart is no longer available. Please review your cart."
                            .to_string(),
                    ));
                }
            }
        } else {
            (base_price, variant.as_ref().map(|variant| variant.name.clone()))
        };
        subtotal += unit_price * item.quantity;
        catalog_applied.extend(applied);
        base_prices.push(base_price);
        line_prices.push((unit_price, original_price, variant_name));
        lines.push((item, product, variant));
    }

    let rule_lines: Vec<crate::marketing::CartRuleLine<'_>> = lines
        .iter()
        .zip(line_prices.iter())
        .map(
            |((item, product, _), (unit_price, _, _))| crate::marketing::CartRuleLine {
                product,
                quantity: item.quantity,
                unit_price_cents: *unit_price,
            },
        )
        .collect();
    let rule_outcome = crate::marketing::cart_rule_outcome(pricing.group_id, &rule_lines).await;
    let rule_discount = rule_outcome.discount_cents;
    let coupon_base = (subtotal - rule_discount).max(0);

    let mut coupon: Option<Coupon> = None;
    let mut discount: i64 = 0;
    if !input.coupon_code.trim().is_empty() {
        let code = input.coupon_code.trim().to_string();
        let Some(found) = Coupon::query().filter(Coupon::code.eq(code)).first().await? else {
            return Ok(PlaceOrderOutcome::CouponInvalid("Coupon not found.".to_string()));
        };
        if let Some(reason) = found.ineligibility_reason(coupon_base) {
            return Ok(PlaceOrderOutcome::CouponInvalid(reason.to_string()));
        }
        discount = found.discount_cents(coupon_base);
        coupon = Some(found);
    }

    let needs_shipping = lines.iter().any(|(_, product, _)| product.needs_shipping());
    let shipping: i64 = if subtotal == 0 || !needs_shipping || rule_outcome.free_shipping {
        0
    } else {
        input.shipping.map(|quote| quote.amount_cents).unwrap_or(0)
    };
    let tax_inclusive = store_context::tax_inclusive_prices().await;
    // Tax applies after cart-rule + coupon discounts, allocated across
    // lines in proportion to line totals (exact-sum allocation).
    let line_totals: Vec<i64> = lines
        .iter()
        .zip(line_prices.iter())
        .map(|((item, _, _), (unit_price, _, _))| unit_price * item.quantity)
        .collect();
    let discounted_totals = store_context::discounted_line_totals(&line_totals, rule_discount + discount);
    let mut line_taxes: Vec<store_context::LineTax> = Vec::new();
    let mut tax_cents: i64 = 0;
    for ((_, product, _), discounted_total) in lines.iter().zip(discounted_totals) {
        let line_tax = store_context::tax_for_line(
            product,
            discounted_total,
            input.tax_country,
            input.tax_state,
            input.tax_postcode,
            tax_inclusive,
        )
        .await;
        tax_cents += line_tax.tax_cents;
        line_taxes.push(line_tax);
    }
    let mut total = (subtotal - rule_discount - discount + shipping + if tax_inclusive { 0 } else { tax_cents }).max(0);

    // Loyalty redemption stacks after coupon, before the gift card
    // tender. Capped at a percent of the discounted subtotal.
    let loyalty_settings = crate::b2b::loyalty_settings().await;
    let (loyalty_points, loyalty_cents) = if input.loyalty_points > 0 {
        let Some(user_id) = input.user_id else {
            return Ok(PlaceOrderOutcome::NeedsReview(
                "Please sign in to redeem loyalty points.".to_string(),
            ));
        };
        let balance = crate::b2b::points_balance(user_id).await;
        let (points, cents) = crate::b2b::redeemable(&loyalty_settings, balance, input.loyalty_points, coupon_base);
        if points == 0 {
            return Ok(PlaceOrderOutcome::NeedsReview(format!(
                "Those points cannot be redeemed here (balance {balance}, minimum {} points, up to {}% of the order).",
                loyalty_settings.min_redeem_points, loyalty_settings.max_redeem_percent
            )));
        }
        (points, cents.min(total))
    } else {
        (0, 0)
    };
    total = (total - loyalty_cents).max(0);

    // B2B: approval threshold + credit limit checks.
    let needs_approval = input.company.is_some_and(|company| {
        company
            .approval_threshold_cents
            .is_some_and(|threshold| total > threshold)
    }) && input.company_role == Some("buyer");
    let on_credit = input.payment_method.kind == "company_credit";
    if on_credit {
        let Some(company) = input.company else {
            return Ok(PlaceOrderOutcome::NeedsReview(
                "Company credit is only available on a company account.".to_string(),
            ));
        };
        if !company.credit_enabled() {
            return Ok(PlaceOrderOutcome::NeedsReview(
                "Your company does not have a credit limit set.".to_string(),
            ));
        }
        let available = crate::b2b::credit_available_cents(company).await;
        if total > available {
            return Ok(PlaceOrderOutcome::NeedsReview(format!(
                "This order exceeds your available company credit ({:.2} available).",
                available as f64 / 100.0
            )));
        }
    }

    // Gift-card redemption: validated now, debited atomically after the
    // order exists; partial redemption leaves the rest to pay.
    let gift_code = input.gift_card_code.trim().to_uppercase();
    let mut gift_card_cents: i64 = 0;
    if !gift_code.is_empty() && total > 0 {
        match crate::extensions::find_gift_card(&gift_code).await {
            Some(card) if card.is_redeemable() => {
                gift_card_cents = card.balance_cents.min(total);
                total -= gift_card_cents;
            }
            Some(_) => {
                return Ok(PlaceOrderOutcome::GiftCardInvalid(
                    "That gift card has no redeemable balance.".to_string(),
                ));
            }
            None => {
                return Ok(PlaceOrderOutcome::GiftCardInvalid("Gift card not found.".to_string()));
            }
        }
    }
    let is_free = total == 0 && !needs_approval;
    let now: Timestamp = laravel::now().timestamp();

    let order = create!(Order {
        number: input.order_number.to_string(),
        user_id: input.user_id,
        customer_name: input.customer_name.to_string(),
        customer_email: input.customer_email.to_string(),
        status: if needs_approval {
            "pending_approval".to_string()
        } else if is_free || on_credit {
            "processing".to_string()
        } else {
            "pending".to_string()
        },
        payment_status: if is_free {
            "paid".to_string()
        } else {
            "unpaid".to_string()
        },
        currency: input.currency.to_string(),
        subtotal_cents: subtotal,
        shipping_cents: shipping,
        total_cents: total,
        shipping_address: Some(input.shipping_address.to_string()),
        stripe_checkout_session_id: None::<String>,
        stripe_payment_intent_id: None::<String>,
        coupon_code: coupon.as_ref().map(|coupon| coupon.code.clone()),
        gift_card_cents,
        gift_card_code: (gift_card_cents > 0).then(|| gift_code.clone()),
        loyalty_points_redeemed: loyalty_points,
        loyalty_cents,
        loyalty_points_earned: 0_i64,
        company_id: input.company.map(|company| company.id),
        company_name: input.company.map(|company| company.name.clone()),
        purchase_order_number: input
            .purchase_order_number
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        approval_status: if needs_approval {
            "pending".to_string()
        } else {
            "not_required".to_string()
        },
        approved_by: None::<i64>,
        approved_at: None::<Timestamp>,
        payment_terms_days: on_credit.then(|| input.company.map(|company| company.payment_terms_days).unwrap_or(30)),
        payment_due_at: on_credit.then(|| {
            crate::extensions::add_interval(
                laravel::now().timestamp(),
                "day",
                input.company.map(|company| company.payment_terms_days).unwrap_or(30),
            )
        }),
        credit_reminder_sent_at: None::<Timestamp>,
        overdue_reminder_sent_at: None::<Timestamp>,
        quote_id: None::<i64>,
        discount_cents: discount,
        rule_discount_cents: rule_discount,
        tax_cents,
        tax_inclusive,
        display_currency: Some(input.display_currency.to_string()),
        exchange_rate: Some(input.exchange_rate.to_string()),
        display_subtotal_cents: Some(store_context::convert_with_rate(
            subtotal,
            input.currency,
            input.display_currency,
            input.exchange_rate,
        )),
        display_tax_cents: Some(store_context::convert_with_rate(
            tax_cents,
            input.currency,
            input.display_currency,
            input.exchange_rate,
        )),
        display_total_cents: Some(store_context::convert_with_rate(
            total,
            input.currency,
            input.display_currency,
            input.exchange_rate,
        )),
        channel_id: input.channel_id,
        locale_code: Some(input.locale_code.to_string()),
        shipping_method_code: if needs_shipping {
            input.shipping.map(|quote| quote.code.clone())
        } else {
            None
        },
        shipping_method_title: if needs_shipping {
            input.shipping.map(|quote| quote.title.clone())
        } else {
            None
        },
        customer_group_id: input.customer_group.map(|group| group.id),
        customer_group_code: input.customer_group.map(|group| group.code.clone()),
        payment_method_code: Some(input.payment_method.code.clone()),
        payment_method_title: Some(input.payment_method.title.clone()),
        paid_at: if is_free { Some(now) } else { None },
        stock_released: false,
        confirmation_sent_at: None::<Timestamp>,
        notes: None::<String>,
    })
    .await?;

    let mut order_items = Vec::new();
    for (index, (item, product, variant)) in lines.iter().enumerate() {
        let (unit_price_cents, original_unit_price_cents, variant_name) = &line_prices[index];
        let unit_price_cents = *unit_price_cents;
        let original_unit_price_cents = *original_unit_price_cents;
        let line_total_cents = unit_price_cents * item.quantity;
        let order_item = create!(OrderItem {
            order_id: order.id,
            product_id: Some(product.id),
            product_name: product.name.clone(),
            variant_id: variant.as_ref().map(|variant| variant.id),
            variant_name: variant_name.clone(),
            sku: variant
                .as_ref()
                .and_then(|variant| variant.sku.clone())
                .or_else(|| product.sku.clone()),
            quantity: item.quantity,
            unit_price_cents,
            original_unit_price_cents: (original_unit_price_cents != unit_price_cents)
                .then_some(original_unit_price_cents),
            line_total_cents,
            tax_cents: line_taxes[index].tax_cents,
            tax_rate_basis_points: line_taxes[index].percent_basis_points,
        })
        .await?;
        order_items.push(order_item);
    }

    // Snapshot every applied price rule (catalog + cart) on the order.
    for applied in catalog_applied.iter().chain(rule_outcome.applied.iter()) {
        let _ = create!(crate::models::OrderRuleApplication {
            order_id: order.id,
            price_rule_id: Some(applied.rule_id),
            rule_name: applied.name.clone(),
            rule_kind: applied.kind.clone(),
            action_kind: applied.action_kind.clone(),
            discount_cents: applied.discount_cents,
            free_shipping: applied.free_shipping,
        })
        .await;
    }

    // Reserve per-source stock (split by source priority); rollback
    // releases every reservation this order made.
    for (index, (item, product, variant)) in lines.iter().enumerate() {
        // (pool, quantity, allow_backorder) this line must reserve.
        let mut pools: Vec<(Pool, i64, bool)> = Vec::new();
        if let Some(variant) = variant {
            pools.push((
                Pool::variant(product.id, variant.id),
                item.quantity,
                product.allows_backorders(),
            ));
        } else {
            match product.product_type.as_str() {
                "virtual" | "downloadable" | "booking" | "gift_card" => {}
                "bundle" => {
                    let components = ProductComponent::query()
                        .filter(
                            ProductComponent::product_id.eq(product.id)
                                & ProductComponent::kind.eq("bundle".to_string()),
                        )
                        .get()
                        .await?;
                    if components.is_empty() {
                        pools.push((Pool::product(product.id), item.quantity, product.allows_backorders()));
                    }
                    for component in components {
                        let component_allows = Product::find(component.component_product_id)
                            .await?
                            .map(|component_product| component_product.allows_backorders())
                            .unwrap_or(false);
                        pools.push((
                            Pool::product(component.component_product_id),
                            component.quantity * item.quantity,
                            product.allows_backorders() || component_allows,
                        ));
                    }
                }
                _ => pools.push((Pool::product(product.id), item.quantity, product.allows_backorders())),
            }
        }
        for (pool, quantity, allow_backorder) in pools {
            let reserved = inventory::reserve_with_ttl(
                order.id,
                Some(order_items[index].id),
                pool,
                quantity,
                input.channel_id,
                allow_backorder,
                inventory::reservation_ttl_hours(input.payment_method.is_offline()).await,
            )
            .await?;
            if !reserved {
                let _ = inventory::release_order(order.id, "released").await;
                OrderItem::query()
                    .filter(OrderItem::order_id.eq(order.id))
                    .delete()
                    .await?;
                let _ = Order::query().filter(Order::id.eq(order.id)).delete().await;
                return Ok(PlaceOrderOutcome::NeedsReview(
                    "Some items in your cart exceed the available stock. Please review your cart.".to_string(),
                ));
            }
        }
    }

    if let Some(coupon) = &coupon {
        let mut query = Coupon::query().filter(Coupon::id.eq(coupon.id) & Coupon::is_active.eq(true));
        if let Some(limit) = coupon.usage_limit {
            query = query.filter(Coupon::used_count.lt(limit));
        }
        let affected = query.increment(Coupon::used_count, 1).await?;
        if affected != 1 {
            let _ = inventory::release_order(order.id, "released").await;
            OrderItem::query()
                .filter(OrderItem::order_id.eq(order.id))
                .delete()
                .await?;
            let _ = Order::query().filter(Order::id.eq(order.id)).delete().await;
            return Ok(PlaceOrderOutcome::CouponInvalid(
                "This coupon is no longer available.".to_string(),
            ));
        }
    }

    // Phase 6a: reserve booking seats, debit the gift card, and start
    // subscriptions. Any failure rolls the whole order back.
    let extension_lines: Vec<(CartItem, Product, OrderItem)> = lines
        .iter()
        .zip(order_items.iter())
        .map(|((item, product, _), order_item)| (item.clone(), product.clone(), order_item.clone()))
        .collect();
    let bookings_ok = crate::extensions::reserve_bookings_for_order(&order, &extension_lines).await?;
    let loyalty_redeemed = if bookings_ok && loyalty_points > 0 {
        match input.user_id {
            Some(user_id) => crate::b2b::redeem_for_order(user_id, order.id, loyalty_points).await?,
            None => 0,
        }
    } else {
        0
    };
    let gift_redeemed = if bookings_ok && loyalty_redeemed == loyalty_points && gift_card_cents > 0 {
        crate::extensions::redeem_gift_card(&gift_code, order.id, gift_card_cents).await?
    } else {
        0
    };
    if !bookings_ok || loyalty_redeemed != loyalty_points || (gift_card_cents > 0 && gift_redeemed != gift_card_cents) {
        let _ = crate::b2b::reverse_for_cancelled_order(&order).await;
        let _ = crate::extensions::cancel_bookings_for_order(order.id).await;
        let _ = inventory::release_order(order.id, "released").await;
        if let Some(coupon) = &coupon {
            let _ = Coupon::query()
                .filter(Coupon::id.eq(coupon.id) & Coupon::used_count.gt(0))
                .decrement(Coupon::used_count, 1)
                .await;
        }
        OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .delete()
            .await?;
        let _ = Order::query().filter(Order::id.eq(order.id)).delete().await;
        return Ok(PlaceOrderOutcome::NeedsReview(
            if bookings_ok && loyalty_redeemed == loyalty_points {
                "That gift card could not be redeemed. Please review your cart."
            } else if bookings_ok {
                "Those loyalty points could not be redeemed. Please review your cart."
            } else {
                "A booking slot in your cart just filled up. Please choose another slot."
            }
            .to_string(),
        ));
    }
    crate::extensions::create_subscriptions_for_order(&order, &extension_lines, &base_prices).await?;

    CartItem::query()
        .filter(CartItem::cart_id.eq(input.cart_id))
        .delete()
        .await?;

    crate::sales::record_history(
        order.id,
        None,
        "status",
        Some(order.status.clone()),
        Some(order.payment_status.clone()),
        Some(format!("Order {} placed.", order.number)),
        true,
    )
    .await?;

    if is_free {
        inventory::deduct_order(order.id).await?;
        crate::orders::grant_download_entitlements(order.id).await?;
        crate::extensions::confirm_bookings_for_order(order.id).await?;
        crate::extensions::issue_gift_cards_for_order(&order).await?;
        crate::sales::record_payment(&order, None).await?;
        let _ = crate::b2b::earn_for_order(&order).await;
    }
    if on_credit && !needs_approval {
        let _ = crate::sales::ensure_invoice(&order).await;
    }
    if needs_approval {
        crate::b2b::notify_approvers(&order).await;
    }

    crate::operations::notify_admins(
        "new_order",
        &format!("New order {}", order.number),
        &format!(
            "{} placed an order for {} cents.",
            order.customer_email, order.total_cents
        ),
        Some(&format!("/admin/orders/{}", order.id)),
        Some(&format!("new_order:{}", order.id)),
        Some("orders.manage"),
    )
    .await;
    crate::webhooks::dispatch_event("order.created", crate::webhooks::order_payload(&order, &order_items)).await;
    if is_free {
        crate::webhooks::dispatch_event("order.paid", crate::webhooks::order_payload(&order, &order_items)).await;
    }

    Ok(PlaceOrderOutcome::Created(Box::new(PlacedOrder {
        order,
        items: order_items,
        coupon_code: coupon.map(|coupon| coupon.code),
    })))
}

struct StripeSession {
    id: String,
    url: String,
    payment_intent: Option<String>,
}

async fn create_stripe_coupon(secret_key: &str, order: &Order, currency: &str) -> Result<String, String> {
    let params = vec![
        (
            "amount_off".to_string(),
            (order.discount_cents + order.rule_discount_cents + order.gift_card_cents + order.loyalty_cents)
                .to_string(),
        ),
        ("currency".to_string(), currency.to_string()),
        ("duration".to_string(), "once".to_string()),
        ("name".to_string(), format!("Order {} discount", order.number)),
    ];
    let response = client::post("https://api.stripe.com/v1/coupons")
        .header("Stripe-Version", "2025-08-27.basil")
        .token(secret_key)
        .form(params)
        .ensure_successful()
        .await
        .map_err(|error| error.to_string())?;
    let body: serde_json::Value = response.json().map_err(|error| error.to_string())?;
    body.get("id")
        .and_then(|value| value.as_str())
        .map(str::to_string)
        .ok_or_else(|| "Stripe coupon response did not include an id".to_string())
}

async fn create_stripe_session(secret_key: &str, order: &Order, items: &[OrderItem]) -> Result<StripeSession, String> {
    let currency = order.currency.to_lowercase();
    let mut params: Vec<(String, String)> = Vec::new();

    let mut index = 0;
    for item in items.iter().filter(|item| item.unit_price_cents > 0) {
        params.push((format!("line_items[{index}][price_data][currency]"), currency.clone()));
        params.push((
            format!("line_items[{index}][price_data][product_data][name]"),
            match &item.variant_name {
                Some(variant_name) => format!("{} — {}", item.product_name, variant_name),
                None => item.product_name.clone(),
            },
        ));
        params.push((
            format!("line_items[{index}][price_data][unit_amount]"),
            item.unit_price_cents.to_string(),
        ));
        params.push((format!("line_items[{index}][quantity]"), item.quantity.to_string()));
        index += 1;
    }

    if order.shipping_cents > 0 {
        params.push((format!("line_items[{index}][price_data][currency]"), currency.clone()));
        params.push((
            format!("line_items[{index}][price_data][product_data][name]"),
            "Shipping".to_string(),
        ));
        params.push((
            format!("line_items[{index}][price_data][unit_amount]"),
            order.shipping_cents.to_string(),
        ));
        params.push((format!("line_items[{index}][quantity]"), "1".to_string()));
    }

    if order.tax_cents > 0 && !order.tax_inclusive {
        let index = index + usize::from(order.shipping_cents > 0);
        params.push((format!("line_items[{index}][price_data][currency]"), currency.clone()));
        params.push((
            format!("line_items[{index}][price_data][product_data][name]"),
            "Tax".to_string(),
        ));
        params.push((
            format!("line_items[{index}][price_data][unit_amount]"),
            order.tax_cents.to_string(),
        ));
        params.push((format!("line_items[{index}][quantity]"), "1".to_string()));
    }

    if order.discount_cents + order.rule_discount_cents + order.gift_card_cents + order.loyalty_cents > 0 {
        let coupon_id = create_stripe_coupon(secret_key, order, &currency).await?;
        params.push(("discounts[0][coupon]".to_string(), coupon_id));
    }

    params.push(("mode".to_string(), "payment".to_string()));
    params.push(("customer_email".to_string(), order.customer_email.clone()));
    params.push(("client_reference_id".to_string(), order.number.clone()));
    params.push(("metadata[order_id]".to_string(), order.id.to_string()));
    params.push(("metadata[order_number]".to_string(), order.number.clone()));
    params.push((
        "payment_intent_data[metadata][order_id]".to_string(),
        order.id.to_string(),
    ));
    params.push((
        "payment_intent_data[metadata][order_number]".to_string(),
        order.number.clone(),
    ));
    params.push((
        "success_url".to_string(),
        format!(
            "{}?order={}&session_id={{CHECKOUT_SESSION_ID}}",
            url::to("/checkout/thanks"),
            order.number
        ),
    ));
    params.push((
        "cancel_url".to_string(),
        format!("{}?order={}", url::to("/checkout/cancel"), order.number),
    ));

    let response = client::post("https://api.stripe.com/v1/checkout/sessions")
        .header("Stripe-Version", "2025-08-27.basil")
        .token(secret_key)
        .form(params)
        .ensure_successful()
        .await
        .map_err(|error| error.to_string())?;
    let body: serde_json::Value = response.json().map_err(|error| error.to_string())?;

    let id = body
        .get("id")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .to_string();
    let url = body
        .get("url")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .to_string();
    if id.is_empty() || url.is_empty() {
        return Err("Stripe Checkout session response was missing its id or URL".to_string());
    }
    let payment_intent = body
        .get("payment_intent")
        .and_then(|value| value.as_str())
        .map(str::to_string);

    Ok(StripeSession {
        id,
        url,
        payment_intent,
    })
}

pub async fn store(auth: Auth<User>, input: ValidRequest<CheckoutForm>) -> laravel::Result<Response> {
    let request = input.request();
    let current = cart::current_cart(request).await?;
    let has_items = CartItem::query()
        .filter(CartItem::cart_id.eq(current.id))
        .exists()
        .await?;
    if !has_items {
        return Ok(simple_redirect("/cart"));
    }

    // Read raw lines only: validating here would cap quantities and hide
    // the over-stock rejection place_order is responsible for.
    let raw_items = CartItem::query().filter(CartItem::cart_id.eq(current.id)).get().await?;
    let mut needs_shipping = false;
    for item in &raw_items {
        if let Some(product) = Product::find(item.product_id).await?
            && product.needs_shipping()
        {
            needs_shipping = true;
            break;
        }
    }
    if needs_shipping && !input.use_saved_address && input.address_id.is_none() {
        if non_empty(input.line1.clone()).is_none() {
            invalid!(line1 => "A shipping address is required for these items.");
        }
        if non_empty(input.city.clone()).is_none() {
            invalid!(city => "A shipping city is required for these items.");
        }
        if non_empty(input.postal_code.clone()).is_none() {
            invalid!(postal_code => "A shipping postal code is required for these items.");
        }
    }

    let user = auth.user().await.ok().flatten();
    let user_id = user.as_ref().map(|user| user.id);
    let customer_name = input.name.trim().to_string();
    let customer_email = input.email.trim().to_string();
    let phone = non_empty(input.phone.clone());

    let (ship_line1, ship_line2, ship_city, ship_state, ship_postal, ship_country) = if input.use_saved_address
        || input.address_id.is_some()
    {
        let Some(user) = &user else {
            invalid!(use_saved_address => "Please sign in or enter a new shipping address.");
        };
        let address = match input.address_id {
            Some(address_id) => Address::query()
                .filter(Address::id.eq(address_id) & Address::user_id.eq(user.id))
                .first()
                .await
                .ok()
                .flatten(),
            None => default_address(user.id).await,
        };
        let Some(address) = address else {
            invalid!(use_saved_address => "No saved address was found on your profile. Please enter a new address.");
        };
        (
            address.line1,
            address.line2,
            address.city,
            address.state,
            address.postal_code,
            address.country,
        )
    } else {
        (
            input.line1.clone().unwrap_or_default().trim().to_string(),
            non_empty(input.line2.clone()),
            input.city.clone().unwrap_or_default().trim().to_string(),
            non_empty(input.state.clone()),
            input.postal_code.clone().unwrap_or_default().trim().to_string(),
            non_empty(input.country.clone()).unwrap_or_else(|| "US".to_string()),
        )
    };

    let shipping_address_text = format_shipping_address(
        &customer_name,
        &phone,
        &ship_line1,
        &ship_line2,
        &ship_city,
        &ship_state,
        &ship_postal,
        &ship_country,
    );

    if let Some(user) = &user
        && !input.use_saved_address
        && input.address_id.is_none()
        && input.save_address
    {
        save_default_address(
            user.id,
            &customer_name,
            phone.clone(),
            &ship_line1,
            ship_line2.clone(),
            &ship_city,
            ship_state.clone(),
            &ship_postal,
            &ship_country,
        )
        .await?;
    }

    let coupon_code = request
        .session()
        .ok()
        .and_then(|session| session.get::<String>("coupon_code"))
        .unwrap_or_default()
        .trim()
        .to_string();
    let gift_card_code = non_empty(input.gift_card_code.clone())
        .or_else(|| {
            request
                .session()
                .ok()
                .and_then(|session| session.get::<String>("gift_card_code"))
        })
        .unwrap_or_default()
        .trim()
        .to_string();

    // Resolve shipping + payment from the registries before placing the
    // order, so an unavailable selection never leaves an orphan order.
    let customer_group = pricing::group_for_user(user.as_ref()).await;
    let pricing = pricing::Pricing::for_user(user.as_ref()).await;
    let mut measure_lines: Vec<(Product, i64, i64)> = Vec::new();
    for item in &raw_items {
        if let Some(product) = Product::find(item.product_id).await? {
            let variant = cart::resolve_variant(&product, item.variant_id).await?;
            let (unit_price, _, _) = pricing.unit_price(&product, variant.as_ref(), item.quantity);
            measure_lines.push((product, item.quantity, unit_price));
        }
    }
    let measure = CartMeasure::from_lines(
        measure_lines
            .iter()
            .map(|(product, quantity, unit_price)| (product, *quantity, *unit_price)),
    );
    let destination = Destination::new(
        Some(ship_country.as_str()),
        ship_state.as_deref(),
        Some(ship_postal.as_str()),
    );
    let quotes = checkout_methods::shipping_quotes(&measure, &destination).await;
    let shipping_quote: Option<ShippingQuote> = if measure.needs_shipping {
        let requested = input
            .shipping_method
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        match requested {
            Some(code) => match quotes.iter().find(|quote| quote.code == code) {
                Some(quote) => Some(quote.clone()),
                None => {
                    return Ok(flash_redirect(
                        "/checkout",
                        "That shipping method is not available for this address. Please choose another.",
                    ));
                }
            },
            None => match checkout_methods::default_quote(&quotes) {
                Some(quote) => Some(quote.clone()),
                None => {
                    return Ok(flash_redirect(
                        "/checkout",
                        "No shipping method is available for this address yet. Please contact support.",
                    ));
                }
            },
        }
    } else {
        None
    };

    let available_payments = available_payment_methods(user.as_ref()).await;
    let payment_method: PaymentMethod = match input
        .payment_method
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(code) => {
            let normalized = if code.eq_ignore_ascii_case("manual") {
                "bank_transfer"
            } else {
                code
            };
            match available_payments
                .iter()
                .find(|method| method.code.eq_ignore_ascii_case(normalized))
            {
                Some(method) => method.clone(),
                None => {
                    return Ok(flash_redirect(
                        "/checkout",
                        "That payment method is not available. Please choose another.",
                    ));
                }
            }
        }
        None => match available_payments.first() {
            Some(method) => method.clone(),
            None => {
                return Ok(flash_redirect(
                    "/checkout",
                    "No payment method is available right now. Please contact support.",
                ));
            }
        },
    };

    let context = store_context::resolve(request).await;
    let currency = context.base_currency.code.clone();
    let display_currency = context.currency.code.clone();
    let exchange_rate = context.exchange_rate();

    let order_number = format!(
        "RS-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_micros()
    );

    let company_context = match &user {
        Some(user) => crate::b2b::company_for_user(user.id).await,
        None => None,
    };
    let purchase_order_number = non_empty(input.purchase_order_number.clone());

    let placed = match place_order(PlaceOrderInput {
        cart_id: current.id,
        user_id,
        customer_name: &customer_name,
        customer_email: &customer_email,
        shipping_address: &shipping_address_text,
        currency: &currency,
        display_currency: &display_currency,
        exchange_rate: &exchange_rate,
        channel_id: context.channel.as_ref().map(|channel| channel.id),
        locale_code: &context.locale_code,
        tax_country: &ship_country,
        tax_state: ship_state.as_deref(),
        tax_postcode: Some(ship_postal.as_str()),
        shipping: shipping_quote.as_ref(),
        payment_method: &payment_method,
        coupon_code: &coupon_code,
        gift_card_code: &gift_card_code,
        loyalty_points: input.loyalty_points,
        purchase_order_number: purchase_order_number.as_deref(),
        company: company_context.as_ref().map(|context| &context.company),
        company_role: company_context.as_ref().map(|context| context.member.role.as_str()),
        order_number: &order_number,
        customer_group: customer_group.as_ref(),
    })
    .await?
    {
        PlaceOrderOutcome::Created(placed) => placed,
        PlaceOrderOutcome::EmptyCart => return Ok(simple_redirect("/cart")),
        PlaceOrderOutcome::NeedsReview(message) => return Ok(flash_redirect("/cart", &message)),
        PlaceOrderOutcome::CouponInvalid(reason) => {
            if let Ok(session) = request.session() {
                session.put("coupon_code", String::new());
                session.put("gift_card_code", String::new());
            }
            return Ok(flash_redirect("/cart", &reason));
        }
        PlaceOrderOutcome::GiftCardInvalid(reason) => {
            if let Ok(session) = request.session() {
                session.put("gift_card_code", String::new());
            }
            return Ok(flash_redirect("/checkout", &reason));
        }
    };

    if let Ok(session) = request.session() {
        session.put("last_order_id", placed.order.id);
    }

    if placed.order.total_cents == 0 {
        if let Ok(session) = request.session() {
            session.put("coupon_code", String::new());
            session.put("gift_card_code", String::new());
        }
        send_confirmation_once(placed.order.id).await;
        return Ok(go_to_thanks(&placed.order));
    }

    if payment_method.kind != "stripe" || placed.order.approval_status == "pending" {
        // Offline payment (bank transfer / cash on delivery): the order
        // stays pending + unpaid until payment is confirmed in admin,
        // which is also when download entitlements unlock.
        if let Ok(session) = request.session() {
            session.put("coupon_code", String::new());
            session.put("gift_card_code", String::new());
        }
        send_confirmation_once(placed.order.id).await;
        return Ok(go_to_thanks(&placed.order));
    }

    let stripe_secret = stripe_secret().await.unwrap_or_default();
    match create_stripe_session(&stripe_secret, &placed.order, &placed.items).await {
        Ok(stripe_session) => {
            if let Some(mut order) = Order::find(placed.order.id).await? {
                let checkout_session_id = Some(stripe_session.id);
                let payment_intent_id = stripe_session.payment_intent;
                update!(order {
                    stripe_checkout_session_id: checkout_session_id,
                    stripe_payment_intent_id: payment_intent_id,
                })
                .await?;
            }
            if let Ok(session) = request.session() {
                session.put("coupon_code", String::new());
                session.put("gift_card_code", String::new());
            }
            Ok(Response::new(inertia::location(stripe_session.url)))
        }
        Err(error) => {
            tracing::error!(
                order_id = placed.order.id,
                order_number = %placed.order.number,
                %error,
                "Failed to create Stripe Checkout session; restoring cart"
            );
            release_order_reservation(placed.order.id, "cancelled", "failed").await?;
            restore_cart_from_order(placed.order.id, current.id).await?;
            if let Some(code) = &placed.coupon_code
                && let Ok(session) = request.session()
            {
                session.put("coupon_code", code.clone());
            }
            Ok(flash_redirect(
                "/cart",
                "We couldn't start checkout with Stripe. Your cart has been restored; please try again.",
            ))
        }
    }
}

pub(crate) struct ApiCheckoutInput {
    pub cart_id: i64,
    pub user: Option<User>,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub line1: Option<String>,
    pub line2: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub shipping_method_code: Option<String>,
    pub payment_method: Option<String>,
    pub coupon_code: Option<String>,
    pub gift_card_code: Option<String>,
    pub loyalty_points: i64,
    pub purchase_order_number: Option<String>,
    pub currency: String,
    pub display_currency: String,
    pub exchange_rate: String,
    pub channel_id: Option<i64>,
    pub locale_code: String,
}

pub(crate) struct ApiCheckoutSuccess {
    pub order: Order,
    pub items: Vec<OrderItem>,
    pub payment_kind: String,
    pub checkout_url: Option<String>,
}

pub(crate) struct ApiCheckoutError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
}

pub(crate) enum ApiCheckoutOutcome {
    Placed(Box<ApiCheckoutSuccess>),
    Failed(ApiCheckoutError),
}

fn api_checkout_error(code: &'static str, message: impl Into<String>) -> ApiCheckoutOutcome {
    ApiCheckoutOutcome::Failed(ApiCheckoutError {
        status: StatusCode::UNPROCESSABLE_ENTITY,
        code,
        message: message.into(),
    })
}

/// Headless order placement. Shares the storefront checkout engine
/// (`place_order`) so pricing, stock reservation, coupons, tax, loyalty,
/// gift cards, B2B approval and extension side effects stay identical;
/// only the transport differs (JSON errors and a `checkout_url` for
/// Stripe instead of Inertia/redirects/session).
pub(crate) async fn api_checkout(input: ApiCheckoutInput) -> laravel::Result<ApiCheckoutOutcome> {
    let raw_items = CartItem::query()
        .filter(CartItem::cart_id.eq(input.cart_id))
        .get()
        .await?;
    if raw_items.is_empty() {
        return Ok(api_checkout_error("cart_empty", "Your cart is empty."));
    }

    let mut needs_shipping = false;
    for item in &raw_items {
        if let Some(product) = Product::find(item.product_id).await?
            && product.needs_shipping()
        {
            needs_shipping = true;
            break;
        }
    }

    let customer_name = input.name.trim().to_string();
    let customer_email = input.email.trim().to_string();
    let phone = non_empty(input.phone.clone());
    let ship_line1 = input.line1.clone().unwrap_or_default().trim().to_string();
    let ship_line2 = non_empty(input.line2.clone());
    let ship_city = input.city.clone().unwrap_or_default().trim().to_string();
    let ship_state = non_empty(input.state.clone());
    let ship_postal = input.postal_code.clone().unwrap_or_default().trim().to_string();
    let ship_country = non_empty(input.country.clone()).unwrap_or_else(|| "US".to_string());

    if needs_shipping && (ship_line1.is_empty() || ship_city.is_empty() || ship_postal.is_empty()) {
        return Ok(api_checkout_error(
            "invalid_address",
            "line1, city and postal_code are required for orders with shippable items.",
        ));
    }

    let shipping_address_text = format_shipping_address(
        &customer_name,
        &phone,
        &ship_line1,
        &ship_line2,
        &ship_city,
        &ship_state,
        &ship_postal,
        &ship_country,
    );

    let coupon_code = non_empty(input.coupon_code.clone())
        .map(|code| code.to_uppercase())
        .unwrap_or_default();
    let gift_card_code = non_empty(input.gift_card_code.clone()).unwrap_or_default();

    let user = input.user.as_ref();
    let customer_group = pricing::group_for_user(user).await;
    let pricing = pricing::Pricing::for_user(user).await;
    let mut measure_lines: Vec<(Product, i64, i64)> = Vec::new();
    for item in &raw_items {
        if let Some(product) = Product::find(item.product_id).await? {
            let variant = cart::resolve_variant(&product, item.variant_id).await?;
            let (unit_price, _, _) = pricing.unit_price(&product, variant.as_ref(), item.quantity);
            measure_lines.push((product, item.quantity, unit_price));
        }
    }
    let measure = CartMeasure::from_lines(
        measure_lines
            .iter()
            .map(|(product, quantity, unit_price)| (product, *quantity, *unit_price)),
    );
    let destination = Destination::new(
        Some(ship_country.as_str()),
        ship_state.as_deref(),
        Some(ship_postal.as_str()),
    );
    let quotes = checkout_methods::shipping_quotes(&measure, &destination).await;
    let shipping_quote: Option<ShippingQuote> = if measure.needs_shipping {
        let requested = input
            .shipping_method_code
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        match requested {
            Some(code) => match quotes.iter().find(|quote| quote.code == code) {
                Some(quote) => Some(quote.clone()),
                None => {
                    return Ok(api_checkout_error(
                        "shipping_unavailable",
                        "That shipping method is not available for this destination.",
                    ));
                }
            },
            None => match checkout_methods::default_quote(&quotes) {
                Some(quote) => Some(quote.clone()),
                None => {
                    return Ok(api_checkout_error(
                        "shipping_unavailable",
                        "No shipping method is available for this destination.",
                    ));
                }
            },
        }
    } else {
        None
    };

    let available_payments = available_payment_methods(user).await;
    let payment_method: PaymentMethod = match input
        .payment_method
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(code) => {
            let normalized = if code.eq_ignore_ascii_case("manual") {
                "bank_transfer"
            } else {
                code
            };
            match available_payments
                .iter()
                .find(|method| method.code.eq_ignore_ascii_case(normalized))
            {
                Some(method) => method.clone(),
                None => {
                    return Ok(api_checkout_error(
                        "payment_unavailable",
                        "That payment method is not available.",
                    ));
                }
            }
        }
        None => match available_payments.first() {
            Some(method) => method.clone(),
            None => {
                return Ok(api_checkout_error(
                    "payment_unavailable",
                    "No payment method is available right now.",
                ));
            }
        },
    };

    let order_number = format!(
        "RS-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_micros()
    );

    let company_context = match user {
        Some(user) => crate::b2b::company_for_user(user.id).await,
        None => None,
    };
    let purchase_order_number = non_empty(input.purchase_order_number.clone());

    let placed = match place_order(PlaceOrderInput {
        cart_id: input.cart_id,
        user_id: user.map(|user| user.id),
        customer_name: &customer_name,
        customer_email: &customer_email,
        shipping_address: &shipping_address_text,
        currency: &input.currency,
        display_currency: &input.display_currency,
        exchange_rate: &input.exchange_rate,
        channel_id: input.channel_id,
        locale_code: &input.locale_code,
        tax_country: &ship_country,
        tax_state: ship_state.as_deref(),
        tax_postcode: Some(ship_postal.as_str()),
        shipping: shipping_quote.as_ref(),
        payment_method: &payment_method,
        coupon_code: &coupon_code,
        gift_card_code: &gift_card_code,
        loyalty_points: input.loyalty_points,
        purchase_order_number: purchase_order_number.as_deref(),
        company: company_context.as_ref().map(|context| &context.company),
        company_role: company_context.as_ref().map(|context| context.member.role.as_str()),
        order_number: &order_number,
        customer_group: customer_group.as_ref(),
    })
    .await?
    {
        PlaceOrderOutcome::Created(placed) => placed,
        PlaceOrderOutcome::EmptyCart => return Ok(api_checkout_error("cart_empty", "Your cart is empty.")),
        PlaceOrderOutcome::NeedsReview(message) => return Ok(api_checkout_error("checkout_rejected", message)),
        PlaceOrderOutcome::CouponInvalid(reason) => return Ok(api_checkout_error("coupon_invalid", reason)),
        PlaceOrderOutcome::GiftCardInvalid(reason) => return Ok(api_checkout_error("gift_card_invalid", reason)),
    };

    if placed.order.total_cents == 0 {
        send_confirmation_once(placed.order.id).await;
        return Ok(ApiCheckoutOutcome::Placed(Box::new(ApiCheckoutSuccess {
            order: placed.order,
            items: placed.items,
            payment_kind: payment_method.kind,
            checkout_url: None,
        })));
    }

    if payment_method.kind != "stripe" || placed.order.approval_status == "pending" {
        send_confirmation_once(placed.order.id).await;
        return Ok(ApiCheckoutOutcome::Placed(Box::new(ApiCheckoutSuccess {
            order: placed.order,
            items: placed.items,
            payment_kind: payment_method.kind,
            checkout_url: None,
        })));
    }

    let stripe_secret = stripe_secret().await.unwrap_or_default();
    match create_stripe_session(&stripe_secret, &placed.order, &placed.items).await {
        Ok(stripe_session) => {
            if let Some(mut order) = Order::find(placed.order.id).await? {
                let checkout_session_id = Some(stripe_session.id);
                let payment_intent_id = stripe_session.payment_intent;
                update!(order {
                    stripe_checkout_session_id: checkout_session_id,
                    stripe_payment_intent_id: payment_intent_id,
                })
                .await?;
            }
            let order = Order::find(placed.order.id).await?.unwrap_or(placed.order);
            Ok(ApiCheckoutOutcome::Placed(Box::new(ApiCheckoutSuccess {
                order,
                items: placed.items,
                payment_kind: payment_method.kind,
                checkout_url: Some(stripe_session.url),
            })))
        }
        Err(error) => {
            tracing::error!(
                order_id = placed.order.id,
                order_number = %placed.order.number,
                %error,
                "Failed to create Stripe Checkout session for API order; restoring cart"
            );
            release_order_reservation(placed.order.id, "cancelled", "failed").await?;
            restore_cart_from_order(placed.order.id, input.cart_id).await?;
            Ok(ApiCheckoutOutcome::Failed(ApiCheckoutError {
                status: StatusCode::BAD_GATEWAY,
                code: "payment_gateway_error",
                message: "We couldn't start payment with the gateway. Your cart has been restored; please try again."
                    .to_string(),
            }))
        }
    }
}

pub async fn cancel(auth: Auth<User>, Query(query): Query<CancelQuery>, request: Request) -> laravel::Result<Redirect> {
    let Some(number) = query
        .order
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        laravel::abort!(404);
    };
    let Some(order) = Order::query().filter(Order::number.eq(number)).first().await? else {
        laravel::abort!(404);
    };

    let user = auth.user().await.ok().flatten();
    let session = request.session().ok();
    let last_order_id = session.as_ref().and_then(|session| session.get::<i64>("last_order_id"));
    let authorized = last_order_id == Some(order.id) || user.as_ref().is_some_and(|u| order.user_id == Some(u.id));
    if !authorized {
        laravel::abort!(404);
    }

    if order.payment_status == "paid" {
        return Ok(Redirect::to(format!("/checkout/thanks?order={}", order.number)));
    }

    if !order.stock_released {
        release_order_reservation(order.id, "cancelled", "failed").await?;
        let current = cart::current_cart(&request).await?;
        restore_cart_from_order(order.id, current.id).await?;
        if let Ok(session) = request.session() {
            let existing = session.get::<String>("coupon_code").unwrap_or_default();
            if existing.is_empty()
                && let Some(code) = &order.coupon_code
            {
                session.put("coupon_code", code.clone());
            }
        }
        return Ok(Redirect::to("/cart").with("status", "Payment was cancelled. Your cart has been restored."));
    }

    Ok(Redirect::to("/cart").with("status", "This checkout has already been cancelled."))
}

pub async fn thanks(auth: Auth<User>, Query(query): Query<ThanksQuery>, request: Request) -> laravel::Result<Page> {
    let Some(number) = query
        .order
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        laravel::abort!(404);
    };
    let Some(order) = Order::query().filter(Order::number.eq(number)).first().await? else {
        laravel::abort!(404);
    };

    let user = auth.user().await.ok().flatten();
    let session = request.session().ok();
    let last_order_id = session.as_ref().and_then(|session| session.get::<i64>("last_order_id"));
    let session_matches = query
        .session_id
        .as_deref()
        .is_some_and(|session_id| order.stripe_checkout_session_id.as_deref() == Some(session_id));
    let user_matches = user.as_ref().is_some_and(|user| order.user_id == Some(user.id));
    let last_order_matches = last_order_id == Some(order.id);
    if !(session_matches || user_matches || last_order_matches) {
        laravel::abort!(404);
    }

    let payment_instructions = match &order.payment_method_code {
        Some(code) => checkout_methods::find_payment_method(code)
            .await
            .and_then(|method| method.instructions),
        None => None,
    };
    Ok(inertia::render(
        "Checkout/Thanks",
        props! {
            orderNumber => order.number,
            paymentStatus => order.payment_status,
            status => order.status,
            orderTotalCents => order.total_cents,
            currency => order.currency,
            paymentMethodTitle => order.payment_method_title,
            paymentInstructions => payment_instructions,
            shippingMethodTitle => order.shipping_method_title,
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct ApplyGiftCard {
    pub code: String,
}

pub async fn apply_gift_card(input: ValidRequest<ApplyGiftCard>) -> laravel::Result<Redirect> {
    let request = input.request();
    let session = request.session()?;
    let code = input.code.trim().to_uppercase();
    if code.is_empty() {
        session.put("gift_card_code", String::new());
        session.flash("status", "Enter a gift card code.");
        return Ok(Redirect::to("/checkout"));
    }
    match crate::extensions::find_gift_card(&code).await {
        Some(card) if card.is_redeemable() => {
            session.put("gift_card_code", card.code);
            session.flash("status", "Gift card applied.");
        }
        Some(_) => {
            session.put("gift_card_code", String::new());
            session.flash("status", "That gift card has no redeemable balance.");
        }
        None => {
            session.put("gift_card_code", String::new());
            session.flash("status", "Gift card not found.");
        }
    }
    Ok(Redirect::to("/checkout"))
}

pub async fn remove_gift_card(request: Request) -> laravel::Result<Redirect> {
    let session = request.session()?;
    session.put("gift_card_code", String::new());
    session.flash("status", "Gift card removed.");
    Ok(Redirect::to("/checkout"))
}
