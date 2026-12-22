use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("attribute_families", |table| {
            table.id();
            table.string("name");
            table.string("code").unique();
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("catalog_attributes", |table| {
            table.id();
            table.string("code").unique();
            table.string("name");
            table.string("kind").default("text");
            table.boolean("is_configurable").default(false);
            table.boolean("is_filterable").default(false);
            table.boolean("is_required").default(false);
            table.integer("position").default(0);
            table.timestamps();

            table.index(["is_configurable", "position"]);
        })
        .await?;

    tx.schema()
        .create("attribute_options", |table| {
            table.id();
            table
                .foreign_id("catalog_attribute_id")
                .constrained()
                .cascade_on_delete();
            table.string("label");
            table.string("value");
            table.string("swatch").nullable();
            table.integer("position").default(0);
            table.timestamps();

            table.index(["catalog_attribute_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("attribute_family_attributes", |table| {
            table.id();
            table
                .foreign_id("attribute_family_id")
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("catalog_attribute_id")
                .constrained()
                .cascade_on_delete();
            table.string("group_name").default("General");
            table.integer("position").default(0);
            table.timestamps();

            table.index(["attribute_family_id", "position"]);
        })
        .await?;

    tx.schema()
        .alter("products", |table| {
            table.string("product_type").default("simple");
            table.big_integer("attribute_family_id").nullable().index();
            table.string("meta_title").nullable();
            table.text("meta_description").nullable();
            table.string("meta_keywords").nullable();
            table.integer("weight_grams").nullable();
            table.index(["product_type", "is_active"]);
        })
        .await?;

    tx.schema()
        .create("product_variants", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.string("sku").nullable();
            table.string("name");
            table.integer("price_cents");
            table.integer("compare_at_price_cents").nullable();
            table.integer("stock").default(0);
            table.string("image_url").nullable();
            table.text("options").nullable();
            table.boolean("is_active").default(true);
            table.integer("position").default(0);
            table.timestamps();

            table.index(["product_id", "is_active", "position"]);
        })
        .await?;

    tx.schema()
        .create("product_relations", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table
                .foreign_id("related_product_id")
                .references("products")
                .cascade_on_delete();
            table.string("kind").default("related");
            table.integer("position").default(0);
            table.timestamps();

            table.index(["product_id", "kind", "position"]);
        })
        .await?;

    tx.schema()
        .create("product_components", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table
                .foreign_id("component_product_id")
                .references("products")
                .cascade_on_delete();
            table.string("kind").default("grouped");
            table.integer("quantity").default(1);
            table.boolean("is_required").default(false);
            table.integer("position").default(0);
            table.timestamps();

            table.index(["product_id", "kind", "position"]);
        })
        .await?;

    tx.schema()
        .create("product_downloads", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("url");
            table.integer("downloads_limit").nullable();
            table.integer("position").default(0);
            table.timestamps();

            table.index(["product_id", "position"]);
        })
        .await?;

    tx.schema()
        .alter("cart_items", |table| {
            table.big_integer("variant_id").nullable().index();
            table.string("variant_name").nullable();
        })
        .await?;

    tx.schema()
        .alter("order_items", |table| {
            table.big_integer("variant_id").nullable().index();
            table.string("variant_name").nullable();
            table.string("sku").nullable();
        })
        .await
}
