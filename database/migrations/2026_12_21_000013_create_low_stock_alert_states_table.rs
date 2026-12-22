use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Once-per-crossing low-stock alerts: one row per stock pool
    // (product, or product + variant; variant_id 0 = the product pool).
    // `alerted` flips on when availability crosses to/below the threshold
    // and resets when it recovers above it, so admins get one alert per
    // crossing instead of one per stock mutation.
    tx.schema()
        .create("low_stock_alert_states", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.integer("variant_id").default(0);
            table.boolean("alerted").default(false);
            table.timestamps();
            table.unique(["product_id", "variant_id"]);
        })
        .await?;

    Ok(())
}
