use app::inventory::{self, Pool};
use app::models::{
    Category, InventoryItem, InventoryReservation, Invoice, Order, OrderHistory, OrderItem, PaymentTransaction,
    Product, Refund, ReturnRequest, Shipment, StoreSetting, User,
};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn make_user(role: &str) -> User {
    let user = User::factory().create().await.unwrap();
    User::query()
        .filter(User::id.eq(user.id))
        .update()
        .role(role.to_string())
        .await
        .unwrap();
    User::find(user.id).await.unwrap().unwrap()
}

async fn make_product(slug: &str, stock: i64, price_cents: i64) -> Product {
    let category = create!(Category {
        parent_id: None::<i64>,
        name: format!("Cat {slug}"),
        slug: format!("cat-{slug}"),
        description: None::<String>,
        image_url: None::<String>,
        position: 0_i64,
        is_active: true,
    })
    .await
    .unwrap();
    create!(Product {
        category_id: category.id,
        brand_id: None::<i64>,
        product_type: "simple".to_string(),
        attribute_family_id: None::<i64>,
        name: slug.replace('-', " "),
        slug: slug.to_string(),
        description: Some("A product".to_string()),
        price_cents,
        compare_at_price_cents: None::<i64>,
        stock,
        sku: Some(format!("SKU-{slug}")),
        image_url: None::<String>,
        meta_title: None::<String>,
        meta_description: None::<String>,
        meta_keywords: None::<String>,
        weight_grams: Some(100_i64),
        low_stock_threshold: 0_i64,
        backorder_policy: "deny".to_string(),
        is_featured: false,
        is_active: true,
    })
    .await
    .unwrap()
}

async fn checkout(app: &Application, customer: &User, product: &Product, quantity: i64, payment: &str) -> Order {
    let add = app
        .post("/cart")
        .acting_as(customer)
        .form([
            ("product_id", product.id.to_string()),
            ("quantity", quantity.to_string()),
        ])
        .await;
    app.post("/checkout")
        .acting_as(customer)
        .with_cookies_from(&add)
        .form([
            ("name", customer.name.clone()),
            ("email", customer.email.clone()),
            ("use_saved_address", "0".to_string()),
            ("line1", "1 Main St".to_string()),
            ("city", "Austin".to_string()),
            ("postal_code", "78701".to_string()),
            ("country", "US".to_string()),
            ("payment_method", payment.to_string()),
        ])
        .await
        .assert_redirect_contains("/checkout/thanks?order=RS-");
    Order::query()
        .order_by(Order::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap()
}

async fn mark_paid(app: &Application, admin: &User, order: &Order) {
    app.post(format!("/admin/orders/{}", order.id))
        .acting_as(admin)
        .form([("status", "processing"), ("payment_status", "paid"), ("notes", "")])
        .await
        .assert_redirect_to(format!("/admin/orders/{}", order.id));
}

async fn only_item(order_id: i64) -> OrderItem {
    OrderItem::query()
        .filter(OrderItem::order_id.eq(order_id))
        .first()
        .await
        .unwrap()
        .unwrap()
}

async fn on_hand(product_id: i64) -> i64 {
    InventoryItem::query()
        .filter(InventoryItem::product_id.eq(product_id))
        .get()
        .await
        .unwrap()
        .iter()
        .map(|item| item.quantity)
        .sum()
}

#[laravel::test]
async fn payment_generates_invoice_ledger_history_and_pdf(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let product = make_product("invoice-widget", 10, 2000).await;
    let fake = mail::fake();
    let order = checkout(&app, &customer, &product, 2, "bank_transfer").await;
    assert_eq!(order.payment_status, "unpaid");
    assert_eq!(Invoice::query().count().await.unwrap(), 0);

    // Admin can invoice an offline order before payment.
    app.post(format!("/admin/orders/{}/invoices", order.id))
        .acting_as(&admin)
        .form([("send_email", "1")])
        .await
        .assert_redirect_to(format!("/admin/orders/{}", order.id));
    let invoice = Invoice::query().first().await.unwrap().unwrap();
    assert_eq!(invoice.number, "INV-000001");
    assert_eq!(invoice.status, "unpaid");
    assert_eq!(invoice.total_cents, order.total_cents);
    fake.assert_sent_to::<app::mail::InvoiceEmail>(&customer.email);

    mark_paid(&app, &admin, &order).await;
    // Idempotent: paying again creates no second invoice or ledger row.
    mark_paid(&app, &admin, &order).await;
    assert_eq!(Invoice::query().count().await.unwrap(), 1);
    let invoice = Invoice::find(invoice.id).await.unwrap().unwrap();
    assert_eq!(invoice.status, "paid");
    assert_eq!(invoice.paid_cents, order.total_cents);

    let transactions = PaymentTransaction::query()
        .filter(PaymentTransaction::order_id.eq(order.id))
        .get()
        .await
        .unwrap();
    assert_eq!(transactions.len(), 1);
    assert_eq!(transactions[0].kind, "payment");
    assert_eq!(transactions[0].amount_cents, order.total_cents);
    assert_eq!(transactions[0].invoice_id, Some(invoice.id));

    let history = OrderHistory::query()
        .filter(OrderHistory::order_id.eq(order.id))
        .get()
        .await
        .unwrap();
    assert!(
        history
            .iter()
            .any(|row| row.comment.as_deref().unwrap_or("").contains("placed"))
    );
    assert!(
        history
            .iter()
            .any(|row| row.comment.as_deref().unwrap_or("").contains("INV-000001"))
    );
    assert!(history.iter().any(|row| row.payment_status.as_deref() == Some("paid")));

    let view = app
        .get(format!("/account/orders/{}/invoices/{}", order.id, invoice.id))
        .acting_as(&customer)
        .await;
    view.assert_ok();
    assert!(view.text().contains("INV-000001"));

    let pdf = app
        .get(format!("/admin/orders/{}/invoices/{}/pdf", order.id, invoice.id))
        .acting_as(&admin)
        .await;
    pdf.assert_ok();
    pdf.assert_header_contains("content-type", "application/pdf");
    assert!(pdf.bytes().starts_with(b"%PDF"), "invoice download is a real PDF");

    // Another customer cannot read the invoice.
    let stranger = make_user("customer").await;
    app.get(format!("/account/orders/{}/invoices/{}", order.id, invoice.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
}

#[laravel::test]
async fn partial_shipment_refund_and_return_reconcile_stock_and_money(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let product = make_product("ops-widget", 10, 2000).await;
    let fake = mail::fake();
    let order = checkout(&app, &customer, &product, 3, "bank_transfer").await;
    let item = only_item(order.id).await;
    mark_paid(&app, &admin, &order).await;
    assert_eq!(on_hand(product.id).await, 7, "payment deducted all 3");

    // Ship 1 of 3: partially shipped, no second stock deduction.
    app.post(format!("/admin/orders/{}/shipments", order.id))
        .acting_as(&admin)
        .form([
            ("carrier", "DHL".to_string()),
            ("tracking_number", "TRK-1".to_string()),
            ("mark_shipped", "1".to_string()),
            ("items[0][order_item_id]", item.id.to_string()),
            ("items[0][quantity]", "1".to_string()),
        ])
        .await
        .assert_redirect_to(format!("/admin/orders/{}", order.id));
    let order = Order::find(order.id).await.unwrap().unwrap();
    assert_eq!(order.status, "partially_shipped");
    assert_eq!(on_hand(product.id).await, 7);
    fake.assert_sent_to::<app::mail::SalesUpdate>(&customer.email);

    // Over-shipping is rejected.
    let rejected = app
        .post(format!("/admin/orders/{}/shipments", order.id))
        .acting_as(&admin)
        .form([
            ("mark_shipped", "1".to_string()),
            ("items[0][order_item_id]", item.id.to_string()),
            ("items[0][quantity]", "3".to_string()),
        ])
        .await;
    rejected.assert_redirect();
    assert_eq!(Shipment::query().count().await.unwrap(), 1);

    // Ship the rest, then deliver both: completed.
    app.post(format!("/admin/orders/{}/shipments", order.id))
        .acting_as(&admin)
        .form([
            ("carrier", "DHL".to_string()),
            ("tracking_number", "TRK-2".to_string()),
            ("mark_shipped", "1".to_string()),
            ("items[0][order_item_id]", item.id.to_string()),
            ("items[0][quantity]", "2".to_string()),
        ])
        .await
        .assert_redirect_to(format!("/admin/orders/{}", order.id));
    assert_eq!(Order::find(order.id).await.unwrap().unwrap().status, "shipped");
    for shipment in Shipment::query().order_by(Shipment::id.asc()).get().await.unwrap() {
        app.post(format!("/admin/orders/{}/shipments/{}", order.id, shipment.id))
            .acting_as(&admin)
            .form([("status", "delivered")])
            .await
            .assert_redirect_to(format!("/admin/orders/{}", order.id));
    }
    assert_eq!(Order::find(order.id).await.unwrap().unwrap().status, "completed");
    assert_eq!(on_hand(product.id).await, 7);

    // Refund 1 with restock + shipping adjustment.
    let source = inventory::ensure_default_source().await.unwrap();
    app.post(format!("/admin/orders/{}/refunds", order.id))
        .acting_as(&admin)
        .form([
            ("items[0][order_item_id]", item.id.to_string()),
            ("items[0][quantity]", "1".to_string()),
            ("shipping_cents", "100".to_string()),
            ("tax_cents", "0".to_string()),
            ("reason", "damaged".to_string()),
            ("restock", "1".to_string()),
            ("inventory_source_id", source.id.to_string()),
        ])
        .await
        .assert_redirect_to(format!("/admin/orders/{}", order.id));
    let refund = Refund::query().first().await.unwrap().unwrap();
    assert_eq!(refund.number, "REF-000001");
    assert_eq!(refund.amount_cents, 2100);
    assert_eq!(on_hand(product.id).await, 8, "refund restocked 1");
    let order = Order::find(order.id).await.unwrap().unwrap();
    assert_eq!(order.payment_status, "partially_refunded");
    let invoice = Invoice::query().first().await.unwrap().unwrap();
    assert_eq!(invoice.refunded_cents, 2100);
    assert_eq!(invoice.status, "partially_refunded");

    // Customer returns another unit; receive restocks, refund does not double-restock.
    app.post(format!("/account/orders/{}/returns", order.id))
        .acting_as(&customer)
        .form([
            ("reason", "wrong size".to_string()),
            ("items[0][order_item_id]", item.id.to_string()),
            ("items[0][quantity]", "1".to_string()),
        ])
        .await
        .assert_redirect_to(format!("/account/orders/{}", order.id));
    let request = ReturnRequest::query().first().await.unwrap().unwrap();
    assert_eq!(request.number, "RMA-000001");
    assert_eq!(request.status, "requested");

    for status in ["approved", "received"] {
        app.post(format!("/admin/orders/{}/returns/{}", order.id, request.id))
            .acting_as(&admin)
            .form([
                ("status", status.to_string()),
                ("restock", "1".to_string()),
                ("inventory_source_id", source.id.to_string()),
            ])
            .await
            .assert_redirect_to(format!("/admin/orders/{}", order.id));
    }
    assert_eq!(on_hand(product.id).await, 9, "return receipt restocked 1");

    app.post(format!("/admin/orders/{}/returns/{}", order.id, request.id))
        .acting_as(&admin)
        .form([
            ("status", "refunded".to_string()),
            ("restock", "1".to_string()),
            ("inventory_source_id", source.id.to_string()),
        ])
        .await
        .assert_redirect_to(format!("/admin/orders/{}", order.id));
    assert_eq!(on_hand(product.id).await, 9, "no double restock on return refund");
    let request = ReturnRequest::find(request.id).await.unwrap().unwrap();
    assert_eq!(request.status, "refunded");
    assert!(request.refund_id.is_some());
    assert_eq!(Refund::query().count().await.unwrap(), 2);
    let refund_total: i64 = Refund::query()
        .get()
        .await
        .unwrap()
        .iter()
        .map(|row| row.amount_cents)
        .sum();
    assert_eq!(refund_total, 4100);
    let refund_txns = PaymentTransaction::query()
        .filter(PaymentTransaction::order_id.eq(order.id) & PaymentTransaction::kind.eq("refund".to_string()))
        .count()
        .await
        .unwrap();
    assert_eq!(refund_txns, 2);

    // Internal comment stays hidden from the customer workspace.
    app.post(format!("/admin/orders/{}/comments", order.id))
        .acting_as(&admin)
        .form([("comment", "internal note"), ("customer_visible", "0")])
        .await
        .assert_redirect_to(format!("/admin/orders/{}", order.id));
    app.post(format!("/admin/orders/{}/comments", order.id))
        .acting_as(&admin)
        .form([("comment", "thanks for shopping"), ("customer_visible", "1")])
        .await
        .assert_redirect_to(format!("/admin/orders/{}", order.id));
    let customer_view = app
        .get(format!("/account/orders/{}", order.id))
        .acting_as(&customer)
        .await;
    customer_view.assert_ok();
    let body = customer_view.text();
    assert!(body.contains("thanks for shopping"));
    assert!(!body.contains("internal note"));
}

#[laravel::test]
async fn cod_shipment_before_payment_deducts_once_and_offline_ttl_applies(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let product = make_product("cod-widget", 10, 2000).await;
    let _fake = mail::fake();
    StoreSetting::set("offline_reservation_ttl_hours", "240").await.unwrap();
    StoreSetting::set("reservation_ttl_hours", "24").await.unwrap();
    assert_eq!(inventory::reservation_ttl_hours(true).await, 240);
    assert_eq!(inventory::reservation_ttl_hours(false).await, 24);

    let order = checkout(&app, &customer, &product, 4, "cod").await;
    let item = only_item(order.id).await;
    let reservation = InventoryReservation::query()
        .filter(InventoryReservation::order_id.eq(order.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    let hours = (reservation.expires_at.unwrap().as_second() - laravel::now().timestamp().as_second()) / 3600;
    assert!((239..=240).contains(&hours), "offline TTL applied, got {hours}h");
    assert_eq!(on_hand(product.id).await, 10, "reserved, not deducted");
    assert_eq!(inventory::available(Pool::product(product.id)).await.unwrap(), 6);

    // Ship 1 before payment: that unit leaves on-hand, 3 stay reserved.
    app.post(format!("/admin/orders/{}/shipments", order.id))
        .acting_as(&admin)
        .form([
            ("mark_shipped", "1".to_string()),
            ("items[0][order_item_id]", item.id.to_string()),
            ("items[0][quantity]", "1".to_string()),
        ])
        .await
        .assert_redirect_to(format!("/admin/orders/{}", order.id));
    assert_eq!(on_hand(product.id).await, 9);
    assert_eq!(inventory::available(Pool::product(product.id)).await.unwrap(), 6);

    // Payment deducts only the remaining 3 reserved units.
    mark_paid(&app, &admin, &order).await;
    assert_eq!(on_hand(product.id).await, 6);
    assert_eq!(inventory::available(Pool::product(product.id)).await.unwrap(), 6);
    assert_eq!(Product::find(product.id).await.unwrap().unwrap().stock, 6);
}
