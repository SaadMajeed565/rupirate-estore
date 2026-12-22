use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("locales", |table| {
            table.id();
            table.string("code").unique();
            table.string("name");
            table.string("direction").default("ltr");
            table.boolean("is_default").default(false);
            table.boolean("is_active").default(true);
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("currencies", |table| {
            table.id();
            table.string("code").unique();
            table.string("name");
            table.string("symbol");
            // Decimal text, e.g. "0.92": units of this currency per 1 base unit.
            // Parsed exactly by rupirate-money; never a float.
            table.string("exchange_rate").default("1");
            table.boolean("is_base").default(false);
            table.boolean("is_active").default(true);
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("channels", |table| {
            table.id();
            table.string("name");
            table.string("code").unique();
            table.string("hostname").nullable().index();
            table.string("default_locale_code").nullable();
            table.string("default_currency_code").nullable();
            table.big_integer("root_category_id").nullable().index();
            table.boolean("is_default").default(false);
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("channel_products", |table| {
            table.id();
            table.foreign_id("channel_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.timestamps();
            table.index(["channel_id", "product_id"]);
            table.index(["product_id", "channel_id"]);
        })
        .await?;

    tx.schema()
        .create("channel_categories", |table| {
            table.id();
            table.foreign_id("channel_id").constrained().cascade_on_delete();
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.timestamps();
            table.index(["channel_id", "category_id"]);
            table.index(["category_id", "channel_id"]);
        })
        .await?;

    tx.schema()
        .create("product_translations", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.string("locale_code").index();
            table.string("name").nullable();
            table.text("description").nullable();
            table.timestamps();
            table.index(["product_id", "locale_code"]);
        })
        .await?;

    tx.schema()
        .create("category_translations", |table| {
            table.id();
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.string("locale_code").index();
            table.string("name").nullable();
            table.text("description").nullable();
            table.timestamps();
            table.index(["category_id", "locale_code"]);
        })
        .await?;

    tx.schema()
        .create("tax_categories", |table| {
            table.id();
            table.string("name");
            table.string("code").unique();
            table.string("description").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("tax_rates", |table| {
            table.id();
            table.foreign_id("tax_category_id").constrained().cascade_on_delete();
            table.string("name");
            // 825 = 8.25%. Integer basis points; never a float.
            table.integer("percent_basis_points").default(0);
            table.string("country").nullable().index();
            table.string("state").nullable();
            table.string("postcode").nullable();
            table.boolean("is_active").default(true);
            table.integer("position").default(0);
            table.timestamps();
            table.index(["tax_category_id", "country", "position"]);
        })
        .await?;

    tx.schema()
        .alter("products", |table| {
            table.big_integer("tax_category_id").nullable().index();
        })
        .await?;

    tx.schema()
        .alter("carts", |table| {
            table.string("exchange_rate").nullable();
        })
        .await?;

    tx.schema()
        .alter("orders", |table| {
            table.integer("tax_cents").default(0);
            table.boolean("tax_inclusive").default(false);
            table.string("display_currency").nullable();
            table.string("exchange_rate").nullable();
            table.integer("display_subtotal_cents").nullable();
            table.integer("display_tax_cents").nullable();
            table.integer("display_total_cents").nullable();
            table.big_integer("channel_id").nullable().index();
            table.string("locale_code").nullable();
        })
        .await?;

    tx.schema()
        .alter("order_items", |table| {
            table.integer("tax_cents").default(0);
            table.integer("tax_rate_basis_points").nullable();
        })
        .await
}
