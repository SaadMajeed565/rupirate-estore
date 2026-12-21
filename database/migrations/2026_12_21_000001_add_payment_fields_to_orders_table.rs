use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            table.string("coupon_code").nullable();
            table.integer("discount_cents").default(0);
            table.timestamp("paid_at").nullable();
            table.boolean("stock_released").default(false);
            table.timestamp("confirmation_sent_at").nullable();
            table.index("stripe_checkout_session_id");
        })
        .await
}
