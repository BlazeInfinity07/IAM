use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(sqlx::FromRow, Serialize, Deserialize, Debug)]
pub struct ApiKey {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub prefix: String,
    pub key_hash: String,
    pub scopes: Option<String>, // stored as comma-separated string for now
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}
