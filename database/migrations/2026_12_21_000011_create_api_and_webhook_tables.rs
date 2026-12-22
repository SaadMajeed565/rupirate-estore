use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Guest API carts are addressed by an opaque token instead of a
    // browser session. The token is returned once, at creation.
    tx.schema()
        .alter("carts", |table| {
            table.string("api_token").nullable().unique();
        })
        .await?;

    tx.schema()
        .create("webhook_endpoints", |table| {
            table.id();
            table.string("name");
            table.string("url");
            // Per-endpoint HMAC signing secret. Stored so deliveries can
            // be signed; never returned by the admin UI or the API.
            table.string("secret");
            // JSON array of subscribed event names.
            table.text("events");
            table.boolean("is_active").default(true);
            table.timestamps();
            table.index(["is_active"]);
        })
        .await?;

    tx.schema()
        .create("webhook_deliveries", |table| {
            table.id();
            table
                .foreign_id("webhook_endpoint_id")
                .constrained()
                .cascade_on_delete();
            // Stable id the receiver sees on every attempt (dedupe key).
            table.string("delivery_id").unique();
            table.string("event");
            table.text("payload");
            // queued | delivered | failed
            table.string("status").default("queued");
            table.integer("attempts").default(0);
            table.integer("response_status").nullable();
            table.text("error").nullable();
            table.timestamp("last_attempt_at").nullable();
            table.timestamps();
            table.index(["webhook_endpoint_id", "status"]);
            table.index(["event", "created_at"]);
        })
        .await?;

    Ok(())
}
