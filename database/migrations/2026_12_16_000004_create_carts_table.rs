use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("carts", |table| {
            table.id();
            table.big_integer("user_id").nullable().index();
            table.string("session_id").nullable().index();
            table.string("currency").length(3).default("USD");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("cart_items", |table| {
            table.id();
            table.foreign_id("cart_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.integer("quantity");
            table.integer("unit_price_cents");
            table.timestamps();

            table.index(["cart_id", "product_id"]);
        })
        .await
}
