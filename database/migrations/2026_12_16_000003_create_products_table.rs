use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("slug").unique();
            table.text("description").nullable();
            table.integer("price_cents");
            table.integer("compare_at_price_cents").nullable();
            table.integer("stock").default(0);
            table.string("sku").nullable();
            table.string("image_url").nullable();
            table.boolean("is_featured").default(false);
            table.boolean("is_active").default(true);
            table.timestamps();

            table.index(["category_id", "is_active"]);
            table.index(["is_featured", "is_active"]);
        })
        .await
}
