use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shipping_zones", |table| {
            table.id();
            table.string("name");
            table.string("code").unique();
            table.boolean("is_active").default(true);
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("shipping_zone_regions", |table| {
            table.id();
            table
                .foreign_id("shipping_zone_id")
                .constrained()
                .cascade_on_delete();
            // Blank fields match anything; a region matches when every
            // filled field matches the destination.
            table.string("country").nullable().index();
            table.string("state").nullable();
            table.string("postcode_from").nullable();
            table.string("postcode_to").nullable();
            table.timestamps();
            table.index(["shipping_zone_id", "country"]);
        })
        .await?;

    tx.schema()
        .create("shipping_methods", |table| {
            table.id();
            table.string("code").unique();
            table.string("title");
            table.string("description").nullable();
            // flat | free | weight | per_item | pickup
            table.string("kind").default("flat");
            // Null zone = available everywhere. Plain column (no FK) so a
            // deleted zone leaves methods worldwide only after the admin
            // handler clears the reference explicitly.
            table.big_integer("shipping_zone_id").nullable().index();
            table.integer("amount_cents").default(0);
            table.integer("per_item_cents").default(0);
            table.integer("min_order_cents").nullable();
            table.integer("max_order_cents").nullable();
            table.boolean("is_active").default(true);
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("shipping_rate_tiers", |table| {
            table.id();
            table
                .foreign_id("shipping_method_id")
                .constrained()
                .cascade_on_delete();
            table.integer("min_weight_grams").default(0);
            table.integer("max_weight_grams").nullable();
            table.integer("amount_cents").default(0);
            table.integer("position").default(0);
            table.timestamps();
            table.index(["shipping_method_id", "min_weight_grams"]);
        })
        .await?;

    tx.schema()
        .create("payment_methods", |table| {
            table.id();
            table.string("code").unique();
            table.string("title");
            table.string("description").nullable();
            table.text("instructions").nullable();
            // stripe | manual | cod | paddle
            table.string("kind").default("manual");
            table.boolean("is_enabled").default(false);
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("orders", |table| {
            table.string("shipping_method_code").nullable();
            table.string("shipping_method_title").nullable();
            table.string("payment_method_code").nullable();
            table.string("payment_method_title").nullable();
        })
        .await
}
