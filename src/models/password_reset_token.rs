use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "password_reset_tokens")]
pub struct PasswordResetToken {
    pub id: i64,
    pub email: String,
    pub token: String,
    pub created_at: Option<Timestamp>,
}
