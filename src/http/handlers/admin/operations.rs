//! Phase 5b admin depth: import/export, reports, roles/permissions,
//! notification center, audit log, and ops surfaces (backup, health,
//! pulse). Spreadsheet work goes through the facade `excel` package,
//! roles through facade `permission`, audit through `activitylog`,
//! backups through `backup`, checks through `health`, metrics through
//! `pulse`. Store reports are local queries (see `crate::operations`);
//! facade `analytics` only adds an optional GA4 traffic card.

use laravel::auth::Authenticated;
use laravel::http::{Download, UploadedFile};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use rupirate::activitylog::ActivityLogger;
use rupirate::analytics::{Analytics, AnalyticsPeriod};
use rupirate::backup::{Backup, RunOptions};
use rupirate::health::Health;
use rupirate::permission::Roles;
use rupirate::pulse::Pulse;
use serde_json::json;

use crate::http::handlers::admin::{ADMIN_PERMISSIONS, ensure_admin_access, ensure_permission, seed_permissions};
use crate::jobs::ImportProducts;
use crate::models::{AdminNotification, Channel, ImportRun, StoreSetting, User};
use crate::operations::{self, ReportFilter};

const QUEUE_IMPORT_BYTES: u64 = 512 * 1024;
const QUEUE_IMPORT_ROWS: usize = 500;

async fn log_activity(user: &User, description: &str, event: &str) {
    let logger = ActivityLogger::new("admin", 90, true);
    let _ = logger
        .log(description.to_string())
        .caused_by("user", user.id)
        .event(event.to_string())
        .save()
        .await;
}

// ---------------------------------------------------------- import/export

pub async fn import_export_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "import_export.manage").await?;
    let runs = ImportRun::query()
        .order_by(ImportRun::id.desc())
        .limit(20)
        .get()
        .await
        .unwrap_or_default();
    let runs: Vec<_> = runs
        .iter()
        .map(|run| {
            json!({
                "id": run.id,
                "filename": run.filename,
                "format": run.format,
                "dry_run": run.dry_run,
                "status": run.status,
                "total_rows": run.total_rows,
                "created_count": run.created_count,
                "updated_count": run.updated_count,
                "skipped_count": run.skipped_count,
                "error_count": run.error_count,
                "report": run.report.as_deref()
                    .and_then(|r| serde_json::from_str::<serde_json::Value>(r).ok())
                    .unwrap_or_else(|| json!([])),
                "created_at": run.created_at.to_string(),
            })
        })
        .collect();
    Ok(inertia::render(
        "Admin/ImportExport/Index",
        props! { runs, "queueThresholdRows" => QUEUE_IMPORT_ROWS },
    ))
}

#[laravel::query]
pub struct ExportQuery {
    #[validate(one_of(["csv", "xlsx"]))]
    pub format: Option<String>,
}

pub async fn export_download(
    Authenticated(user): Authenticated<User>,
    Params(kind): Params<String>,
    Query(query): Query<ExportQuery>,
) -> laravel::Result<Download> {
    ensure_permission(&user, "import_export.manage").await?;
    let format = query.format.as_deref().unwrap_or("csv");
    let sheet = match kind.as_str() {
        "products" => operations::products_export().await,
        "customers" => operations::customers_export().await,
        "orders" => operations::orders_export().await,
        "tax-rates" => operations::tax_rates_export().await,
        "template" => operations::product_template(),
        _ => laravel::abort!(404),
    };
    let bytes = operations::spreadsheet_bytes(&sheet, format)?;
    log_activity(&user, &format!("Exported {kind} as {format}"), "exported").await;
    Ok(Download::new(format!("{kind}.{format}"), bytes))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportForm {
    #[validate(required, extensions("csv", "xlsx"), max_kilobytes(16384))]
    pub file: UploadedFile,
    #[serde(default)]
    pub dry_run: bool,
}

pub async fn import_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ImportForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "import_export.manage").await?;
    let filename = input.file.client_name().to_string();
    let format = input
        .file
        .client_extension()
        .map(|ext| ext.to_lowercase())
        .filter(|ext| ext == "csv" || ext == "xlsx")
        .unwrap_or_else(|| "csv".into());
    let size = input.file.size();
    let bytes = input.file.bytes().await?;

    // Decide sync vs queued by size, then by parsed row count.
    let row_count = operations::parse_import_rows(&bytes, &format)
        .map(|rows| rows.len())
        .unwrap_or(0);
    let queued = size > QUEUE_IMPORT_BYTES || row_count > QUEUE_IMPORT_ROWS;

    let mut run = create!(ImportRun {
        user_id: user.id,
        filename: filename.clone(),
        format: format.clone(),
        dry_run: input.dry_run,
        status: "queued".to_string(),
    })
    .await?;

    if queued {
        let path = input.file.store("imports").await?;
        laravel::model::update!(run {
            stored_path: Some(path)
        })
        .await?;
        ImportProducts { import_run_id: run.id }.dispatch().await?;
        log_activity(
            &user,
            &format!("Queued product import {filename} ({row_count} rows)"),
            "import_queued",
        )
        .await;
        return Ok(Redirect::to("/admin/import-export").with(
            "status",
            format!("Import queued ({row_count} rows). The report will appear here when it finishes."),
        ));
    }

    operations::execute_import(&run, &bytes).await?;
    let run = ImportRun::find(run.id).await?.unwrap_or(run);
    log_activity(
        &user,
        &format!(
            "Imported products from {filename}: {} created, {} updated, {} errors{}",
            run.created_count,
            run.updated_count,
            run.error_count,
            if run.dry_run { " (dry run)" } else { "" }
        ),
        "imported",
    )
    .await;
    let message = if run.status == "failed" {
        "Import failed. See the report below.".to_string()
    } else {
        format!(
            "Import {}: {} created, {} updated, {} skipped, {} errors.",
            if run.dry_run { "dry run complete" } else { "complete" },
            run.created_count,
            run.updated_count,
            run.skipped_count,
            run.error_count
        )
    };
    Ok(Redirect::to("/admin/import-export").with("status", message))
}

// ---------------------------------------------------------------- reports

#[laravel::query]
pub struct ReportQuery {
    #[validate(max_length(50))]
    pub report: Option<String>,
    #[validate(max_length(10))]
    pub from: Option<String>,
    #[validate(max_length(10))]
    pub to: Option<String>,
    pub channel_id: Option<i64>,
}

fn report_filter(query: &ReportQuery) -> ReportFilter {
    let clean_date = |value: &Option<String>| {
        value
            .as_deref()
            .map(str::trim)
            .filter(|v| v.len() == 10 && v.as_bytes().get(4) == Some(&b'-'))
            .map(str::to_string)
    };
    ReportFilter {
        from: clean_date(&query.from),
        to: clean_date(&query.to),
        channel_id: query.channel_id.filter(|id| *id > 0),
    }
}

pub async fn reports_index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ReportQuery>,
    analytics: Inject<Analytics>,
) -> laravel::Result<Page> {
    ensure_permission(&user, "reports.view").await?;
    let key = query
        .report
        .as_deref()
        .filter(|key| operations::REPORT_KEYS.iter().any(|(k, _)| k == key))
        .unwrap_or("sales_by_period")
        .to_string();
    let filter = report_filter(&query);
    let table = operations::report(&key, &filter).await;
    let channels = Channel::query()
        .order_by(Channel::id.asc())
        .get()
        .await
        .unwrap_or_default();

    // Optional GA4 traffic card: only when a property is configured.
    // Store reports above never depend on it.
    let traffic = if analytics.property_id().trim().is_empty() {
        json!({ "configured": false })
    } else {
        let period = match (&filter.from, &filter.to) {
            (Some(from), Some(to)) => {
                AnalyticsPeriod::create(from.clone(), to.clone()).unwrap_or_else(|_| AnalyticsPeriod::days(30))
            }
            _ => AnalyticsPeriod::days(30),
        };
        match analytics.fetch_totals(&period).await {
            Ok(totals) => json!({
                "configured": true,
                "visitors": totals.visitors,
                "page_views": totals.page_views,
            }),
            Err(error) => json!({ "configured": true, "error": error.to_string() }),
        }
    };

    Ok(inertia::render(
        "Admin/Reports/Index",
        props! {
            "reports" => operations::REPORT_KEYS.iter()
                .map(|(k, title)| json!({ "key": k, "title": title }))
                .collect::<Vec<_>>(),
            "selected" => key,
            "table" => table,
            channels,
            "filters" => json!({
                "from": filter.from,
                "to": filter.to,
                "channel_id": filter.channel_id,
            }),
            traffic,
        },
    ))
}

pub async fn report_export(
    Authenticated(user): Authenticated<User>,
    Params(key): Params<String>,
    Query(query): Query<ReportQuery>,
) -> laravel::Result<Download> {
    ensure_permission(&user, "reports.view").await?;
    let filter = report_filter(&query);
    let Some(table) = operations::report(&key, &filter).await else {
        laravel::abort!(404);
    };
    let headings: Vec<&str> = table.headings.iter().map(String::as_str).collect();
    let sheet = operations::spreadsheet(&table.key, &headings, table.rows);
    let bytes = operations::spreadsheet_bytes(&sheet, "csv")?;
    Ok(Download::new(format!("report-{key}.csv"), bytes))
}

// ------------------------------------------------------------------- roles

pub async fn roles_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "roles.manage").await?;
    seed_permissions().await;
    let roles = Roles::new("web").all().await.unwrap_or_default();
    let mut role_rows = Vec::new();
    for role in &roles {
        let permissions = Roles::new("web")
            .permissions_of(&role.name, Some("web"))
            .await
            .unwrap_or_default();
        role_rows.push(json!({
            "id": role.id,
            "name": role.name,
            "permissions": permissions.iter().map(|p| p.name.clone()).collect::<Vec<_>>(),
        }));
    }
    let users = User::query().order_by(User::id.asc()).get().await.unwrap_or_default();
    let mut user_rows = Vec::new();
    for account in &users {
        let assigned = Roles::new("web")
            .of_model("users", account.id, Some("web"))
            .await
            .unwrap_or_default();
        user_rows.push(json!({
            "id": account.id,
            "name": account.name,
            "email": account.email,
            "role": account.role,
            "roles": assigned.iter().map(|r| r.name.clone()).collect::<Vec<_>>(),
        }));
    }
    Ok(inertia::render(
        "Admin/Roles/Index",
        props! {
            "roles" => role_rows,
            "users" => user_rows,
            "permissions" => ADMIN_PERMISSIONS,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct RoleForm {
    #[validate(required, max_length(100))]
    pub name: String,
    #[serde(default)]
    pub permissions: Vec<String>,
}

fn clean_role_name(raw: &str) -> String {
    raw.trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

async fn sync_role_permissions(name: &str, chosen: &[String]) -> laravel::Result<()> {
    let roles = Roles::new("web");
    let current = roles.permissions_of(name, Some("web")).await.unwrap_or_default();
    for permission in &current {
        if !chosen.iter().any(|c| c == &permission.name) {
            roles.revoke_permission(name, &permission.name, Some("web")).await?;
        }
    }
    for permission in ADMIN_PERMISSIONS {
        if chosen.iter().any(|c| c == permission) {
            roles.assign_permission(name, permission, Some("web")).await?;
        }
    }
    Ok(())
}

pub async fn roles_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<RoleForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "roles.manage").await?;
    seed_permissions().await;
    let name = clean_role_name(&input.name);
    if name.is_empty() {
        invalid!(name => "Give the role a name.");
    }
    if Roles::new("web").find(&name, "web").await.ok().flatten().is_some() {
        invalid!(name => "A role with that name already exists.");
    }
    Roles::new("web").create(&name, Some("web")).await?;
    sync_role_permissions(&name, &input.permissions).await?;
    log_activity(&user, &format!("Created role {name}"), "role_created").await;
    Ok(Redirect::to("/admin/roles").with("status", format!("Role '{name}' created.")))
}

pub async fn roles_update(
    Authenticated(user): Authenticated<User>,
    Params(name): Params<String>,
    Valid(input): Valid<RoleForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "roles.manage").await?;
    seed_permissions().await;
    if Roles::new("web").find(&name, "web").await.ok().flatten().is_none() {
        laravel::abort!(404);
    }
    sync_role_permissions(&name, &input.permissions).await?;
    log_activity(&user, &format!("Updated role {name} permissions"), "role_updated").await;
    Ok(Redirect::to("/admin/roles").with("status", format!("Role '{name}' updated.")))
}

pub async fn roles_destroy(
    Authenticated(user): Authenticated<User>,
    Params(name): Params<String>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "roles.manage").await?;
    if name == "admin" {
        return Ok(Redirect::to("/admin/roles").with("status", "The built-in admin role cannot be deleted."));
    }
    Roles::new("web").delete(&name, Some("web")).await?;
    log_activity(&user, &format!("Deleted role {name}"), "role_deleted").await;
    Ok(Redirect::to("/admin/roles").with("status", format!("Role '{name}' deleted.")))
}

#[laravel::input]
#[validate(authenticated)]
pub struct RoleAssignForm {
    pub user_id: i64,
    #[validate(required, max_length(100))]
    pub role: String,
    #[serde(default)]
    pub revoke: bool,
}

pub async fn roles_assign(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<RoleAssignForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "roles.manage").await?;
    let Some(target) = User::find(input.user_id).await? else {
        invalid!(user_id => "That user no longer exists.");
    };
    if Roles::new("web")
        .find(&input.role, "web")
        .await
        .ok()
        .flatten()
        .is_none()
    {
        invalid!(role => "That role no longer exists.");
    }
    // Lockout guard: never strip the last full admin of the admin role.
    if input.revoke && input.role == "admin" && target.role != "admin" {
        let admins = User::query()
            .filter(User::role.eq("admin".to_string()))
            .count()
            .await
            .unwrap_or(0);
        if admins == 0 {
            return Ok(Redirect::to("/admin/roles")
                .with("status", "Cannot remove the last admin. Promote another user first."));
        }
    }
    if input.revoke {
        Roles::new("web")
            .revoke("users", target.id, &input.role, Some("web"))
            .await?;
    } else {
        Roles::new("web")
            .give("users", target.id, &input.role, Some("web"))
            .await?;
    }
    log_activity(
        &user,
        &format!(
            "{} role {} {} {}",
            if input.revoke { "Removed" } else { "Assigned" },
            input.role,
            if input.revoke { "from" } else { "to" },
            target.email
        ),
        "role_assigned",
    )
    .await;
    Ok(Redirect::to("/admin/roles").with(
        "status",
        format!(
            "Role '{}' {} {}.",
            input.role,
            if input.revoke { "removed from" } else { "assigned to" },
            target.email
        ),
    ))
}

// ------------------------------------------------------------ notifications

pub async fn notifications_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin_access(&user).await?;
    let notifications = AdminNotification::query()
        .filter(AdminNotification::user_id.eq(user.id))
        .order_by(AdminNotification::id.desc())
        .limit(100)
        .get()
        .await
        .unwrap_or_default();
    let unread = operations::unread_notification_count(user.id).await;
    Ok(inertia::render(
        "Admin/Notifications/Index",
        props! { notifications, unread },
    ))
}

pub async fn notifications_read(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Redirect> {
    ensure_admin_access(&user).await?;
    AdminNotification::query()
        .filter(AdminNotification::id.eq(id) & AdminNotification::user_id.eq(user.id))
        .update()
        .read_at(Some(laravel::now().timestamp()))
        .await?;
    Ok(Redirect::to("/admin/notifications"))
}

pub async fn notifications_read_all(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    ensure_admin_access(&user).await?;
    AdminNotification::query()
        .filter(AdminNotification::user_id.eq(user.id) & AdminNotification::read_at.is_null())
        .update()
        .read_at(Some(laravel::now().timestamp()))
        .await?;
    Ok(Redirect::to("/admin/notifications").with("status", "All notifications marked read."))
}

// --------------------------------------------------------------- audit log

#[laravel::query]
pub struct AuditQuery {
    #[validate(max_length(100))]
    pub q: Option<String>,
    #[validate(max_length(100))]
    pub event: Option<String>,
    #[validate(max_length(100))]
    pub log: Option<String>,
    #[validate(max_length(100))]
    pub subject_type: Option<String>,
    pub subject_id: Option<i64>,
    pub causer_id: Option<i64>,
    pub page: Option<i64>,
}

pub async fn audit_index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<AuditQuery>,
) -> laravel::Result<Page> {
    ensure_permission(&user, "audit.view").await?;
    let page = query.page.unwrap_or(1).max(1);
    let per_page = 50_i64;
    let logger = ActivityLogger::new("admin", 90, true);
    let mut activity_query = logger.query();
    if let Some(log) = query.log.as_deref().filter(|v| !v.trim().is_empty()) {
        activity_query = activity_query.in_log(log.trim().to_string());
    }
    if let Some(event) = query.event.as_deref().filter(|v| !v.trim().is_empty()) {
        activity_query = activity_query.event(event.trim().to_string());
    }
    if let (Some(subject_type), Some(subject_id)) = (
        query.subject_type.as_deref().filter(|v| !v.trim().is_empty()),
        query.subject_id,
    ) {
        activity_query = activity_query.subject(subject_type.trim().to_string(), subject_id);
    }
    if let Some(causer_id) = query.causer_id {
        activity_query = activity_query.causer("user", causer_id);
    }
    let total = activity_query.count().await.unwrap_or(0);
    let mut entries = activity_query
        .limit(per_page)
        .offset((page - 1) * per_page)
        .get()
        .await
        .unwrap_or_default();
    // Free-text search filters the fetched page (the package query has
    // no description search); documented in the UI hint.
    if let Some(q) = query.q.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        let needle = q.to_lowercase();
        entries.retain(|entry| entry.description.to_lowercase().contains(&needle));
    }
    let entries: Vec<_> = entries
        .iter()
        .map(|entry| {
            json!({
                "id": entry.id,
                "log_name": entry.log_name,
                "description": entry.description,
                "event": entry.event,
                "subject_type": entry.subject_type,
                "subject_id": entry.subject_id,
                "causer_type": entry.causer_type,
                "causer_id": entry.causer_id,
                "properties": entry.properties,
                "created_at": entry.created_at.to_string(),
            })
        })
        .collect();
    Ok(inertia::render(
        "Admin/Audit/Index",
        props! {
            "entries" => entries,
            "total" => total,
            "page" => page,
            "perPage" => per_page,
            "filters" => json!({
                "q": query.q,
                "event": query.event,
                "log": query.log,
                "subject_type": query.subject_type,
                "subject_id": query.subject_id,
                "causer_id": query.causer_id,
            }),
        },
    ))
}

// --------------------------------------------------------------------- ops

fn backup_rows(backup: &Backup) -> Vec<serde_json::Value> {
    backup
        .list()
        .iter()
        .map(|file| {
            let name = file
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let created = file
                .created_at
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            json!({
                "name": name,
                "size_bytes": file.size_bytes,
                "created_at_unix": created,
            })
        })
        .collect()
}

#[laravel::query]
pub struct OpsQuery {
    pub window: Option<i64>,
}

pub async fn ops_index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<OpsQuery>,
    backup: Inject<Backup>,
    health: Inject<Health>,
    pulse: Inject<Pulse>,
) -> laravel::Result<Page> {
    ensure_permission(&user, "ops.manage").await?;
    let window = query.window.unwrap_or(3600).clamp(60, 31 * 86_400);
    let report = health.run().await;
    let summary = pulse.summary(window).await.ok();
    let queues = pulse.queues().depths().await;
    let schedule = StoreSetting::get_or("backup_schedule", "daily").await;
    let last_backup = StoreSetting::get("backup_last_run_at").await;
    Ok(inertia::render(
        "Admin/Ops/Index",
        props! {
            "backups" => backup_rows(&backup),
            "backupSchedule" => schedule,
            "backupLastRunAt" => last_backup,
            "health" => json!({
                "status": report.status.as_str(),
                "checked_at": report.checked_at,
                "results": report.results.iter().map(|result| json!({
                    "name": result.name,
                    "status": result.status.as_str(),
                    "message": result.message,
                    "meta": result.meta,
                    "duration_ms": result.duration_ms,
                })).collect::<Vec<_>>(),
            }),
            "pulse" => summary,
            "queues" => queues.iter().map(|depth| json!({
                "connection": depth.connection,
                "queue": depth.queue,
                "pending": depth.pending,
                "delayed": depth.delayed,
                "reserved": depth.reserved,
            })).collect::<Vec<_>>(),
            "window" => window,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct BackupRunForm {
    #[serde(default)]
    pub only_db: bool,
}

pub async fn backup_run(
    Authenticated(user): Authenticated<User>,
    backup: Inject<Backup>,
    Valid(input): Valid<BackupRunForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "ops.manage").await?;
    let options = RunOptions {
        only_db: input.only_db,
        ..Default::default()
    };
    match backup.run_with(&options) {
        Ok(result) => {
            let name = result
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            StoreSetting::set("backup_last_run_at", &laravel::now().to_string()).await?;
            StoreSetting::set(
                "backup_last_run_unix",
                &laravel::now().timestamp().as_second().to_string(),
            )
            .await?;
            operations::notify_admins(
                "backup",
                "Backup created",
                &format!("{name} ({} bytes)", result.size_bytes),
                Some("/admin/ops"),
                None,
                Some("ops.manage"),
            )
            .await;
            log_activity(&user, &format!("Created backup {name}"), "backup_created").await;
            Ok(Redirect::to("/admin/ops").with(
                "status",
                format!("Backup created: {name} ({} bytes).", result.size_bytes),
            ))
        }
        Err(error) => Ok(Redirect::to("/admin/ops").with("status", format!("Backup failed: {error}"))),
    }
}

fn listed_backup(backup: &Backup, name: &str) -> Option<std::path::PathBuf> {
    // Only files the backup service lists may be downloaded/deleted;
    // the name must be a plain basename matching a listed archive.
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") {
        return None;
    }
    backup
        .list()
        .into_iter()
        .find(|file| {
            file.path
                .file_name()
                .map(|n| n.to_string_lossy() == name)
                .unwrap_or(false)
        })
        .map(|file| file.path)
}

pub async fn backup_download(
    Authenticated(user): Authenticated<User>,
    backup: Inject<Backup>,
    Params(name): Params<String>,
) -> laravel::Result<Download> {
    ensure_permission(&user, "ops.manage").await?;
    let Some(path) = listed_backup(&backup, &name) else {
        laravel::abort!(404);
    };
    let bytes = tokio::fs::read(&path).await?;
    log_activity(&user, &format!("Downloaded backup {name}"), "backup_downloaded").await;
    Ok(Download::new(name, bytes))
}

pub async fn backup_delete(
    Authenticated(user): Authenticated<User>,
    backup: Inject<Backup>,
    Params(name): Params<String>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "ops.manage").await?;
    let Some(path) = listed_backup(&backup, &name) else {
        laravel::abort!(404);
    };
    tokio::fs::remove_file(&path).await?;
    log_activity(&user, &format!("Deleted backup {name}"), "backup_deleted").await;
    Ok(Redirect::to("/admin/ops").with("status", format!("Backup {name} deleted.")))
}

#[laravel::input]
#[validate(authenticated)]
pub struct BackupScheduleForm {
    #[validate(required, one_of(["off", "daily", "weekly"]))]
    pub schedule: String,
}

pub async fn backup_schedule_update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<BackupScheduleForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "ops.manage").await?;
    StoreSetting::set("backup_schedule", &input.schedule).await?;
    log_activity(
        &user,
        &format!("Set backup schedule to {}", input.schedule),
        "backup_schedule",
    )
    .await;
    Ok(Redirect::to("/admin/ops").with("status", format!("Backup schedule set to {}.", input.schedule)))
}
