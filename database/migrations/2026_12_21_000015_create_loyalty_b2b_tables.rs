use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Phase 6b extensions: loyalty/rewards + B2B (company accounts,
    // quotes, tier pricing, credit terms). Opt-in modules on top of
    // core checkout; guests and non-company customers sell unchanged.

    // ------------------------------------------------------------- loyalty
    tx.schema()
        .create("loyalty_accounts", |table| {
            table.id();
            table.foreign_id("user_id").unique().constrained().cascade_on_delete();
            table.integer("points_balance").default(0);
            table.integer("lifetime_earned").default(0);
            table.integer("lifetime_redeemed").default(0);
            table.timestamps();
        })
        .await?;

    // Ledger. Earn rows double as expiry lots: `remaining_points` is
    // what is still unspent from that lot, `expires_at` when it lapses.
    // Redeem/adjust rows carry no lot. Points are signed.
    tx.schema()
        .create("loyalty_transactions", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.integer("order_id").nullable();
            table.integer("refund_id").nullable();
            // earn | redeem | expire | adjust | reverse | restore
            table.string("kind");
            table.integer("points");
            table.integer("balance_after");
            table.integer("remaining_points").default(0);
            table.timestamp("expires_at").nullable();
            table.timestamp("expiry_notified_at").nullable();
            table.string("note").nullable();
            table.timestamps();
            table.index(["user_id", "created_at"]);
            table.index(["order_id", "kind"]);
            table.index(["kind", "expires_at"]);
        })
        .await?;

    tx.schema()
        .alter("customer_groups", |table| {
            // Earn multiplier in basis points: 10000 = 1x.
            table.integer("loyalty_multiplier_bp").default(10000);
        })
        .await?;

    // ----------------------------------------------------------------- B2B
    tx.schema()
        .create("companies", |table| {
            table.id();
            table.string("name");
            table.string("code").unique();
            table.string("tax_id").nullable();
            table.string("email").nullable();
            table.string("phone").nullable();
            table.text("billing_address").nullable();
            table.text("shipping_address").nullable();
            table.integer("credit_limit_cents").default(0);
            table.integer("payment_terms_days").default(30);
            // Orders above this need an approver; null = no approval.
            table.integer("approval_threshold_cents").nullable();
            table.integer("customer_group_id").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("company_members", |table| {
            table.id();
            table.foreign_id("company_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            // buyer | approver | admin
            table.string("role").default("buyer");
            table.boolean("is_active").default(true);
            table.timestamps();
            table.unique(["company_id", "user_id"]);
            table.index(["user_id", "is_active"]);
        })
        .await?;

    // Quantity tier pricing. Scope: both null = everyone; group and/or
    // company set = only that audience. Fixed price or percent off.
    tx.schema()
        .create("tier_prices", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.integer("customer_group_id").nullable();
            table.integer("company_id").nullable();
            table.integer("min_quantity").default(1);
            table.integer("price_cents").nullable();
            table.integer("percent_basis_points").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
            table.index(["product_id", "is_active", "min_quantity"]);
        })
        .await?;

    tx.schema()
        .create("quotes", |table| {
            table.id();
            table.string("number").unique();
            table.integer("company_id").nullable();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("customer_name");
            table.string("customer_email");
            // requested | quoted | accepted | rejected | expired | converted
            table.string("status").default("requested");
            table.text("message").nullable();
            table.text("admin_note").nullable();
            table.string("currency").default("USD");
            table.integer("subtotal_cents").default(0);
            table.integer("discount_cents").default(0);
            table.integer("shipping_cents").default(0);
            table.integer("tax_cents").default(0);
            table.integer("total_cents").default(0);
            table.timestamp("valid_until").nullable();
            table.integer("order_id").nullable();
            table.integer("responded_by").nullable();
            table.timestamp("responded_at").nullable();
            table.timestamps();
            table.index(["user_id", "status"]);
            table.index(["company_id", "status"]);
            table.index(["status", "valid_until"]);
        })
        .await?;

    tx.schema()
        .create("quote_items", |table| {
            table.id();
            table.foreign_id("quote_id").constrained().cascade_on_delete();
            table.integer("product_id").nullable();
            table.integer("variant_id").nullable();
            table.string("name");
            table.string("sku").nullable();
            table.integer("quantity").default(1);
            table.integer("requested_unit_price_cents").default(0);
            table.integer("unit_price_cents").nullable();
            table.integer("line_total_cents").default(0);
            table.timestamps();
            table.index(["quote_id"]);
        })
        .await?;

    // Order snapshots for loyalty + B2B.
    tx.schema()
        .alter("orders", |table| {
            table.integer("loyalty_points_redeemed").default(0);
            table.integer("loyalty_cents").default(0);
            table.integer("loyalty_points_earned").default(0);
            table.integer("company_id").nullable();
            table.string("company_name").nullable();
            table.string("purchase_order_number").nullable();
            // not_required | pending | approved | rejected
            table.string("approval_status").default("not_required");
            table.integer("approved_by").nullable();
            table.timestamp("approved_at").nullable();
            table.integer("payment_terms_days").nullable();
            table.timestamp("payment_due_at").nullable();
            table.timestamp("credit_reminder_sent_at").nullable();
            table.timestamp("overdue_reminder_sent_at").nullable();
            table.integer("quote_id").nullable();
        })
        .await?;

    Ok(())
}
