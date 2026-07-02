use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use crate::models::audit_logs::AuditLog;

pub async fn log_action(
    pool: &PgPool,
    organization_id: Uuid,
    actor_id: Option<Uuid>,
    action: &str,
    resource: &str,
) -> Result<AuditLog, sqlx::Error> {
    let rec = sqlx::query_as::<_, AuditLog>(
        r#"
        INSERT INTO audit_logs (organization_id, actor_id, action, resource, created_at)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING *
        "#,
    )
    .bind(organization_id)
    .bind(actor_id)
    .bind(action)
    .bind(resource)
    .bind(Utc::now())
    .fetch_one(pool)
    .await?;

    Ok(rec)
}

pub async fn list_audit_logs(
    pool: &PgPool,
    organization_id: Uuid,
) -> Result<Vec<AuditLog>, sqlx::Error> {
    let recs = sqlx::query_as::<_, AuditLog>(
        r#"
        SELECT id, organization_id, actor_id, action, resource, created_at
        FROM audit_logs
        WHERE organization_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(organization_id)
    .fetch_all(pool)
    .await?;

    Ok(recs)
}
