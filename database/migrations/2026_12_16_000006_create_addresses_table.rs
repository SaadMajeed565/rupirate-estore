use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("addresses", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("phone").nullable();
            table.string("line1");
            table.string("line2").nullable();
            table.string("city");
            table.string("state").nullable();
            table.string("postal_code");
            table.string("country").default("US");
            table.boolean("is_default_shipping").default(false);
            table.boolean("is_default_billing").default(false);
            table.timestamps();
        })
        .await
}
