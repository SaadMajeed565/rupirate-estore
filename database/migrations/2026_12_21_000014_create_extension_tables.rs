use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Phase 6a extensions: booking, subscriptions, gift cards. These are
    // opt-in modules on top of core checkout; core products sell unchanged
    // when no schedule/plan/gift-card product exists.

    // Weekly schedule templates for booking products. Weekday uses the
    // framework convention Monday=1 .. Sunday=7 (jiff Weekday::to_monday_one_offset).
    tx.schema()
        .create("booking_schedules", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.integer("weekday");
            table.string("start_time");
            table.string("end_time");
            table.integer("slot_duration_minutes").default(60);
            table.integer("capacity").default(1);
            table.boolean("is_active").default(true);
            table.timestamps();
            table.index(["product_id", "weekday"]);
        })
        .await?;

    tx.schema()
        .create("booking_blackouts", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.string("date");
            table.string("reason").nullable();
            table.timestamps();
            table.unique(["product_id", "date"]);
        })
        .await?;

    tx.schema()
        .create("bookings", |table| {
            table.id();
            table.foreign_id("order_id").nullable().constrained().null_on_delete();
            table.integer("order_item_id").nullable();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("customer_name");
            table.string("customer_email");
            table.string("slot_date");
            table.string("start_time");
            table.string("end_time");
            table.integer("quantity").default(1);
            // reserved | confirmed | cancelled | completed
            table.string("status").default("reserved");
            table.timestamp("reminder_sent_at").nullable();
            table.timestamps();
            table.index(["product_id", "slot_date", "start_time"]);
            table.index(["user_id", "slot_date"]);
            table.index(["status", "slot_date"]);
        })
        .await?;

    tx.schema()
        .create("subscription_plans", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.string("name");
            // day | week | month | year
            table.string("interval_unit").default("month");
            table.integer("interval_count").default(1);
            table.integer("trial_days").default(0);
            table.integer("discount_basis_points").default(0);
            table.boolean("is_active").default(true);
            table.integer("position").default(0);
            table.timestamps();
            table.index(["product_id", "is_active"]);
        })
        .await?;

    tx.schema()
        .create("subscriptions", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.foreign_id("plan_id").references("subscription_plans").cascade_on_delete();
            table.integer("variant_id").nullable();
            table.integer("quantity").default(1);
            // trialing | active | paused | past_due | cancelled
            table.string("status").default("active");
            table.integer("unit_price_cents");
            table.string("currency").default("USD");
            table.string("payment_method_code").nullable();
            table.string("customer_name");
            table.string("customer_email");
            table.text("shipping_address").nullable();
            table.timestamp("current_period_start").nullable();
            table.timestamp("current_period_end").nullable();
            table.timestamp("next_billing_at").nullable();
            table.timestamp("trial_ends_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.boolean("skip_next").default(false);
            table.integer("failed_attempts").default(0);
            table.integer("initial_order_id").nullable();
            table.integer("last_order_id").nullable();
            table.timestamps();
            table.index(["user_id", "status"]);
            table.index(["status", "next_billing_at"]);
        })
        .await?;

    tx.schema()
        .create("gift_cards", |table| {
            table.id();
            table.string("code").unique();
            table.integer("initial_amount_cents");
            table.integer("balance_cents");
            table.string("currency").default("USD");
            // active | depleted | void | expired
            table.string("status").default("active");
            table.foreign_id("purchaser_user_id").nullable().references("users").null_on_delete();
            table.string("recipient_email").nullable();
            table.string("recipient_name").nullable();
            table.text("message").nullable();
            table.timestamp("deliver_at").nullable();
            table.timestamp("delivered_at").nullable();
            table.timestamp("expires_at").nullable();
            table.integer("order_id").nullable();
            table.integer("order_item_id").nullable();
            table.boolean("created_by_admin").default(false);
            table.timestamps();
            table.index(["status", "deliver_at"]);
            table.index(["recipient_email"]);
        })
        .await?;

    tx.schema()
        .create("gift_card_transactions", |table| {
            table.id();
            table.foreign_id("gift_card_id").constrained().cascade_on_delete();
            table.integer("order_id").nullable();
            // issue | redeem | refund | adjust | void
            table.string("kind");
            table.integer("amount_cents");
            table.integer("balance_after_cents");
            table.string("note").nullable();
            table.timestamps();
            table.index(["gift_card_id", "created_at"]);
        })
        .await?;

    // Extension choices ride on the cart line so checkout can snapshot
    // them onto bookings/subscriptions/gift cards.
    tx.schema()
        .alter("cart_items", |table| {
            table.string("booking_date").nullable();
            table.string("booking_start_time").nullable();
            table.integer("subscription_plan_id").nullable();
            table.integer("gift_card_amount_cents").nullable();
            table.string("gift_recipient_email").nullable();
            table.string("gift_recipient_name").nullable();
            table.text("gift_message").nullable();
            table.string("gift_deliver_date").nullable();
        })
        .await?;

    tx.schema()
        .alter("orders", |table| {
            table.integer("gift_card_cents").default(0);
            table.string("gift_card_code").nullable();
        })
        .await?;

    Ok(())
}
