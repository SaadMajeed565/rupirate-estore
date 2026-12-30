use laravel::db::Transaction;

/// Auth migration for Laravel Rust 0.7 / rupirate facade 0.7.
///
/// rupirate-sanctum is deprecated: framework personal access tokens
/// supersede it, but both use a `personal_access_tokens` table with
/// incompatible schemas and stored tokens cannot migrate. The old
/// table is renamed to `personal_access_tokens_sanctum_legacy` so its
/// metadata (owner, name, abilities, expiry) stays available while
/// every PAT / API / MCP token is reissued as a framework token;
/// the old tokens stop working the moment this deploys. Drop the
/// legacy table once reissue is done — do not keep dead credential
/// hashes around.
///
/// Fortify 0.4 delegates two-factor to the framework: the old
/// fortify JSON in `users.two_factor` cannot convert into framework
/// encrypted credentials, so it is cleared here. Enrolled users must
/// re-enroll; their old authenticator entry and recovery codes no
/// longer work. Until they re-enroll, their password alone signs
/// them in — schedule admin re-enrollment with the deploy.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("personal_access_tokens").await?
        && !tx
            .schema()
            .has_table("personal_access_tokens_sanctum_legacy")
            .await?
    {
        tx.schema()
            .rename(
                "personal_access_tokens",
                "personal_access_tokens_sanctum_legacy",
            )
            .await?;
    }

    tx.query("UPDATE users SET two_factor = NULL WHERE two_factor IS NOT NULL")
        .statement()
        .await?;

    Ok(())
}
