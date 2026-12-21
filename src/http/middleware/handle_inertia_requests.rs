use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{Cart, CartItem, StoreSetting};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let cart_count = if let Ok(session) = request.session() {
            let session_id = session.id().to_string();
            let carts = Cart::query()
                .filter(Cart::session_id.eq(session_id))
                .get()
                .await
                .unwrap_or_default();
            if let Some(cart) = carts.into_iter().next() {
                CartItem::query()
                    .filter(CartItem::cart_id.eq(cart.id))
                    .count()
                    .await
                    .unwrap_or(0)
            } else {
                0
            }
        } else {
            0
        };

        let name = StoreSetting::get_or("store_name", &laravel::config().app.name).await;
        let currency = StoreSetting::currency().await;
        let free_shipping_over_cents = StoreSetting::free_shipping_over_cents().await;
        let shipping_flat_cents = StoreSetting::shipping_flat_cents().await;

        Ok(props! {
            name => name,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            currency,
            freeShippingOverCents => free_shipping_over_cents,
            shippingFlatCents => shipping_flat_cents,
            "auth.user" => None::<serde_json::Value>,
            "cart.count" => cart_count,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
