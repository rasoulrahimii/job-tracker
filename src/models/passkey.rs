use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// A WebAuthn credential (Touch ID, Face ID, Windows Hello, a security key) that can sign the owner in.
#[model]
pub struct Passkey {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub credential_id: String,
    #[serde(skip)]
    pub public_key: String,
    #[serde(skip)]
    pub algorithm: i64,
    #[serde(skip)]
    #[default]
    pub sign_count: i64,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
