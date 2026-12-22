use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Per-channel storefront theme (Phase 6d). Null = inherit the
    // store-wide theme setting.
    tx.schema()
        .alter("channels", |table| {
            table.string("theme_code").nullable();
        })
        .await?;

    Ok(())
}
