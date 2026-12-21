use laravel::auth::Auth;
use laravel::http::{Response, client};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::url;
use laravel::validation::{ValidRequest, invalid};
use rupirate_cashier::{BillingProvider, CashierConfig};

use crate::http::handlers::cart;
use crate::models::{Address, CartItem, Coupon, Order, OrderItem, Product, StoreSetting, User};
use crate::orders::{release_order_reservation, restore_cart_from_order};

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
    #[validate(required_if(use_saved_address, false), max_length(255))]
    pub line1: Option<String>,
    #[validate(max_length(255))]
    pub line2: Option<String>,
    #[validate(required_if(use_saved_address, false), max_length(120))]
    pub city: Option<String>,
    #[validate(max_length(120))]
    pub state: Option<String>,
    #[validate(required_if(use_saved_address, false), max_length(30))]
    pub postal_code: Option<String>,
    #[validate(max_length(80))]
    pub country: Option<String>,
    #[serde(default)]
    pub save_address: bool,
    #[validate(max_length(40))]
    pub payment_method: Option<String>,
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

pub async fn show(auth: Auth<User>, request: Request) -> laravel::Result<Page> {
    let current = cart::current_cart(&request).await?;
    let validated = cart::validated_cart(current.id).await?;
    if validated.adjusted
        && let Ok(session) = request.session()
    {
        session.flash(
            "status",
            "Your cart was updated to reflect current availability and prices.",
        );
    }

    let subtotal = validated.subtotal_cents;
    let resolved = cart::resolve_coupon(&request, subtotal, true).await;
    let discount = resolved.discount_cents;
    let coupon_code = resolved
        .coupon
        .as_ref()
        .map(|coupon| coupon.code.clone())
        .unwrap_or_default();

    let shipping_flat = StoreSetting::shipping_flat_cents().await;
    let free_shipping_over = StoreSetting::free_shipping_over_cents().await;
    let currency = StoreSetting::currency().await;
    let shipping: i64 = if subtotal >= free_shipping_over || subtotal == 0 {
        0
    } else {
        shipping_flat
    };
    let total = (subtotal - discount + shipping).max(0);

    let payload: Vec<serde_json::Value> = validated
        .lines
        .iter()
        .map(|line| {
            let item = &line.item;
            serde_json::json!({
                "id": item.id,
                "name": line.product.name,
                "quantity": item.quantity,
                "unit_price_cents": item.unit_price_cents,
                "line_total_cents": item.unit_price_cents * item.quantity,
            })
        })
        .collect();

    let user = auth.user().await.ok().flatten();
    let saved_address = match &user {
        Some(u) => default_address(u.id).await,
        None => None,
    };
    let account = user.map(|u| serde_json::json!({"name": u.name, "email": u.email, "phone": u.phone}));

    Ok(inertia::render(
        "Checkout/Show",
        props! {
            items => payload,
            subtotalCents => subtotal,
            shippingCents => shipping,
            discountCents => discount,
            couponCode => coupon_code,
            totalCents => total,
            savedAddress => saved_address,
            account => account,
            currency,
            freeShippingOverCents => free_shipping_over,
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
    shipping_flat: i64,
    free_shipping_over: i64,
    coupon_code: &'a str,
    order_number: &'a str,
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

    let mut lines: Vec<(CartItem, Product)> = Vec::new();
    let mut subtotal: i64 = 0;
    for item in cart_items {
        let Some(product) = Product::find(item.product_id).await? else {
            return Ok(PlaceOrderOutcome::NeedsReview(
                "Some items in your cart are no longer available. Please review your cart.".to_string(),
            ));
        };
        if !product.is_active || product.stock <= 0 {
            return Ok(PlaceOrderOutcome::NeedsReview(
                "Some items in your cart are no longer available. Please review your cart.".to_string(),
            ));
        }
        if item.quantity > product.stock {
            return Ok(PlaceOrderOutcome::NeedsReview(
                "Some items in your cart exceed the available stock. Please review your cart.".to_string(),
            ));
        }
        subtotal += product.price_cents * item.quantity;
        lines.push((item, product));
    }

    let mut coupon: Option<Coupon> = None;
    let mut discount: i64 = 0;
    if !input.coupon_code.trim().is_empty() {
        let code = input.coupon_code.trim().to_string();
        let Some(found) = Coupon::query().filter(Coupon::code.eq(code)).first().await? else {
            return Ok(PlaceOrderOutcome::CouponInvalid("Coupon not found.".to_string()));
        };
        if let Some(reason) = found.ineligibility_reason(subtotal) {
            return Ok(PlaceOrderOutcome::CouponInvalid(reason.to_string()));
        }
        discount = found.discount_cents(subtotal);
        coupon = Some(found);
    }

    let shipping: i64 = if subtotal >= input.free_shipping_over || subtotal == 0 {
        0
    } else {
        input.shipping_flat
    };
    let total = (subtotal - discount + shipping).max(0);
    let is_free = total == 0;
    let now: Timestamp = laravel::now().timestamp();

    let order = create!(Order {
        number: input.order_number.to_string(),
        user_id: input.user_id,
        customer_name: input.customer_name.to_string(),
        customer_email: input.customer_email.to_string(),
        status: if is_free {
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
        discount_cents: discount,
        paid_at: if is_free { Some(now) } else { None },
        stock_released: false,
        confirmation_sent_at: None::<Timestamp>,
        notes: None::<String>,
    })
    .await?;

    let mut order_items = Vec::new();
    for (item, product) in &lines {
        let line_total_cents = product.price_cents * item.quantity;
        let order_item = create!(OrderItem {
            order_id: order.id,
            product_id: Some(product.id),
            product_name: product.name.clone(),
            quantity: item.quantity,
            unit_price_cents: product.price_cents,
            line_total_cents,
        })
        .await?;
        order_items.push(order_item);
    }

    let mut reserved_stock: Vec<(i64, i64)> = Vec::new();
    for (item, product) in &lines {
        let affected = Product::query()
            .filter(Product::id.eq(product.id) & Product::stock.ge(item.quantity))
            .decrement(Product::stock, item.quantity)
            .await?;
        if affected != 1 {
            for (product_id, quantity) in &reserved_stock {
                let _ = Product::query()
                    .filter(Product::id.eq(*product_id))
                    .increment(Product::stock, *quantity)
                    .await;
            }
            OrderItem::query()
                .filter(OrderItem::order_id.eq(order.id))
                .delete()
                .await?;
            let _ = Order::query().filter(Order::id.eq(order.id)).delete().await;
            return Ok(PlaceOrderOutcome::NeedsReview(
                "Some items in your cart exceed the available stock. Please review your cart.".to_string(),
            ));
        }
        reserved_stock.push((product.id, item.quantity));
    }

    if let Some(coupon) = &coupon {
        let mut query = Coupon::query().filter(Coupon::id.eq(coupon.id) & Coupon::is_active.eq(true));
        if let Some(limit) = coupon.usage_limit {
            query = query.filter(Coupon::used_count.lt(limit));
        }
        let affected = query.increment(Coupon::used_count, 1).await?;
        if affected != 1 {
            for (product_id, quantity) in &reserved_stock {
                let _ = Product::query()
                    .filter(Product::id.eq(*product_id))
                    .increment(Product::stock, *quantity)
                    .await;
            }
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

    CartItem::query()
        .filter(CartItem::cart_id.eq(input.cart_id))
        .delete()
        .await?;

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
        ("amount_off".to_string(), order.discount_cents.to_string()),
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

    for (index, item) in items.iter().enumerate() {
        params.push((format!("line_items[{index}][price_data][currency]"), currency.clone()));
        params.push((
            format!("line_items[{index}][price_data][product_data][name]"),
            item.product_name.clone(),
        ));
        params.push((
            format!("line_items[{index}][price_data][unit_amount]"),
            item.unit_price_cents.to_string(),
        ));
        params.push((format!("line_items[{index}][quantity]"), item.quantity.to_string()));
    }

    if order.shipping_cents > 0 {
        let index = items.len();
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

    if order.discount_cents > 0 {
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

    let user = auth.user().await.ok().flatten();
    let user_id = user.as_ref().map(|user| user.id);
    let customer_name = input.name.trim().to_string();
    let customer_email = input.email.trim().to_string();
    let phone = non_empty(input.phone.clone());

    let (ship_line1, ship_line2, ship_city, ship_state, ship_postal, ship_country) = if input.use_saved_address {
        let Some(user) = &user else {
            invalid!(use_saved_address => "Please sign in or enter a new shipping address.");
        };
        let Some(address) = default_address(user.id).await else {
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
    let shipping_flat = StoreSetting::shipping_flat_cents().await;
    let free_shipping_over = StoreSetting::free_shipping_over_cents().await;
    let currency = StoreSetting::currency().await;
    let order_number = format!(
        "RS-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_micros()
    );

    let placed = match place_order(PlaceOrderInput {
        cart_id: current.id,
        user_id,
        customer_name: &customer_name,
        customer_email: &customer_email,
        shipping_address: &shipping_address_text,
        currency: &currency,
        shipping_flat,
        free_shipping_over,
        coupon_code: &coupon_code,
        order_number: &order_number,
    })
    .await?
    {
        PlaceOrderOutcome::Created(placed) => placed,
        PlaceOrderOutcome::EmptyCart => return Ok(simple_redirect("/cart")),
        PlaceOrderOutcome::NeedsReview(message) => return Ok(flash_redirect("/cart", &message)),
        PlaceOrderOutcome::CouponInvalid(reason) => {
            if let Ok(session) = request.session() {
                session.put("coupon_code", String::new());
            }
            return Ok(flash_redirect("/cart", &reason));
        }
    };

    if let Ok(session) = request.session() {
        session.put("last_order_id", placed.order.id);
    }

    if placed.order.total_cents == 0 {
        if let Ok(session) = request.session() {
            session.put("coupon_code", String::new());
        }
        send_confirmation_once(placed.order.id).await;
        return Ok(go_to_thanks(&placed.order));
    }

    let config = laravel::config();
    let billing = config.section::<CashierConfig>();
    let stripe_secret = StoreSetting::stripe_secret_key().await.or_else(|| {
        let key = billing.secret_key.trim().to_string();
        (!key.is_empty()).then_some(key)
    });
    let stripe_available = StoreSetting::stripe_enabled().await
        && stripe_secret.is_some()
        && billing.billing_provider().ok() == Some(BillingProvider::Stripe);
    let manual_available = StoreSetting::manual_payment_enabled().await;

    let requested_method = input
        .payment_method
        .as_deref()
        .unwrap_or(if stripe_available { "stripe" } else { "manual" })
        .trim()
        .to_lowercase();

    let use_stripe = match requested_method.as_str() {
        "stripe" => {
            if !stripe_available {
                if let Ok(session) = request.session() {
                    session.flash(
                        "status",
                        "Stripe payment is not available. Please choose another payment method.",
                    );
                }
                return Ok(simple_redirect("/checkout"));
            }
            true
        }
        "manual" | "cod" => {
            if !manual_available {
                if let Ok(session) = request.session() {
                    session.flash(
                        "status",
                        "Manual payment is not available. Please choose another payment method.",
                    );
                }
                return Ok(simple_redirect("/checkout"));
            }
            false
        }
        _ => {
            if let Ok(session) = request.session() {
                session.flash("status", "Please select a valid payment method.");
            }
            return Ok(simple_redirect("/checkout"));
        }
    };

    if !use_stripe {
        if let Ok(session) = request.session() {
            session.put("coupon_code", String::new());
        }
        send_confirmation_once(placed.order.id).await;
        return Ok(go_to_thanks(&placed.order));
    }

    let stripe_secret = stripe_secret.expect("stripe secret checked above");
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

    Ok(inertia::render(
        "Checkout/Thanks",
        props! {
            orderNumber => order.number,
            paymentStatus => order.payment_status,
            status => order.status,
            orderTotalCents => order.total_cents,
            currency => order.currency,
        },
    ))
}
