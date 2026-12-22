use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("inventory_sources", |table| {
            table.id();
            table.string("name");
            table.string("code").unique();
            table.text("address").nullable();
            table.string("country").nullable();
            // Lower priority reserves first.
            table.integer("priority").default(0);
            table.boolean("is_default").default(false);
            table.boolean("is_active").default(true);
            table.timestamps();
            table.index(["is_active", "priority"]);
        })
        .await?;

    tx.schema()
        .create("inventory_source_channels", |table| {
            table.id();
            table
                .foreign_id("inventory_source_id")
                .constrained()
                .cascade_on_delete();
            table.foreign_id("channel_id").constrained().cascade_on_delete();
            table.timestamps();
            table.index(["inventory_source_id", "channel_id"]);
        })
        .await?;

    tx.schema()
        .create("inventory_items", |table| {
            table.id();
            table
                .foreign_id("inventory_source_id")
                .constrained()
                .cascade_on_delete();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table
                .foreign_id("variant_id")
                .nullable()
                .references("product_variants")
                .cascade_on_delete();
            // On-hand units; available = quantity - reserved. The product /
            // variant `stock` columns mirror total available across sources.
            table.integer("quantity").default(0);
            table.integer("reserved").default(0);
            table.timestamps();
            table.index(["product_id", "variant_id"]);
            table.index(["inventory_source_id", "product_id"]);
        })
        .await?;

    tx.schema()
        .create("inventory_reservations", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table
                .foreign_id("order_item_id")
                .nullable()
                .references("order_items")
                .null_on_delete();
            table
                .foreign_id("inventory_item_id")
                .constrained()
                .cascade_on_delete();
            table.big_integer("product_id").index();
            table.big_integer("variant_id").nullable().index();
            table.integer("quantity");
            // reserved | released | deducted | expired
            table.string("status").default("reserved");
            table.timestamp("expires_at").nullable();
            table.timestamps();
            table.index(["order_id", "status"]);
            table.index(["status", "expires_at"]);
        })
        .await?;

    tx.schema()
        .create("stock_movements", |table| {
            table.id();
            // Plain references (no FK) so the ledger survives product,
            // variant and source deletion.
            table.big_integer("inventory_item_id").nullable().index();
            table.big_integer("inventory_source_id").nullable().index();
            table.big_integer("product_id").nullable().index();
            table.big_integer("variant_id").nullable().index();
            table.big_integer("order_id").nullable().index();
            // reserve | release | deduct | adjust | transfer_in | transfer_out
            table.string("kind");
            table.integer("quantity");
            table.string("reason").nullable();
            table.timestamps();
            table.index(["kind", "created_at"]);
        })
        .await?;

    tx.schema()
        .alter("products", |table| {
            table.integer("low_stock_threshold").default(5);
            // deny | allow | notify
            table.string("backorder_policy").default("deny");
        })
        .await?;

    // Seed the default source and move existing stock into it, so selling
    // behaviour is unchanged on upgrade.
    tx.query(
        "INSERT INTO inventory_sources (name, code, priority, is_default, is_active, created_at, updated_at) \
         VALUES ('Default warehouse', 'default', 0, TRUE, TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
    )
    .statement()
    .await?;
    tx.query(
        "INSERT INTO inventory_items (inventory_source_id, product_id, variant_id, quantity, reserved, created_at, updated_at) \
         SELECT s.id, p.id, NULL, p.stock, 0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP \
         FROM products p CROSS JOIN inventory_sources s WHERE s.code = 'default'",
    )
    .statement()
    .await?;
    tx.query(
        "INSERT INTO inventory_items (inventory_source_id, product_id, variant_id, quantity, reserved, created_at, updated_at) \
         SELECT s.id, v.product_id, v.id, v.stock, 0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP \
         FROM product_variants v CROSS JOIN inventory_sources s WHERE s.code = 'default'",
    )
    .statement()
    .await?;
    Ok(())
}
