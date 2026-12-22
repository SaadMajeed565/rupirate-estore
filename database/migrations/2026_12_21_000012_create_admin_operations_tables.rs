use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Per-admin notification center rows. One row per recipient so read
    // state is personal; dedupe_key keeps event hooks idempotent.
    tx.schema()
        .create("admin_notifications", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            // new_order | low_stock | return_request | import | backup
            table.string("kind");
            table.string("title");
            table.text("body");
            table.string("url").nullable();
            table.string("dedupe_key").nullable().unique();
            table.timestamp("read_at").nullable();
            table.timestamps();
            table.index(["user_id", "read_at"]);
            table.index(["kind", "created_at"]);
        })
        .await?;

    // Product import runs (sync, dry-run, or queued for large files) with
    // the per-row validation report kept for the admin UI.
    tx.schema()
        .create("import_runs", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("filename");
            table.string("format");
            table.boolean("dry_run").default(false);
            // queued | running | completed | failed
            table.string("status").default("queued");
            table.integer("total_rows").default(0);
            table.integer("created_count").default(0);
            table.integer("updated_count").default(0);
            table.integer("skipped_count").default(0);
            table.integer("error_count").default(0);
            // JSON array of {row, status, message} entries.
            table.text("report").nullable();
            // Private-disk path for queued imports, removed after the run.
            table.string("stored_path").nullable();
            table.timestamps();
            table.index(["status", "created_at"]);
        })
        .await?;

    Ok(())
}
