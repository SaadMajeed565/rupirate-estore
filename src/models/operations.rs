use laravel::model::model;
use laravel::time::Timestamp;

pub const ADMIN_NOTIFICATION_KINDS: &[&str] = &["new_order", "low_stock", "return_request", "import", "backup"];
pub const IMPORT_RUN_STATUSES: &[&str] = &["queued", "running", "completed", "failed"];

#[model]
pub struct AdminNotification {
    pub id: i64,
    pub user_id: i64,
    pub kind: String,
    pub title: String,
    pub body: String,
    #[default]
    pub url: Option<String>,
    #[default]
    pub dedupe_key: Option<String>,
    #[default]
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ImportRun {
    pub id: i64,
    pub user_id: i64,
    pub filename: String,
    pub format: String,
    #[default]
    pub dry_run: bool,
    #[default]
    pub status: String,
    #[default]
    pub total_rows: i64,
    #[default]
    pub created_count: i64,
    #[default]
    pub updated_count: i64,
    #[default]
    pub skipped_count: i64,
    #[default]
    pub error_count: i64,
    #[default]
    pub report: Option<String>,
    #[default]
    pub stored_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
