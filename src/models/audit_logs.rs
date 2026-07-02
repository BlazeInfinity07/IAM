use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(sqlx::FromRow, Serialize, Deserialize, Debug)]
pub struct AuditLog {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub actor_id: Option<Uuid>, // nullable because of ON DELETE SET NULL
    pub action: String,
    pub resource: String,
    pub created_at: DateTime<Utc>,
}
