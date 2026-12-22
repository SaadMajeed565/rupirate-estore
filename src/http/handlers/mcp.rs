//! MCP agent tools (Phase 6d): a Model Context Protocol compatible
//! JSON-RPC 2.0 endpoint at `POST /api/mcp` (streamable-HTTP style,
//! single request/response; no SSE stream).
//!
//! Why not the facade `mcp` feature: adding it pulled a brand-new
//! `rupirate-mcp` crate version into the tree that had never been
//! built in this workspace, and this slice does not introduce an
//! unvetted dependency for a surface the store can serve directly.
//! The wire format here follows MCP (`initialize`, `ping`,
//! `tools/list`, `tools/call`) so MCP clients can connect; swapping
//! in the facade package later only changes transport plumbing.
//!
//! Auth reuses the REST API's sanctum bearer tokens and abilities:
//! catalog tools accept any valid token (the data is storefront
//! public), `order_lookup` is own-orders unless the token belongs to
//! an admin with `orders:read`, and inventory/sales tools require an
//! admin token with the matching read ability. Money is integer
//! cents in the base currency.

use laravel::http::{Response, StatusCode};
use laravel::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use crate::http::handlers::admin::is_admin;
use crate::models::{InventoryItem, Order, OrderItem, Product, ProductVariant, User};

const PROTOCOL_VERSION: &str = "2025-03-26";

struct Caller {
    user: User,
    abilities: Vec<String>,
    admin: bool,
}

impl Caller {
    fn can(&self, ability: &str) -> bool {
        self.abilities.iter().any(|held| held == ability || held == "*")
    }
}

async fn caller(request: &Request) -> Option<Caller> {
    let token = request.bearer_token()?;
    let sanctum = laravel::resolve::<rupirate::sanctum::Sanctum>().await.ok()?;
    let token = sanctum.find_token(token).await.ok().flatten()?;
    if token.tokenable_type != std::any::type_name::<User>() {
        return None;
    }
    let id = token.tokenable_id.parse::<i64>().ok()?;
    let user = User::find(id).await.ok().flatten()?;
    let admin = is_admin(&user).await;
    Some(Caller {
        abilities: token.abilities_list(),
        user,
        admin,
    })
}

fn result(id: &Value, value: Value) -> Response {
    Response::new(Json(json!({ "jsonrpc": "2.0", "id": id, "result": value })))
}

fn rpc_error(id: &Value, code: i64, message: &str) -> Response {
    Response::new(Json(json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message },
    })))
}

fn tool_result(id: &Value, structured: Value) -> Response {
    result(
        id,
        json!({
            "content": [{ "type": "text", "text": structured.to_string() }],
            "structuredContent": structured,
            "isError": false,
        }),
    )
}

fn tool_error(id: &Value, message: &str) -> Response {
    result(
        id,
        json!({
            "content": [{ "type": "text", "text": message }],
            "isError": true,
        }),
    )
}

fn tools_list() -> Value {
    let tool = |name: &str, description: &str, properties: Value, required: Value| {
        json!({
            "name": name,
            "description": description,
            "inputSchema": {
                "type": "object",
                "properties": properties,
                "required": required,
            },
        })
    };
    json!({
        "tools": [
            tool(
                "catalog_search",
                "Search active products by name, slug or SKU. Any valid API token.",
                json!({
                    "query": { "type": "string" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 50 },
                }),
                json!([]),
            ),
            tool(
                "product_detail",
                "Full product detail with variants, by slug or id. Any valid API token.",
                json!({
                    "slug": { "type": "string" },
                    "id": { "type": "integer" },
                }),
                json!([]),
            ),
            tool(
                "order_lookup",
                "Look up an order by number or id. Own orders only, unless admin token with orders:read.",
                json!({
                    "number": { "type": "string" },
                    "id": { "type": "integer" },
                }),
                json!([]),
            ),
            tool(
                "inventory_check",
                "Available stock per product/variant. Admin token with inventory:read.",
                json!({
                    "sku": { "type": "string" },
                    "product_id": { "type": "integer" },
                }),
                json!([]),
            ),
            tool(
                "low_stock_list",
                "Products at or below their low-stock threshold. Admin token with inventory:read.",
                json!({ "limit": { "type": "integer", "minimum": 1, "maximum": 100 } }),
                json!([]),
            ),
            tool(
                "sales_summary",
                "Order counts and revenue (integer cents) for the last N days. Admin token with orders:read.",
                json!({ "days": { "type": "integer", "minimum": 1, "maximum": 365 } }),
                json!([]),
            ),
        ]
    })
}

fn product_json(product: &Product) -> Value {
    json!({
        "id": product.id,
        "name": product.name,
        "slug": product.slug,
        "sku": product.sku,
        "product_type": product.product_type,
        "price_cents": product.price_cents,
        "compare_at_price_cents": product.compare_at_price_cents,
        "stock": product.stock,
        "is_active": product.is_active,
        "is_featured": product.is_featured,
        "seller_id": product.seller_id,
    })
}

async fn catalog_search(args: &Value) -> Value {
    let query = args["query"].as_str().unwrap_or_default().trim().to_string();
    let limit = args["limit"].as_i64().unwrap_or(20).clamp(1, 50) as usize;
    let mut products = Product::query()
        .filter(Product::is_active.eq(true))
        .order_by(Product::name.asc())
        .get()
        .await
        .unwrap_or_default();
    if !query.is_empty() {
        let needle = query.to_lowercase();
        products.retain(|product| {
            product.name.to_lowercase().contains(&needle)
                || product.slug.to_lowercase().contains(&needle)
                || product
                    .sku
                    .as_deref()
                    .is_some_and(|sku| sku.to_lowercase().contains(&needle))
        });
    }
    let total = products.len();
    let items: Vec<Value> = products.iter().take(limit).map(product_json).collect();
    json!({ "query": query, "total": total, "products": items })
}

async fn product_detail(args: &Value) -> Result<Value, String> {
    let product = if let Some(slug) = args["slug"].as_str().filter(|slug| !slug.trim().is_empty()) {
        Product::query()
            .filter(Product::slug.eq(slug.trim().to_string()))
            .first()
            .await
            .ok()
            .flatten()
    } else if let Some(id) = args["id"].as_i64() {
        Product::find(id).await.ok().flatten()
    } else {
        return Err("Pass slug or id.".to_string());
    };
    let Some(product) = product else {
        return Err("Product not found.".to_string());
    };
    let variants = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product.id))
        .order_by(ProductVariant::position.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut value = product_json(&product);
    value["description"] = json!(product.description);
    value["variants"] = Value::Array(
        variants
            .iter()
            .map(|variant| {
                json!({
                    "id": variant.id,
                    "name": variant.name,
                    "sku": variant.sku,
                    "price_cents": variant.price_cents,
                    "stock": variant.stock,
                    "is_active": variant.is_active,
                })
            })
            .collect(),
    );
    Ok(value)
}

async fn order_lookup(caller: &Caller, args: &Value) -> Result<Value, String> {
    let order = if let Some(number) = args["number"].as_str().filter(|n| !n.trim().is_empty()) {
        Order::query()
            .filter(Order::number.eq(number.trim().to_string()))
            .first()
            .await
            .ok()
            .flatten()
    } else if let Some(id) = args["id"].as_i64() {
        Order::find(id).await.ok().flatten()
    } else {
        return Err("Pass number or id.".to_string());
    };
    let Some(order) = order else {
        return Err("Order not found.".to_string());
    };
    let own = order.user_id == Some(caller.user.id) || order.customer_email.eq_ignore_ascii_case(&caller.user.email);
    if !own && !(caller.admin && caller.can("orders:read")) {
        // Same answer as a missing order: never confirm someone
        // else's order exists.
        return Err("Order not found.".to_string());
    }
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .order_by(OrderItem::id.asc())
        .get()
        .await
        .unwrap_or_default();
    Ok(json!({
        "id": order.id,
        "number": order.number,
        "status": order.status,
        "payment_status": order.payment_status,
        "currency": order.currency,
        "subtotal_cents": order.subtotal_cents,
        "shipping_cents": order.shipping_cents,
        "discount_cents": order.discount_cents,
        "tax_cents": order.tax_cents,
        "total_cents": order.total_cents,
        "customer_name": order.customer_name,
        "created_at": order.created_at.to_string(),
        "items": items.iter().map(|item| json!({
            "product_name": item.product_name,
            "variant_name": item.variant_name,
            "sku": item.sku,
            "quantity": item.quantity,
            "unit_price_cents": item.unit_price_cents,
            "line_total_cents": item.line_total_cents,
        })).collect::<Vec<_>>(),
    }))
}

fn require_admin_ability(caller: &Caller, ability: &str) -> Result<(), String> {
    if caller.admin && caller.can(ability) {
        Ok(())
    } else {
        Err(format!(
            "This tool requires an admin API token with the {ability} ability."
        ))
    }
}

async fn inventory_check(args: &Value) -> Result<Value, String> {
    let products = if let Some(id) = args["product_id"].as_i64() {
        Product::find(id).await.ok().flatten().into_iter().collect::<Vec<_>>()
    } else if let Some(sku) = args["sku"].as_str().filter(|sku| !sku.trim().is_empty()) {
        Product::query()
            .filter(Product::sku.eq(Some(sku.trim().to_string())))
            .get()
            .await
            .unwrap_or_default()
    } else {
        return Err("Pass sku or product_id.".to_string());
    };
    if products.is_empty() {
        return Err("Product not found.".to_string());
    }
    let mut rows = Vec::new();
    for product in &products {
        let items = InventoryItem::query()
            .filter(InventoryItem::product_id.eq(product.id))
            .get()
            .await
            .unwrap_or_default();
        let on_hand: i64 = items.iter().map(|item| item.quantity).sum();
        let reserved: i64 = items.iter().map(|item| item.reserved).sum();
        rows.push(json!({
            "product_id": product.id,
            "name": product.name,
            "sku": product.sku,
            "available": product.stock,
            "on_hand": on_hand,
            "reserved": reserved,
            "low_stock_threshold": product.low_stock_threshold,
        }));
    }
    Ok(json!({ "inventory": rows }))
}

async fn low_stock_list(args: &Value) -> Value {
    let limit = args["limit"].as_i64().unwrap_or(50).clamp(1, 100) as usize;
    let mut products = Product::query()
        .filter(Product::is_active.eq(true))
        .get()
        .await
        .unwrap_or_default();
    products.retain(|product| product.product_type == "simple" && product.stock <= product.low_stock_threshold);
    products.sort_by_key(|product| product.stock);
    let total = products.len();
    let items: Vec<Value> = products
        .iter()
        .take(limit)
        .map(|product| {
            json!({
                "product_id": product.id,
                "name": product.name,
                "slug": product.slug,
                "sku": product.sku,
                "stock": product.stock,
                "low_stock_threshold": product.low_stock_threshold,
            })
        })
        .collect();
    json!({ "total": total, "products": items })
}

async fn sales_summary(args: &Value) -> Value {
    let days = args["days"].as_i64().unwrap_or(30).clamp(1, 365);
    let cutoff = laravel::now().minus(days.days()).timestamp();
    let orders: Vec<Order> = Order::query()
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|order| order.created_at >= cutoff)
        .collect();
    let paid: Vec<&Order> = orders
        .iter()
        .filter(|order| order.payment_status == "paid" && order.status != "cancelled")
        .collect();
    json!({
        "days": days,
        "orders": orders.len(),
        "paid_orders": paid.len(),
        "revenue_cents": paid.iter().map(|order| order.total_cents).sum::<i64>(),
        "currency": crate::models::StoreSetting::currency().await,
    })
}

async fn call_tool(caller: &Caller, name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "catalog_search" => Ok(catalog_search(args).await),
        "product_detail" => product_detail(args).await,
        "order_lookup" => order_lookup(caller, args).await,
        "inventory_check" => {
            require_admin_ability(caller, "inventory:read")?;
            inventory_check(args).await
        }
        "low_stock_list" => {
            require_admin_ability(caller, "inventory:read")?;
            Ok(low_stock_list(args).await)
        }
        "sales_summary" => {
            require_admin_ability(caller, "orders:read")?;
            Ok(sales_summary(args).await)
        }
        _ => Err(format!("Unknown tool: {name}")),
    }
}

pub async fn handle(request: Request) -> laravel::Result<Response> {
    let payload: Value = request
        .content()
        .and_then(|bytes| serde_json::from_slice(bytes).ok())
        .unwrap_or_else(|| json!({}));
    let id = payload.get("id").cloned().unwrap_or(Value::Null);
    let method = payload["method"].as_str().unwrap_or_default();

    match method {
        "initialize" => Ok(result(
            &id,
            json!({
                "protocolVersion": payload["params"]["protocolVersion"]
                    .as_str()
                    .unwrap_or(PROTOCOL_VERSION),
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "rupirate-store", "version": env!("CARGO_PKG_VERSION") },
            }),
        )),
        "ping" => Ok(result(&id, json!({}))),
        "notifications/initialized" | "notifications/cancelled" => {
            Ok(Response::new("").with_status(StatusCode::ACCEPTED))
        }
        "tools/list" => {
            if caller(&request).await.is_none() {
                return Ok(rpc_error(&id, -32001, "A valid API bearer token is required."));
            }
            Ok(result(&id, tools_list()))
        }
        "tools/call" => {
            let Some(caller) = caller(&request).await else {
                return Ok(rpc_error(&id, -32001, "A valid API bearer token is required."));
            };
            let name = payload["params"]["name"].as_str().unwrap_or_default();
            let args = payload["params"].get("arguments").cloned().unwrap_or_else(|| json!({}));
            match call_tool(&caller, name, &args).await {
                Ok(structured) => Ok(tool_result(&id, structured)),
                Err(message) => Ok(tool_error(&id, &message)),
            }
        }
        _ => Ok(rpc_error(&id, -32601, &format!("Method not found: {method}"))),
    }
}
