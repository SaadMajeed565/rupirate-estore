use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("coupons", |table| {
            table.id();
            table.string("code").unique();
            table.string("kind").default("percent"); // percent | fixed
            table.integer("value").default(0); // percent (0-100) or cents
            table.integer("min_order_cents").default(0);
            table.integer("usage_limit").nullable();
            table.integer("used_count").default(0);
            table.boolean("is_active").default(true);
            table.timestamp("starts_at").nullable();
            table.timestamp("ends_at").nullable();
            table.timestamps();
        })
        .await
}
