use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("download_entitlements", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table.big_integer("order_item_id").nullable().index();
            table.big_integer("user_id").nullable().index();
            table.string("customer_email");
            table.big_integer("product_id").nullable().index();
            table.big_integer("product_download_id").nullable().index();
            table.string("name");
            table.string("url");
            table.integer("downloads_limit").nullable();
            table.integer("downloads_used").default(0);
            table.timestamps();

            table.index(["order_id", "product_download_id"]);
            table.index(["customer_email", "created_at"]);
        })
        .await
}
