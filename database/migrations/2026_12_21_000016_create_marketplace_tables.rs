use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Phase 6c: multi-vendor marketplace. Opt-in extension: house
    // products (seller_id null) sell exactly as before.
    tx.schema()
        .create("sellers", |table| {
            table.id();
            table.foreign_id("user_id").unique().constrained().cascade_on_delete();
            table.string("store_name");
            table.string("slug").unique();
            table.text("description").nullable();
            table.string("email").nullable();
            table.string("phone").nullable();
            table.string("logo_url").nullable();
            table.string("payout_email").nullable();
            // pending | approved | suspended | rejected
            table.string("status").default("pending");
            // Per-seller commission override; null = category/global rate.
            table.integer("commission_basis_points").nullable();
            table.integer("balance_cents").default(0);
            table.integer("lifetime_earned_cents").default(0);
            table.integer("lifetime_paid_cents").default(0);
            table.timestamp("approved_at").nullable();
            table.timestamps();
            table.index(["status"]);
        })
        .await?;

    tx.schema()
        .alter("products", |table| {
            table.integer("seller_id").nullable();
            // approved (house + approved seller products) | pending | rejected
            table.string("approval_status").default("approved");
        })
        .await?;

    tx.schema()
        .alter("order_items", |table| {
            table.integer("seller_id").nullable();
            table.string("seller_name").nullable();
            table.integer("commission_basis_points").nullable();
            table.integer("commission_cents").default(0);
            table.integer("seller_earning_cents").default(0);
        })
        .await?;

    tx.schema()
        .alter("shipments", |table| {
            table.integer("seller_id").nullable();
        })
        .await?;

    tx.schema()
        .create("category_commissions", |table| {
            table.id();
            table.foreign_id("category_id").unique().constrained().cascade_on_delete();
            table.integer("commission_basis_points");
            table.timestamps();
        })
        .await?;

    // Seller money ledger. amount_cents is signed: commission earnings
    // positive, refund reversals and payouts negative. balance_after
    // mirrors sellers.balance_cents after the row.
    tx.schema()
        .create("commission_transactions", |table| {
            table.id();
            table.foreign_id("seller_id").constrained().cascade_on_delete();
            table.integer("order_id").nullable();
            table.integer("order_item_id").nullable();
            table.integer("refund_id").nullable();
            table.integer("payout_id").nullable();
            // commission | reversal | payout | adjustment
            table.string("kind");
            table.integer("gross_cents").default(0);
            table.integer("commission_basis_points").nullable();
            table.integer("commission_cents").default(0);
            table.integer("amount_cents");
            table.integer("balance_after");
            table.string("note").nullable();
            table.timestamps();
            table.index(["seller_id", "created_at"]);
            table.index(["order_item_id", "kind"]);
            table.index(["refund_id", "kind"]);
        })
        .await?;

    tx.schema()
        .create("seller_payouts", |table| {
            table.id();
            table.foreign_id("seller_id").constrained().cascade_on_delete();
            table.string("number").unique();
            table.integer("amount_cents");
            table.string("currency").default("USD");
            // requested | approved | paid | rejected | cancelled
            table.string("status").default("requested");
            table.string("method").nullable();
            table.string("reference").nullable();
            table.string("note").nullable();
            table.integer("processed_by").nullable();
            table.timestamp("approved_at").nullable();
            table.timestamp("paid_at").nullable();
            table.timestamps();
            table.index(["seller_id", "status"]);
            table.index(["status"]);
        })
        .await?;

    tx.schema()
        .create("seller_notifications", |table| {
            table.id();
            table.foreign_id("seller_id").constrained().cascade_on_delete();
            table.string("kind");
            table.string("title");
            table.text("body").nullable();
            table.integer("order_id").nullable();
            table.timestamp("read_at").nullable();
            table.timestamps();
            table.index(["seller_id", "read_at"]);
        })
        .await?;

    Ok(())
}
