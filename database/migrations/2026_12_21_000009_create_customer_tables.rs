use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customer_groups", |table| {
            table.id();
            table.string("name");
            table.string("code").unique();
            table.text("description").nullable();
            table.boolean("is_default").default(false);
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("group_prices", |table| {
            table.id();
            table
                .foreign_id("customer_group_id")
                .references("customer_groups")
                .cascade_on_delete();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            // percent | fixed
            table.string("kind").default("percent");
            table.integer("percent_basis_points").nullable();
            table.big_integer("price_cents").nullable();
            table.timestamps();
            table.unique(["customer_group_id", "product_id"]);
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            table.big_integer("customer_group_id").nullable().index();
            table.string("password").nullable().change();
            table.string("provider").nullable();
            table.string("provider_id").nullable();
            table.text("two_factor").nullable();
            table.timestamp("anonymized_at").nullable();
            table.unique(["provider", "provider_id"]);
        })
        .await?;

    tx.schema()
        .create("wishlist_items", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table
                .foreign_id("variant_id")
                .nullable()
                .references("product_variants")
                .null_on_delete();
            table.timestamps();
            table.index(["user_id", "product_id"]);
        })
        .await?;

    tx.schema()
        .create("compare_items", |table| {
            table.id();
            table.big_integer("user_id").nullable().index();
            table.string("session_id").nullable().index();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.timestamps();
            table.index(["session_id", "product_id"]);
            table.index(["user_id", "product_id"]);
        })
        .await?;

    tx.schema()
        .create("product_reviews", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.big_integer("user_id").nullable().index();
            table.string("author_name");
            table.integer("rating");
            table.string("title").nullable();
            table.text("body");
            // pending | approved | rejected
            table.string("status").default("pending");
            table.boolean("is_verified_purchase").default(false);
            table.integer("helpful_count").default(0);
            table.timestamps();
            table.index(["product_id", "status"]);
            table.index(["status", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("review_helpful_votes", |table| {
            table.id();
            table
                .foreign_id("product_review_id")
                .references("product_reviews")
                .cascade_on_delete();
            table.big_integer("user_id").nullable().index();
            table.string("session_id").nullable().index();
            table.timestamps();
            table.index(["product_review_id", "user_id"]);
            table.index(["product_review_id", "session_id"]);
        })
        .await?;

    tx.schema()
        .alter("addresses", |table| {
            table.string("label").nullable();
        })
        .await?;

    tx.schema()
        .create("account_deletion_requests", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.text("reason").nullable();
            // pending | approved | rejected
            table.string("status").default("pending");
            table.big_integer("reviewed_by").nullable();
            table.timestamp("reviewed_at").nullable();
            table.timestamps();
            table.index(["status", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("cookie_consents", |table| {
            table.id();
            table.big_integer("user_id").nullable().index();
            table.string("session_id").nullable().index();
            table.boolean("analytics").default(false);
            table.boolean("marketing").default(false);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("orders", |table| {
            table.big_integer("customer_group_id").nullable().index();
            table.string("customer_group_code").nullable();
        })
        .await?;

    tx.schema()
        .alter("order_items", |table| {
            table.big_integer("original_unit_price_cents").nullable();
        })
        .await
}
