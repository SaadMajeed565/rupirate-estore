use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("password_reset_tokens", |table| {
            table.id();
            table.string("email");
            table.string("token");
            table.timestamp("created_at").nullable();
        })
        .await
}
