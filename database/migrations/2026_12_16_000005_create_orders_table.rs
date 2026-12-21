use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.string("number").unique();
            table.big_integer("user_id").nullable().index();
            table.string("customer_name");
            table.string("customer_email");
            table.string("status").default("pending");
            table.string("payment_status").default("unpaid");
            table.string("currency").length(3).default("USD");
            table.integer("subtotal_cents");
            table.integer("shipping_cents").default(0);
            table.integer("total_cents");
            table.text("shipping_address").nullable();
            table.string("stripe_checkout_session_id").nullable();
            table.string("stripe_payment_intent_id").nullable();
            table.string("notes").nullable();
            table.timestamps();

            table.index(["status", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("order_items", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").nullable().constrained().null_on_delete();
            table.string("product_name");
            table.integer("quantity");
            table.integer("unit_price_cents");
            table.integer("line_total_cents");
            table.timestamps();
        })
        .await
}
