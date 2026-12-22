use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("price_rules", |table| {
            table.id();
            // catalog | cart
            table.string("kind").default("cart");
            table.string("name");
            table.text("description").nullable();
            table.integer("priority").default(0);
            table.boolean("stop_processing").default(false);
            table.boolean("is_active").default(true);
            table.timestamp("starts_at").nullable();
            table.timestamp("ends_at").nullable();
            table
                .foreign_id("category_id")
                .nullable()
                .references("categories")
                .null_on_delete();
            table
                .foreign_id("product_id")
                .nullable()
                .references("products")
                .null_on_delete();
            table
                .foreign_id("customer_group_id")
                .nullable()
                .references("customer_groups")
                .null_on_delete();
            table.big_integer("min_subtotal_cents").default(0);
            table.integer("min_quantity").default(0);
            // percent_item | fixed_item | percent_cart | fixed_cart |
            // free_shipping | buy_x_get_y
            table.string("action_kind").default("percent_cart");
            // Percent (1-100) for percent actions, cents for fixed actions.
            table.big_integer("action_value").default(0);
            table.integer("buy_quantity").default(0);
            table.integer("get_quantity").default(0);
            table
                .foreign_id("get_product_id")
                .nullable()
                .references("products")
                .null_on_delete();
            table.timestamps();
            table.index(["kind", "is_active", "priority"]);
        })
        .await?;

    tx.schema()
        .alter("orders", |table| {
            table.big_integer("rule_discount_cents").default(0);
        })
        .await?;

    tx.schema()
        .create("order_rule_applications", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table
                .foreign_id("price_rule_id")
                .nullable()
                .references("price_rules")
                .null_on_delete();
            table.string("rule_name");
            table.string("rule_kind");
            table.string("action_kind");
            table.big_integer("discount_cents").default(0);
            table.boolean("free_shipping").default(false);
            table.timestamps();
            table.index(["order_id"]);
        })
        .await?;

    tx.schema()
        .create("cms_pages", |table| {
            table.id();
            table.string("slug").index();
            table.string("title");
            table.text("lead").nullable();
            table.text("body");
            table.string("meta_title").nullable();
            table.text("meta_description").nullable();
            table.string("meta_keywords").nullable();
            table
                .foreign_id("channel_id")
                .nullable()
                .references("channels")
                .null_on_delete();
            table.string("locale_code").nullable();
            table.boolean("is_active").default(true);
            table.boolean("show_in_footer").default(false);
            table.integer("position").default(0);
            table.timestamps();
            table.index(["slug", "channel_id", "locale_code"]);
        })
        .await?;

    tx.schema()
        .create("cms_blocks", |table| {
            table.id();
            table.string("code").unique();
            table.string("title");
            table.text("content");
            table
                .foreign_id("channel_id")
                .nullable()
                .references("channels")
                .null_on_delete();
            table.string("locale_code").nullable();
            table.boolean("is_active").default(true);
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("banners", |table| {
            table.id();
            table.string("title");
            table.text("subtitle").nullable();
            table.string("image_url").nullable();
            table.string("link_url").nullable();
            table.string("button_text").nullable();
            table
                .foreign_id("channel_id")
                .nullable()
                .references("channels")
                .null_on_delete();
            table.string("locale_code").nullable();
            table.boolean("is_active").default(true);
            table.timestamp("starts_at").nullable();
            table.timestamp("ends_at").nullable();
            table.integer("position").default(0);
            table.timestamps();
            table.index(["is_active", "position"]);
        })
        .await?;

    tx.schema()
        .create("newsletter_subscribers", |table| {
            table.id();
            table.string("email").unique();
            table.string("name").nullable();
            // pending | subscribed | unsubscribed
            table.string("status").default("pending");
            table.string("confirm_token").unique();
            table.string("unsubscribe_token").unique();
            table.string("source").nullable();
            table.timestamp("subscribed_at").nullable();
            table.timestamp("unsubscribed_at").nullable();
            table.timestamps();
            table.index(["status", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("newsletter_campaigns", |table| {
            table.id();
            table.string("subject");
            table.text("body");
            // draft | queued | sending | sent
            table.string("status").default("draft");
            table.timestamp("scheduled_at").nullable();
            table.timestamp("sent_at").nullable();
            table.integer("recipient_count").default(0);
            table.integer("open_count").default(0);
            table.integer("click_count").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("campaign_deliveries", |table| {
            table.id();
            table
                .foreign_id("newsletter_campaign_id")
                .references("newsletter_campaigns")
                .cascade_on_delete();
            table
                .foreign_id("newsletter_subscriber_id")
                .references("newsletter_subscribers")
                .cascade_on_delete();
            // queued | sent | failed
            table.string("status").default("queued");
            table.string("token").unique();
            table.timestamp("sent_at").nullable();
            table.timestamp("opened_at").nullable();
            table.timestamp("clicked_at").nullable();
            table.timestamps();
            table.unique(["newsletter_campaign_id", "newsletter_subscriber_id"]);
        })
        .await?;

    tx.schema()
        .create("search_terms", |table| {
            table.id();
            table.string("term").unique();
            table.integer("searches").default(0);
            table.integer("zero_result_searches").default(0);
            table.integer("last_results_count").default(0);
            table.timestamp("last_searched_at").nullable();
            table.timestamps();
            table.index(["searches"]);
        })
        .await?;

    tx.schema()
        .create("search_synonyms", |table| {
            table.id();
            table.string("term").unique();
            table.text("synonyms").nullable();
            table.string("redirect_url").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("url_rewrites", |table| {
            table.id();
            table.string("source_path").unique();
            table.string("target_path");
            table.integer("status_code").default(301);
            table.boolean("is_active").default(true);
            table.integer("hits").default(0);
            table.timestamps();
        })
        .await
}
