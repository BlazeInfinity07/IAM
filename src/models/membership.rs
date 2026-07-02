use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::{NaiveDateTime};

/// Represents a user's membership in an organization.
/// Each membership links a user to an organization with a specific role.
#[derive(Debug, sqlx::FromRow, Serialize, Deserialize)]
pub struct Membership {
    pub id: Uuid,
    pub user_id: Uuid,
    pub organization_id: Uuid,
    /// Role assigned to the user in this organization (e.g., "Owner", "Member")
    pub role: String,
    pub created_at: NaiveDateTime,
}

/// A membership row joined with the user's email, for listing org members.
#[derive(Debug, sqlx::FromRow, Serialize, Deserialize)]
pub struct MemberWithEmail {
    pub id: Uuid,
    pub user_id: Uuid,
    pub email: String,
    pub organization_id: Uuid,
    pub role: String,
    pub created_at: NaiveDateTime,
}
