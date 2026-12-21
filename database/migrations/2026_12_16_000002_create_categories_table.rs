use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.text("description").nullable();
            table.string("image_url").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();

            table.index(["is_active", "name"]);
        })
        .await
}
