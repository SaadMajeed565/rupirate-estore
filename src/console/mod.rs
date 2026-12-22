mod inspire;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(expire_inventory_reservations).hourly();
    schedule.call(send_due_newsletter_campaigns).hourly();
    // Ops (Phase 5b): facade health/pulse/backup housekeeping.
    schedule.command("health:check").every_five_minutes();
    schedule.command("health:prune").daily();
    schedule.command("pulse:prune").daily();
    schedule.call(run_scheduled_backup).daily_at("02:00");
    schedule.command("backup:clean").weekly();
    // Phase 6a extensions: booking reminders, subscription renewals
    // (with dunning), scheduled gift-card delivery.
    schedule.call(send_booking_reminders).daily_at("09:00");
    schedule.call(process_subscription_renewals).hourly();
    schedule.call(deliver_gift_cards).hourly();
    // Phase 6b: loyalty expiry warnings/lapses, credit reminders,
    // quote expiry.
    schedule.call(expire_loyalty_points).daily_at("08:00");
    schedule.call(send_credit_reminders).daily_at("08:30");
    schedule.call(expire_quotes).daily_at("08:45");
}

async fn expire_inventory_reservations() -> laravel::Result<()> {
    crate::inventory::expire_reservations().await?;
    Ok(())
}

async fn send_due_newsletter_campaigns() -> laravel::Result<()> {
    crate::jobs::send_due_campaigns().await?;
    Ok(())
}

/// Daily 02:00 tick; the admin backup-schedule setting decides whether
/// a backup actually runs (off / daily / weekly since the last run).
async fn run_scheduled_backup() -> laravel::Result<()> {
    use crate::models::StoreSetting;

    let mode = StoreSetting::get_or("backup_schedule", "daily").await;
    if mode == "off" {
        return Ok(());
    }
    if mode == "weekly" {
        let last = StoreSetting::get_i64("backup_last_run_unix", 0).await;
        let now = laravel::now().timestamp().as_second();
        if now - last < 6 * 86_400 {
            return Ok(());
        }
    }
    let backup = laravel::resolve::<rupirate::backup::Backup>().await?;
    let result = backup.run()?;
    StoreSetting::set("backup_last_run_at", &laravel::now().to_string()).await?;
    StoreSetting::set(
        "backup_last_run_unix",
        &laravel::now().timestamp().as_second().to_string(),
    )
    .await?;
    let name = result
        .path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    crate::operations::notify_admins(
        "backup",
        "Scheduled backup created",
        &format!("{name} ({} bytes)", result.size_bytes),
        Some("/admin/ops"),
        None,
        Some("ops.manage"),
    )
    .await;
    Ok(())
}

async fn send_booking_reminders() -> laravel::Result<()> {
    crate::extensions::send_booking_reminders().await?;
    Ok(())
}

async fn process_subscription_renewals() -> laravel::Result<()> {
    crate::extensions::process_due_subscriptions().await?;
    Ok(())
}

async fn deliver_gift_cards() -> laravel::Result<()> {
    crate::extensions::deliver_due_gift_cards().await?;
    Ok(())
}

async fn expire_loyalty_points() -> laravel::Result<()> {
    crate::b2b::expire_loyalty_points().await?;
    Ok(())
}

async fn send_credit_reminders() -> laravel::Result<()> {
    crate::b2b::send_credit_reminders().await?;
    Ok(())
}

async fn expire_quotes() -> laravel::Result<()> {
    crate::b2b::expire_quotes().await?;
    Ok(())
}
