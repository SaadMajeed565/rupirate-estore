use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::products;
use crate::models::{Cart, CartItem, Coupon, Product, StoreSetting};

#[laravel::input]
#[validate(anyone)]
pub struct AddToCart {
    pub product_id: i64,
    #[serde(default = "one")]
    pub quantity: i64,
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
}

pub(crate) struct ValidatedCart {
    pub lines: Vec<CartLine>,
    pub adjusted: bool,
    pub subtotal_cents: i64,
}

/// Load a cart's items against the current catalogue: drop unavailable products, cap quantities
/// to available stock, and reprice lines from the product's current price.
pub(crate) async fn validated_cart(cart_id: i64) -> laravel::Result<ValidatedCart> {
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
        if !product.is_active || product.stock <= 0 {
            item.delete().await?;
            adjusted = true;
            continue;
        }

        let quantity = item.quantity.clamp(1, product.stock);
        let price = product.price_cents;
        if item.quantity != quantity || item.unit_price_cents != price {
            update!(item {
                quantity,
                unit_price_cents: price,
            })
            .await?;
            item.quantity = quantity;
            item.unit_price_cents = price;
            adjusted = true;
        }

        subtotal_cents += item.unit_price_cents * item.quantity;
        lines.push(CartLine { item, product });
    }

    Ok(ValidatedCart {
        lines,
        adjusted,
        subtotal_cents,
    })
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

pub async fn index(request: Request) -> laravel::Result<Page> {
    let cart = current_cart(&request).await?;
    let validated = validated_cart(cart.id).await?;
    if validated.adjusted
        && let Ok(session) = request.session()
    {
        session.flash(
            "status",
            "Your cart was updated to reflect current availability and prices.",
        );
    }

    let subtotal = validated.subtotal_cents;
    let resolved = resolve_coupon(&request, subtotal, true).await;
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
            "quantity": item.quantity,
            "unit_price_cents": item.unit_price_cents,
            "line_total_cents": item.unit_price_cents * item.quantity,
            "image_url": product.image_url,
        }));
    }

    let shipping_flat = StoreSetting::shipping_flat_cents().await;
    let free_shipping_over = StoreSetting::free_shipping_over_cents().await;
    let currency = StoreSetting::currency().await;
    let shipping = if payload.is_empty() || subtotal >= free_shipping_over {
        0
    } else {
        shipping_flat
    };

    Ok(inertia::render(
        "Cart/Index",
        props! {
            items => payload,
            subtotalCents => subtotal,
            discountCents => discount,
            shippingCents => shipping,
            couponCode => coupon_code,
            totalCents => (subtotal - discount + shipping).max(0),
            currency,
            freeShippingOverCents => free_shipping_over,
        },
    ))
}

pub async fn store(input: ValidRequest<AddToCart>) -> laravel::Result<Redirect> {
    let request = input.request();
    let cart = current_cart(request).await?;
    let Some(product) = Product::find(input.product_id).await? else {
        laravel::abort!(404);
    };
    if !product.is_active || product.stock <= 0 {
        if let Ok(session) = request.session() {
            session.flash("status", "This product is currently unavailable.");
        }
        return Ok(Redirect::to(format!("/products/{}", product.slug)));
    }

    let requested = input.quantity.max(1);
    let existing = CartItem::query()
        .filter(CartItem::cart_id.eq(cart.id) & CartItem::product_id.eq(product.id))
        .first()
        .await?;
    let current_quantity = existing.as_ref().map(|item| item.quantity).unwrap_or(0);
    let wanted = current_quantity + requested;
    let quantity = wanted.min(product.stock);
    if quantity < wanted
        && let Ok(session) = request.session()
    {
        session.flash(
            "status",
            format!("Only {} left in stock; your cart quantity was adjusted.", product.stock),
        );
    }

    if let Some(mut item) = existing {
        let price = product.price_cents;
        update!(item {
            quantity,
            unit_price_cents: price,
        })
        .await?;
    } else {
        let _ = create!(CartItem {
            cart_id: cart.id,
            product_id: product.id,
            quantity,
            unit_price_cents: product.price_cents,
        })
        .await?;
    }
    Ok(redirect!(products::show, &product))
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

pub async fn update(item: CartItem, input: ValidRequest<UpdateCartItem>) -> laravel::Result<Redirect> {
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
        Some(product) if !product.is_active || product.stock <= 0 => {
            item.delete().await?;
            if let Ok(session) = request.session() {
                session.flash(
                    "status",
                    "This product is no longer available and was removed from your cart.",
                );
            }
        }
        Some(product) => {
            let mut quantity = input.quantity.max(1);
            if quantity > product.stock {
                quantity = product.stock;
                if let Ok(session) = request.session() {
                    session.flash(
                        "status",
                        format!("Only {} available; quantity adjusted.", product.stock),
                    );
                }
            }
            let price = product.price_cents;
            let mut item = item;
            update!(item {
                quantity,
                unit_price_cents: price,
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

pub async fn apply_coupon(input: ValidRequest<ApplyCoupon>) -> laravel::Result<Redirect> {
    let request = input.request();
    let session = request.session()?;
    let code = input.code.trim().to_uppercase();
    if code.is_empty() {
        session.put("coupon_code", String::new());
        session.flash("status", "Enter a coupon code.");
        return Ok(Redirect::to("/cart"));
    }

    let cart = current_cart(request).await?;
    let validated = validated_cart(cart.id).await?;
    let subtotal = validated.subtotal_cents;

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
