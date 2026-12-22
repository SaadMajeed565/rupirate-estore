use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::products;
use crate::models::{Cart, CartItem, Coupon, Product, ProductComponent, ProductRelation, ProductVariant, User};
use crate::pricing;
use crate::store_context;

#[laravel::input]
#[validate(anyone)]
pub struct AddToCart {
    pub product_id: i64,
    pub variant_id: Option<i64>,
    #[serde(default = "one")]
    pub quantity: i64,
    #[serde(default)]
    pub components: Vec<GroupedComponentInput>,
    // Phase 6a extension choices.
    #[serde(default)]
    pub booking_date: Option<String>,
    #[serde(default)]
    pub booking_start_time: Option<String>,
    #[serde(default)]
    pub subscription_plan_id: Option<i64>,
    #[serde(default)]
    pub gift_card_amount_cents: Option<i64>,
    #[serde(default)]
    pub gift_recipient_email: Option<String>,
    #[serde(default)]
    pub gift_recipient_name: Option<String>,
    #[serde(default)]
    pub gift_message: Option<String>,
    #[serde(default)]
    pub gift_deliver_date: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct GroupedComponentInput {
    pub product_id: i64,
    #[serde(default)]
    pub quantity: i64,
}

/// Stock a customer can still buy for a line. Virtual and downloadable
/// products are not stock-limited; a bundle is limited by its scarcest
/// component; grouped products are never a cart line themselves.
pub(crate) async fn available_stock(product: &Product, variant: Option<&ProductVariant>) -> laravel::Result<i64> {
    if let Some(variant) = variant {
        return Ok(if product.allows_backorders() {
            variant.stock.max(999)
        } else {
            variant.stock
        });
    }
    match product.product_type.as_str() {
        "virtual" | "downloadable" | "booking" | "gift_card" => Ok(999),
        "grouped" => Ok(0),
        "bundle" if product.allows_backorders() => Ok(999),
        "bundle" => {
            let components = ProductComponent::query()
                .filter(ProductComponent::product_id.eq(product.id) & ProductComponent::kind.eq("bundle".to_string()))
                .get()
                .await?;
            if components.is_empty() {
                return Ok(product.stock);
            }
            let mut available = i64::MAX;
            for component in components {
                let Some(component_product) = Product::find(component.component_product_id).await? else {
                    return Ok(0);
                };
                if !component_product.is_sellable() {
                    return Ok(0);
                }
                let per_bundle = component_product.stock / component.quantity.max(1);
                available = available.min(per_bundle);
            }
            Ok(available.max(0))
        }
        _ => Ok(if product.allows_backorders() {
            product.stock.max(999)
        } else {
            product.stock
        }),
    }
}

/// Cart-page shipping estimate: cheapest registry method for the store
/// country. Checkout recomputes against the real destination.
pub(crate) async fn shipping_estimate(lines: &[CartLine]) -> i64 {
    let measure = crate::checkout_methods::CartMeasure::from_lines(
        lines
            .iter()
            .map(|line| (&line.product, line.item.quantity, line.item.unit_price_cents)),
    );
    if !measure.needs_shipping || measure.subtotal_cents == 0 {
        return 0;
    }
    let destination =
        crate::checkout_methods::Destination::new(Some(store_context::store_country().await.as_str()), None, None);
    let quotes = crate::checkout_methods::shipping_quotes(&measure, &destination).await;
    crate::checkout_methods::default_quote(&quotes)
        .map(|quote| quote.amount_cents)
        .unwrap_or(0)
}

/// Estimated tax for display (store country); checkout recomputes with the
/// shipping address. Cart-rule + coupon discounts are allocated across
/// lines first, so tax applies to discounted line totals. Returns
/// (tax_cents, prices_are_tax_inclusive).
pub(crate) async fn estimate_tax(lines: &[CartLine], discount_cents: i64) -> (i64, bool) {
    let inclusive = store_context::tax_inclusive_prices().await;
    let country = store_context::store_country().await;
    let line_totals: Vec<i64> = lines
        .iter()
        .map(|line| line.item.unit_price_cents * line.item.quantity)
        .collect();
    let discounted = store_context::discounted_line_totals(&line_totals, discount_cents);
    let mut tax = 0;
    for (line, discounted_total) in lines.iter().zip(discounted) {
        tax += store_context::tax_for_line(&line.product, discounted_total, &country, None, None, inclusive)
            .await
            .tax_cents;
    }
    (tax, inclusive)
}

fn one() -> i64 {
    1
}

pub(crate) async fn current_cart(request: &Request) -> laravel::Result<Cart> {
    let session = request.session()?;
    let session_id = session.id().to_string();
    let carts = Cart::query()
        .filter(Cart::session_id.eq(session_id.clone()))
        .get()
        .await
        .unwrap_or_default();
    if let Some(cart) = carts.into_iter().next() {
        return Ok(cart);
    }
    let cart = create!(Cart {
        user_id: None::<i64>,
        session_id: Some(session_id),
        currency: "USD".to_string(),
    })
    .await?;
    Ok(cart)
}

pub(crate) struct CartLine {
    pub item: CartItem,
    pub product: Product,
    pub variant: Option<ProductVariant>,
}

pub(crate) async fn resolve_variant(
    product: &Product,
    variant_id: Option<i64>,
) -> laravel::Result<Option<ProductVariant>> {
    match variant_id {
        Some(id) => Ok(ProductVariant::query()
            .filter(ProductVariant::id.eq(id) & ProductVariant::product_id.eq(product.id))
            .first()
            .await?),
        None => Ok(None),
    }
}

pub(crate) struct ValidatedCart {
    pub lines: Vec<CartLine>,
    pub adjusted: bool,
    pub subtotal_cents: i64,
}

/// Load a cart's items against the current catalogue: drop unavailable products, cap quantities
/// to available stock, and reprice lines from the product's current price.
pub(crate) async fn validated_cart(cart_id: i64, user: Option<&User>) -> laravel::Result<ValidatedCart> {
    let pricing = pricing::Pricing::for_user(user).await;
    let items = CartItem::query()
        .filter(CartItem::cart_id.eq(cart_id))
        .order_by(CartItem::id.desc())
        .get()
        .await?;

    let mut lines = Vec::new();
    let mut adjusted = false;
    let mut subtotal_cents = 0;

    for mut item in items {
        let Some(product) = Product::find(item.product_id).await? else {
            item.delete().await?;
            adjusted = true;
            continue;
        };
        let variant = resolve_variant(&product, item.variant_id).await?;
        let variant_missing = item.variant_id.is_some() && variant.is_none();
        let needs_variant = product.is_configurable() && variant.is_none();
        let available_stock = available_stock(&product, variant.as_ref()).await?;
        let variant_unavailable = variant.as_ref().map(|variant| !variant.is_active).unwrap_or(false);
        if !product.is_active || variant_missing || needs_variant || variant_unavailable || available_stock <= 0 {
            item.delete().await?;
            adjusted = true;
            continue;
        }

        let mut quantity = item.quantity.clamp(1, available_stock);
        let (base_price, _, _) = pricing.unit_price(&product, variant.as_ref(), quantity);
        let (price, variant_name) = if is_extension_line(&item, &product) {
            match extension_line(&item, &product, base_price).await {
                Some((price, name, available)) => {
                    quantity = quantity.min(available.max(1));
                    (price, name)
                }
                None => {
                    item.delete().await?;
                    adjusted = true;
                    continue;
                }
            }
        } else {
            (base_price, variant.as_ref().map(|variant| variant.name.clone()))
        };
        if item.quantity != quantity || item.unit_price_cents != price || item.variant_name != variant_name {
            update!(item {
                quantity,
                unit_price_cents: price,
                variant_name: variant_name.clone(),
            })
            .await?;
            item.quantity = quantity;
            item.unit_price_cents = price;
            item.variant_name = variant_name;
            adjusted = true;
        }

        subtotal_cents += item.unit_price_cents * item.quantity;
        lines.push(CartLine { item, product, variant });
    }

    Ok(ValidatedCart {
        lines,
        adjusted,
        subtotal_cents,
    })
}

/// Phase 6a line resolution: booking lines are capped by remaining slot
/// capacity, gift-card lines price at the chosen amount, subscription
/// lines price at the plan discount (free during trial). Returns
/// (unit_price, variant_name, available) or None when the line is no
/// longer purchasable as chosen.
pub(crate) async fn extension_line(
    item: &CartItem,
    product: &Product,
    base_price: i64,
) -> Option<(i64, Option<String>, i64)> {
    if product.product_type == "booking" {
        let date = item.booking_date.as_deref()?;
        let start = item.booking_start_time.as_deref()?;
        let remaining = crate::extensions::slot_remaining(product.id, date, start).await?;
        if remaining <= 0 {
            return None;
        }
        return Some((base_price, Some(format!("{date} at {start}")), remaining));
    }
    if product.product_type == "gift_card" {
        let amount = item.gift_card_amount_cents?;
        if !(100..=100_000).contains(&amount) {
            return None;
        }
        let recipient = item.gift_recipient_email.clone().unwrap_or_else(|| "you".to_string());
        return Some((amount, Some(format!("Gift card for {recipient}")), 999));
    }
    if let Some(plan_id) = item.subscription_plan_id {
        let plan = crate::extensions::plan_for_product(product.id, plan_id).await?;
        let price = if plan.trial_days > 0 {
            0
        } else {
            plan.discounted_price(base_price)
        };
        return Some((
            price,
            Some(format!("{} ({})", plan.name, plan.interval_label())),
            i64::MAX / 2,
        ));
    }
    None
}

pub(crate) fn is_extension_line(item: &CartItem, product: &Product) -> bool {
    matches!(product.product_type.as_str(), "booking" | "gift_card") || item.subscription_plan_id.is_some()
}

pub(crate) struct AppliedCoupon {
    pub coupon: Option<Coupon>,
    pub discount_cents: i64,
}

/// Resolve the coupon saved in the session against the cart subtotal. When `settle_invalid`
/// is set, an ineligible coupon is cleared from the session and its reason is flashed.
pub(crate) async fn resolve_coupon(request: &Request, subtotal_cents: i64, settle_invalid: bool) -> AppliedCoupon {
    let Ok(session) = request.session() else {
        return AppliedCoupon {
            coupon: None,
            discount_cents: 0,
        };
    };
    let code = session.get::<String>("coupon_code").unwrap_or_default();
    if code.trim().is_empty() {
        return AppliedCoupon {
            coupon: None,
            discount_cents: 0,
        };
    }

    let coupon = Coupon::query()
        .filter(Coupon::code.eq(code))
        .first()
        .await
        .ok()
        .flatten();
    let Some(coupon) = coupon else {
        if settle_invalid {
            session.put("coupon_code", String::new());
            session.flash("status", "Coupon not found.");
        }
        return AppliedCoupon {
            coupon: None,
            discount_cents: 0,
        };
    };

    if let Some(reason) = coupon.ineligibility_reason(subtotal_cents) {
        if settle_invalid && subtotal_cents > 0 {
            session.put("coupon_code", String::new());
            session.flash("status", reason);
        }
        return AppliedCoupon {
            coupon: None,
            discount_cents: 0,
        };
    }

    let discount_cents = coupon.discount_cents(subtotal_cents);
    AppliedCoupon {
        coupon: Some(coupon),
        discount_cents,
    }
}

/// Cart-rule outcome for validated lines (group-aware). Coupons stack
/// after this discount; see marketing module docs.
pub(crate) async fn rule_outcome(lines: &[CartLine], user: Option<&User>) -> crate::marketing::CartRuleOutcome {
    let group = pricing::group_for_user(user).await;
    let rule_lines: Vec<crate::marketing::CartRuleLine<'_>> = lines
        .iter()
        .map(|line| crate::marketing::CartRuleLine {
            product: &line.product,
            quantity: line.item.quantity,
            unit_price_cents: line.item.unit_price_cents,
        })
        .collect();
    crate::marketing::cart_rule_outcome(group.as_ref().map(|group| group.id), &rule_lines).await
}

pub async fn index(auth: Auth<User>, request: Request) -> laravel::Result<Page> {
    let user = auth.user().await.ok().flatten();
    let cart = current_cart(&request).await?;
    let validated = validated_cart(cart.id, user.as_ref()).await?;
    if validated.adjusted
        && let Ok(session) = request.session()
    {
        session.flash(
            "status",
            "Your cart was updated to reflect current availability and prices.",
        );
    }

    let subtotal = validated.subtotal_cents;
    let rule_outcome = rule_outcome(&validated.lines, user.as_ref()).await;
    let rule_discount = rule_outcome.discount_cents;
    let resolved = resolve_coupon(&request, (subtotal - rule_discount).max(0), true).await;
    let discount = resolved.discount_cents;
    let coupon_code = resolved
        .coupon
        .as_ref()
        .map(|coupon| coupon.code.clone())
        .unwrap_or_default();

    let mut payload = Vec::new();
    for line in &validated.lines {
        let item = &line.item;
        let product = &line.product;
        payload.push(serde_json::json!({
            "id": item.id,
            "product_id": item.product_id,
            "slug": product.slug,
            "name": product.name,
            "variant_id": item.variant_id,
            "variant_name": item.variant_name,
            "backordered": product.backorder_policy == "notify"
                && item.quantity > line.variant.as_ref().map(|v| v.stock).unwrap_or(product.stock),
            "quantity": item.quantity,
            "unit_price_cents": item.unit_price_cents,
            "line_total_cents": item.unit_price_cents * item.quantity,
            "image_url": line.variant.as_ref().and_then(|v| v.image_url.clone()).or_else(|| product.image_url.clone()),
            "detail": item.variant_name,
            "booking_date": item.booking_date,
            "booking_start_time": item.booking_start_time,
            "subscription_plan_id": item.subscription_plan_id,
        }));
    }

    let free_shipping_over = crate::checkout_methods::free_shipping_threshold_cents().await;
    let context = store_context::resolve(&request).await;
    let currency = context.currency.code.clone();
    // Snapshot the display currency + rate on the cart row.
    let mut cart_row = cart.clone();
    let cart_currency = currency.clone();
    let cart_rate = Some(context.exchange_rate());
    let _ = update!(cart_row {
        currency: cart_currency,
        exchange_rate: cart_rate
    })
    .await;
    let shipping = if rule_outcome.free_shipping {
        0
    } else {
        shipping_estimate(&validated.lines).await
    };
    let (tax, tax_inclusive) = estimate_tax(&validated.lines, rule_discount + discount).await;
    let total = (subtotal - rule_discount - discount + shipping + if tax_inclusive { 0 } else { tax }).max(0);

    let in_cart: Vec<i64> = validated.lines.iter().map(|line| line.product.id).collect();
    let mut cross_sell_products: Vec<Product> = Vec::new();
    if !in_cart.is_empty() {
        let relations = ProductRelation::query()
            .filter(
                ProductRelation::product_id.is_in(in_cart.clone()) & ProductRelation::kind.eq("cross_sell".to_string()),
            )
            .order_by(ProductRelation::position.asc())
            .get()
            .await
            .unwrap_or_default();
        for relation in relations {
            if in_cart.contains(&relation.related_product_id)
                || cross_sell_products.iter().any(|p| p.id == relation.related_product_id)
            {
                continue;
            }
            if let Ok(Some(related)) = Product::find(relation.related_product_id).await
                && related.is_active
            {
                cross_sell_products.push(related);
            }
            if cross_sell_products.len() >= 4 {
                break;
            }
        }
    }

    let mut cross_sell_products = cross_sell_products;
    {
        let pricing = pricing::Pricing::for_user(user.as_ref()).await;
        pricing.apply_to_products(&mut cross_sell_products);
    }
    let cross_sell_products = store_context::translate_products(
        &context.locale_code,
        store_context::channel_visible_products(context.channel.as_ref(), cross_sell_products).await,
    )
    .await;

    Ok(inertia::render(
        "Cart/Index",
        props! {
            items => payload,
            subtotalCents => subtotal,
            ruleDiscountCents => rule_discount,
            appliedRules => rule_outcome.applied.iter().map(|rule| rule.to_json()).collect::<Vec<_>>(),
            freeShippingRule => rule_outcome.free_shipping,
            discountCents => discount,
            shippingCents => shipping,
            couponCode => coupon_code,
            taxCents => tax,
            taxInclusive => tax_inclusive,
            totalCents => total,
            displaySubtotalCents => context.convert(subtotal),
            displayTaxCents => context.convert(tax),
            displayTotalCents => context.convert(total),
            currency,
            freeShippingOverCents => free_shipping_over,
            crossSellProducts => cross_sell_products,
        },
    ))
}

/// Add (or top up) one cart line, capped at available stock. Returns the
/// quantity now in the cart for that line, or 0 when unavailable.
pub(crate) async fn add_line(
    cart_id: i64,
    product: &Product,
    variant: Option<&ProductVariant>,
    requested: i64,
    pricing: &pricing::Pricing,
) -> laravel::Result<i64> {
    let available = available_stock(product, variant).await?;
    let variant_unavailable = variant.map(|variant| !variant.is_active).unwrap_or(false);
    if !crate::marketplace::product_sellable(product).await || variant_unavailable || available <= 0 || requested <= 0 {
        return Ok(0);
    }
    let (price, _, _) = pricing.unit_price(product, variant, requested);
    let variant_id = variant.map(|variant| variant.id);
    let variant_name = variant.map(|variant| variant.name.clone());

    let mut existing_query =
        CartItem::query().filter(CartItem::cart_id.eq(cart_id) & CartItem::product_id.eq(product.id));
    existing_query = match variant_id {
        Some(id) => existing_query.filter(CartItem::variant_id.eq(id)),
        None => existing_query.filter(CartItem::variant_id.is_null()),
    };
    let existing = existing_query.first().await?;
    let current_quantity = existing.as_ref().map(|item| item.quantity).unwrap_or(0);
    let quantity = (current_quantity + requested).min(available);

    if let Some(mut item) = existing {
        update!(item {
            quantity,
            unit_price_cents: price,
            variant_name: variant_name.clone(),
        })
        .await?;
    } else {
        let _ = create!(CartItem {
            cart_id,
            product_id: product.id,
            variant_id,
            variant_name,
            quantity,
            unit_price_cents: price,
        })
        .await?;
    }
    Ok(quantity)
}

pub async fn store(auth: Auth<User>, input: ValidRequest<AddToCart>) -> laravel::Result<Redirect> {
    let user = auth.user().await.ok().flatten();
    let pricing = pricing::Pricing::for_user(user.as_ref()).await;
    let request = input.request();
    let cart = current_cart(request).await?;
    let Some(product) = Product::find(input.product_id).await? else {
        laravel::abort!(404);
    };

    if product.product_type == "grouped" {
        let defined = ProductComponent::query()
            .filter(ProductComponent::product_id.eq(product.id) & ProductComponent::kind.eq("grouped".to_string()))
            .order_by(ProductComponent::position.asc())
            .get()
            .await?;
        let mut added = 0;
        for component in &defined {
            let requested = input
                .components
                .iter()
                .find(|choice| choice.product_id == component.component_product_id)
                .map(|choice| choice.quantity)
                .unwrap_or(if input.components.is_empty() {
                    component.quantity
                } else {
                    0
                });
            if requested <= 0 {
                continue;
            }
            if let Some(component_product) = Product::find(component.component_product_id).await?
                && add_line(cart.id, &component_product, None, requested, &pricing).await? > 0
            {
                added += 1;
            }
        }
        if let Ok(session) = request.session() {
            session.flash(
                "status",
                if added > 0 {
                    "Added to your cart.".to_string()
                } else {
                    "Choose at least one item to add to your cart.".to_string()
                },
            );
        }
        return Ok(if added > 0 {
            Redirect::to("/cart")
        } else {
            Redirect::to(format!("/products/{}", product.slug))
        });
    }

    // Phase 6a: booking / gift-card / subscription lines never merge
    // with plain lines — each carries its own slot, plan or recipient.
    if matches!(product.product_type.as_str(), "booking" | "gift_card") || input.subscription_plan_id.is_some() {
        return store_extension_line(&input, &product, cart.id, user.as_ref(), &pricing).await;
    }

    let variant = resolve_variant(&product, input.variant_id).await?;
    if product.is_configurable() && variant.is_none() {
        if let Ok(session) = request.session() {
            session.flash(
                "status",
                "Please choose an option before adding this product to your cart.",
            );
        }
        return Ok(Redirect::to(format!("/products/{}", product.slug)));
    }
    let available = available_stock(&product, variant.as_ref()).await?;
    let requested = input.quantity.max(1);
    let quantity = add_line(cart.id, &product, variant.as_ref(), requested, &pricing).await?;
    if quantity == 0 {
        if let Ok(session) = request.session() {
            session.flash("status", "This product is currently unavailable.");
        }
        return Ok(Redirect::to(format!("/products/{}", product.slug)));
    }
    if quantity < requested
        && let Ok(session) = request.session()
    {
        session.flash(
            "status",
            format!("Only {} left in stock; your cart quantity was adjusted.", available),
        );
    }
    let on_hand = variant.as_ref().map(|v| v.stock).unwrap_or(product.stock);
    if product.backorder_policy == "notify"
        && quantity > on_hand
        && let Ok(session) = request.session()
    {
        session.flash("status", "This item is on backorder and will ship when stock arrives.");
    }
    Ok(redirect!(products::show, &product))
}

async fn store_extension_line(
    input: &ValidRequest<AddToCart>,
    product: &Product,
    cart_id: i64,
    user: Option<&User>,
    pricing: &pricing::Pricing,
) -> laravel::Result<Redirect> {
    let request = input.request();
    let back = |message: &str| {
        if let Ok(session) = request.session() {
            session.flash("status", message.to_string());
        }
        Ok(Redirect::to(format!("/products/{}", product.slug)))
    };
    if !crate::marketplace::product_sellable(product).await {
        return back("This product is currently unavailable.");
    }
    let quantity = input.quantity.max(1);
    let variant = resolve_variant(product, input.variant_id).await?;
    let (base_price, _, _) = pricing.unit_price(product, variant.as_ref(), quantity);

    let mut booking_date = None;
    let mut booking_start_time = None;
    let mut subscription_plan_id = None;
    let mut gift_card_amount_cents = None;
    let mut gift_recipient_email = None;
    let mut gift_recipient_name = None;
    let mut gift_message = None;
    let mut gift_deliver_date = None;
    let mut unit_price_cents = base_price;

    if product.product_type == "booking" {
        let (Some(date), Some(start)) = (
            input.booking_date.clone().filter(|value| !value.trim().is_empty()),
            input
                .booking_start_time
                .clone()
                .filter(|value| !value.trim().is_empty()),
        ) else {
            return back("Please choose a date and time slot.");
        };
        match crate::extensions::slot_remaining(product.id, &date, &start).await {
            Some(remaining) if remaining >= quantity => {}
            Some(remaining) if remaining > 0 => {
                return back(&format!("Only {remaining} seat(s) left for that slot."));
            }
            _ => return back("That slot is no longer available."),
        }
        booking_date = Some(date);
        booking_start_time = Some(start);
    } else if product.product_type == "gift_card" {
        let amount = input.gift_card_amount_cents.unwrap_or(0);
        if !(100..=100_000).contains(&amount) {
            return back("Choose a gift card amount between 1.00 and 1,000.00.");
        }
        let email = input
            .gift_recipient_email
            .clone()
            .unwrap_or_default()
            .trim()
            .to_string();
        if !email.contains('@') {
            return back("Enter the recipient's email address.");
        }
        if let Some(date) = input.gift_deliver_date.clone().filter(|value| !value.trim().is_empty())
            && crate::extensions::parse_date(&date).is_none()
        {
            return back("Enter a valid delivery date.");
        }
        gift_card_amount_cents = Some(amount);
        gift_recipient_email = Some(email);
        gift_recipient_name = input.gift_recipient_name.clone();
        gift_message = input.gift_message.clone();
        gift_deliver_date = input.gift_deliver_date.clone();
        unit_price_cents = amount;
    } else if let Some(plan_id) = input.subscription_plan_id {
        if user.is_none() {
            if let Ok(session) = request.session() {
                session.flash("status", "Please sign in to start a subscription.");
            }
            return Ok(Redirect::to("/login"));
        }
        let Some(plan) = crate::extensions::plan_for_product(product.id, plan_id).await else {
            return back("That subscription plan is no longer available.");
        };
        subscription_plan_id = Some(plan.id);
        unit_price_cents = if plan.trial_days > 0 {
            0
        } else {
            plan.discounted_price(base_price)
        };
    }

    let _ = create!(CartItem {
        cart_id,
        product_id: product.id,
        variant_id: variant.as_ref().map(|variant| variant.id),
        variant_name: None::<String>,
        booking_date,
        booking_start_time,
        subscription_plan_id,
        gift_card_amount_cents,
        gift_recipient_email,
        gift_recipient_name,
        gift_message,
        gift_deliver_date,
        quantity,
        unit_price_cents,
    })
    .await?;
    if let Ok(session) = request.session() {
        session.flash("status", "Added to your cart.");
    }
    Ok(Redirect::to("/cart"))
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateCartItem {
    pub quantity: i64,
}

#[laravel::input]
#[validate(anyone)]
pub struct ApplyCoupon {
    pub code: String,
}

pub async fn update(
    auth: Auth<User>,
    item: CartItem,
    input: ValidRequest<UpdateCartItem>,
) -> laravel::Result<Redirect> {
    let user = auth.user().await.ok().flatten();
    let pricing = pricing::Pricing::for_user(user.as_ref()).await;
    let request = input.request();
    let cart = current_cart(request).await?;
    if item.cart_id != cart.id {
        return Ok(Redirect::to("/cart"));
    }

    let product = Product::find(item.product_id).await?;
    match product {
        None => {
            item.delete().await?;
            if let Ok(session) = request.session() {
                session.flash(
                    "status",
                    "This product is no longer available and was removed from your cart.",
                );
            }
        }
        Some(product) if !product.is_active => {
            item.delete().await?;
            if let Ok(session) = request.session() {
                session.flash(
                    "status",
                    "This product is no longer available and was removed from your cart.",
                );
            }
        }
        Some(product) => {
            let variant = resolve_variant(&product, item.variant_id).await?;
            let mut available_stock = available_stock(&product, variant.as_ref()).await?;
            let variant_unavailable = variant.as_ref().map(|variant| !variant.is_active).unwrap_or(false)
                || (item.variant_id.is_some() && variant.is_none())
                || (product.is_configurable() && variant.is_none());
            let (base_price, _, _) = pricing.unit_price(&product, variant.as_ref(), input.quantity.max(1));
            let extension = if is_extension_line(&item, &product) {
                extension_line(&item, &product, base_price).await
            } else {
                None
            };
            if is_extension_line(&item, &product) {
                match &extension {
                    Some((_, _, available)) => available_stock = (*available).min(999),
                    None => available_stock = 0,
                }
            }
            if variant_unavailable || available_stock <= 0 {
                item.delete().await?;
                if let Ok(session) = request.session() {
                    session.flash(
                        "status",
                        "This product is no longer available and was removed from your cart.",
                    );
                }
                return Ok(Redirect::to("/cart"));
            }
            let mut quantity = input.quantity.max(1);
            if quantity > available_stock {
                quantity = available_stock;
                if let Ok(session) = request.session() {
                    session.flash(
                        "status",
                        format!("Only {} available; quantity adjusted.", available_stock),
                    );
                }
            }
            let (price, variant_name) = match extension {
                Some((price, name, _)) => (price, name),
                None => (base_price, variant.as_ref().map(|variant| variant.name.clone())),
            };
            let mut item = item;
            update!(item {
                quantity,
                unit_price_cents: price,
                variant_name,
            })
            .await?;
        }
    }

    Ok(Redirect::to("/cart"))
}

pub async fn destroy(item: CartItem, request: Request) -> laravel::Result<Redirect> {
    let cart = current_cart(&request).await?;
    if item.cart_id == cart.id {
        item.delete().await?;
    }
    Ok(Redirect::to("/cart"))
}

pub async fn apply_coupon(auth: Auth<User>, input: ValidRequest<ApplyCoupon>) -> laravel::Result<Redirect> {
    let user = auth.user().await.ok().flatten();
    let request = input.request();
    let session = request.session()?;
    let code = input.code.trim().to_uppercase();
    if code.is_empty() {
        session.put("coupon_code", String::new());
        session.flash("status", "Enter a coupon code.");
        return Ok(Redirect::to("/cart"));
    }

    let cart = current_cart(request).await?;
    let validated = validated_cart(cart.id, user.as_ref()).await?;
    let outcome = rule_outcome(&validated.lines, user.as_ref()).await;
    let subtotal = (validated.subtotal_cents - outcome.discount_cents).max(0);

    let coupon = Coupon::query().filter(Coupon::code.eq(code.clone())).first().await?;
    let Some(coupon) = coupon else {
        session.put("coupon_code", String::new());
        session.flash("status", "Coupon not found.");
        return Ok(Redirect::to("/cart"));
    };
    if let Some(reason) = coupon.ineligibility_reason(subtotal) {
        session.put("coupon_code", String::new());
        session.flash("status", reason);
        return Ok(Redirect::to("/cart"));
    }

    session.put("coupon_code", coupon.code);
    session.flash("status", "Coupon applied.");
    Ok(Redirect::to("/cart"))
}

pub async fn remove_coupon(request: Request) -> laravel::Result<Redirect> {
    let session = request.session()?;
    session.put("coupon_code", String::new());
    session.flash("status", "Coupon removed.");
    Ok(Redirect::to("/cart"))
}
