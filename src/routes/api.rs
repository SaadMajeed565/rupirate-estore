use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use rupirate::sanctum::{CheckAbilities, SanctumGuard};
use serde_json::json;

use crate::http::handlers::{api, mcp};
use crate::models::User;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    // MCP agent tools (JSON-RPC 2.0); auth is the sanctum bearer
    // token checked inside the handler per tool.
    route
        .middleware(Throttle::per_minute(120).bucket("mcp"))
        .group(|route| {
            route.post("/mcp", mcp::handle);
        });

    // REST API v1. Framework Throttle buckets: storefront 120/min per
    // client (per token user once authenticated), admin 300/min.
    route
        .prefix("/v1")
        .middleware(Throttle::per_minute(120).bucket("api-v1"))
        .group(|route| {
            // Storefront (optional bearer token for group/rule pricing).
            route.get("/products", api::products_index);
            route.get("/products/{slug}", api::products_show);
            route.get("/categories", api::categories_index);
            route.get("/categories/{slug}", api::categories_show);
            route.post("/cart", api::cart_create);
            route.get("/cart", api::cart_show);
            route.post("/cart/items", api::cart_add_item);
            route.patch("/cart/items/{item_id}", api::cart_update_item);
            route.delete("/cart/items/{item_id}", api::cart_remove_item);
            route.delete("/cart", api::cart_clear);
            route.post("/checkout/quote", api::checkout_quote);
            route.post("/checkout/orders", api::checkout_store);

            // Authenticated customer + admin (sanctum bearer tokens).
            route
                .middleware(Authenticate::via::<SanctumGuard<User>>())
                .middleware(Throttle::per_minute(300).bucket("api-v1-auth"))
                .group(|route| {
                    route.get("/orders", api::orders_index);
                    route.get("/orders/{order_id}", api::orders_show);

                    route.prefix("/admin").group(|route| {
                        route.middleware(CheckAbilities::new(["products:read"])).group(|route| {
                            route.get("/products", api::admin_products_index);
                            route.get("/products/{product_id}", api::admin_products_show);
                        });
                        route
                            .middleware(CheckAbilities::new(["products:write"]))
                            .group(|route| {
                                route.post("/products", api::admin_products_store);
                                route.put("/products/{product_id}", api::admin_products_update);
                                route.patch("/products/{product_id}", api::admin_products_update);
                                route.delete("/products/{product_id}", api::admin_products_destroy);
                            });
                        route
                            .middleware(CheckAbilities::new(["categories:read"]))
                            .group(|route| {
                                route.get("/categories", api::admin_categories_index);
                                route.get("/categories/{category_id}", api::admin_categories_show);
                            });
                        route
                            .middleware(CheckAbilities::new(["categories:write"]))
                            .group(|route| {
                                route.post("/categories", api::admin_categories_store);
                                route.put("/categories/{category_id}", api::admin_categories_update);
                                route.patch("/categories/{category_id}", api::admin_categories_update);
                                route.delete("/categories/{category_id}", api::admin_categories_destroy);
                            });
                        route.middleware(CheckAbilities::new(["orders:read"])).group(|route| {
                            route.get("/orders", api::admin_orders_index);
                            route.get("/orders/{order_id}", api::admin_orders_show);
                        });
                        route.middleware(CheckAbilities::new(["orders:write"])).group(|route| {
                            route.patch("/orders/{order_id}", api::admin_orders_update);
                            route.put("/orders/{order_id}", api::admin_orders_update);
                        });
                        route
                            .middleware(CheckAbilities::new(["customers:read"]))
                            .group(|route| {
                                route.get("/customers", api::admin_customers_index);
                                route.get("/customers/{customer_id}", api::admin_customers_show);
                            });
                        route
                            .middleware(CheckAbilities::new(["customers:write"]))
                            .group(|route| {
                                route.patch("/customers/{customer_id}", api::admin_customers_update);
                                route.put("/customers/{customer_id}", api::admin_customers_update);
                            });
                        route
                            .middleware(CheckAbilities::new(["inventory:read"]))
                            .group(|route| {
                                route.get("/inventory", api::admin_inventory_index);
                                route.get("/inventory/sources", api::admin_inventory_sources);
                            });
                        route
                            .middleware(CheckAbilities::new(["inventory:write"]))
                            .group(|route| {
                                route.post("/inventory/adjust", api::admin_inventory_adjust);
                            });
                    });
                });
        });
}
