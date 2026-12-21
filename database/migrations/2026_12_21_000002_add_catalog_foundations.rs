use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("categories", |table| {
            table.integer("parent_id").nullable();
            table.integer("position").default(0);
            table.index("parent_id");
        })
        .await?;

    tx.schema()
        .create("product_images", |table| {
            table.id();
            table.integer("product_id");
            table.text("url");
            table.integer("position").default(0);
            table.timestamps();
            table.index("product_id");
        })
        .await?;

    tx.schema()
        .create("product_attributes", |table| {
            table.id();
            table.integer("product_id");
            table.string("name");
            table.string("value");
            table.integer("position").default(0);
            table.timestamps();
            table.index("product_id");
        })
        .await?;

    tx.schema()
        .create("brands", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.text("description").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("products", |table| {
            table.integer("brand_id").nullable();
            table.index("brand_id");
        })
        .await
}
