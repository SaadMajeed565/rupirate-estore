use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sales_sequences", |table| {
            table.id();
            table.string("name").unique();
            table.big_integer("last_value").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("invoices", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table.string("number").unique();
            // unpaid | paid | partially_refunded | refunded | void
            table.string("status").default("unpaid");
            table.string("currency").default("USD");
            table.big_integer("subtotal_cents").default(0);
            table.big_integer("discount_cents").default(0);
            table.big_integer("shipping_cents").default(0);
            table.big_integer("tax_cents").default(0);
            table.boolean("tax_inclusive").default(false);
            table.big_integer("total_cents").default(0);
            table.big_integer("paid_cents").default(0);
            table.big_integer("refunded_cents").default(0);
            table.timestamp("issued_at").nullable();
            table.timestamp("paid_at").nullable();
            table.timestamp("emailed_at").nullable();
            table.timestamps();
            table.index(["order_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("invoice_items", |table| {
            table.id();
            table.foreign_id("invoice_id").constrained().cascade_on_delete();
            table
                .foreign_id("order_item_id")
                .nullable()
                .references("order_items")
                .null_on_delete();
            table.string("name");
            table.string("sku").nullable();
            table.integer("quantity");
            table.big_integer("unit_price_cents");
            table.big_integer("line_total_cents");
            table.big_integer("tax_cents").default(0);
            table.timestamps();
            table.index(["invoice_id"]);
        })
        .await?;

    tx.schema()
        .create("shipments", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table.string("number").unique();
            // pending | shipped | delivered | cancelled
            table.string("status").default("pending");
            table.string("carrier").nullable();
            table.string("tracking_number").nullable();
            table.timestamp("shipped_at").nullable();
            table.timestamp("delivered_at").nullable();
            table.text("notes").nullable();
            table.timestamps();
            table.index(["order_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("shipment_items", |table| {
            table.id();
            table.foreign_id("shipment_id").constrained().cascade_on_delete();
            table.foreign_id("order_item_id").references("order_items").cascade_on_delete();
            table.integer("quantity");
            table.timestamps();
            table.index(["shipment_id", "order_item_id"]);
        })
        .await?;

    tx.schema()
        .create("return_requests", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table.big_integer("user_id").nullable().index();
            table.string("number").unique();
            // requested | approved | rejected | received | refunded | closed
            table.string("status").default("requested");
            table.text("reason");
            table.text("admin_note").nullable();
            table.big_integer("refund_id").nullable().index();
            table.big_integer("inventory_source_id").nullable().index();
            table.boolean("restocked").default(false);
            table.timestamps();
            table.index(["order_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("return_items", |table| {
            table.id();
            table.foreign_id("return_request_id").constrained().cascade_on_delete();
            table.foreign_id("order_item_id").references("order_items").cascade_on_delete();
            table.integer("quantity");
            table.string("reason").nullable();
            table.timestamps();
            table.index(["return_request_id", "order_item_id"]);
        })
        .await?;

    tx.schema()
        .create("refunds", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table.big_integer("invoice_id").nullable().index();
            table.big_integer("return_request_id").nullable().index();
            table.string("number").unique();
            // recorded | manual_required | failed
            table.string("status").default("recorded");
            table.big_integer("amount_cents").default(0);
            table.big_integer("shipping_cents").default(0);
            table.big_integer("tax_cents").default(0);
            table.string("currency").default("USD");
            table.string("reason").nullable();
            table.string("method_code").nullable();
            table.string("method_title").nullable();
            table.string("gateway").nullable();
            table.string("gateway_id").nullable();
            table.string("gateway_status").nullable();
            table.boolean("restocked").default(false);
            table.big_integer("inventory_source_id").nullable().index();
            table.timestamps();
            table.index(["order_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("refund_items", |table| {
            table.id();
            table.foreign_id("refund_id").constrained().cascade_on_delete();
            table.foreign_id("order_item_id").references("order_items").cascade_on_delete();
            table.integer("quantity");
            table.big_integer("amount_cents");
            table.big_integer("tax_cents").default(0);
            table.timestamps();
            table.index(["refund_id", "order_item_id"]);
        })
        .await?;

    tx.schema()
        .create("payment_transactions", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table.big_integer("invoice_id").nullable().index();
            table.big_integer("refund_id").nullable().index();
            // payment | capture | refund
            table.string("kind");
            table.string("method_code").nullable();
            table.string("method_title").nullable();
            table.string("gateway").nullable();
            table.string("gateway_id").nullable();
            table.big_integer("amount_cents");
            table.string("currency").default("USD");
            // succeeded | recorded | manual_required | failed
            table.string("status").default("recorded");
            table.string("note").nullable();
            table.timestamps();
            table.index(["order_id", "kind"]);
        })
        .await?;

    tx.schema()
        .create("order_histories", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table.big_integer("user_id").nullable().index();
            // status | comment | system
            table.string("kind").default("system");
            table.string("status").nullable();
            table.string("payment_status").nullable();
            table.text("comment").nullable();
            table.boolean("customer_visible").default(true);
            table.timestamps();
            table.index(["order_id", "created_at"]);
        })
        .await?;

    Ok(())
}
