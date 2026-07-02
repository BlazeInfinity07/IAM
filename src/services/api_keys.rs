use sqlx::PgPool;
use uuid::Uuid;
use rand::RngCore;
use sha2::{Sha256, Digest};
use base64::{Engine as _, engine::general_purpose};
use crate::models::api_keys::ApiKey;
use crate::services::audit_logs::log_action;

/// Generates a random raw key, its prefix, and its hash.
/// Returns (raw_key, prefix, key_hash).
fn generate_api_key() -> (String, String, String) {
    let mut raw_bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut raw_bytes);
    let raw_key = general_purpose::STANDARD.encode(raw_bytes);

    let prefix = raw_key[..8].to_string();

    let mut hasher = Sha256::new();
    hasher.update(&raw_key);
    let key_hash = format!("{:x}", hasher.finalize());

    (raw_key, prefix, key_hash)
}

/// Creates a new API key. Returns the stored ApiKey record AND the
/// raw key string — the raw key is shown to the caller ONCE and is
/// never stored or retrievable again.
pub async fn create_api_key(
    pool: &PgPool,
    organization_id: Uuid,
    actor_id: Option<Uuid>,   // NEW: who performed the action
    name: &str,
    description: Option<&str>,
) -> Result<(ApiKey, String), sqlx::Error> {
    let (raw_key, prefix, key_hash) = generate_api_key();

    let key = sqlx::query_as::<_, ApiKey>(
        r#"
        INSERT INTO api_keys (organization_id, name, description, prefix, key_hash)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, organization_id, name, description, prefix, scopes, expires_at, created_at
        "#,
    )
    .bind(organization_id)
    .bind(name)
    .bind(description)
    .bind(&prefix)
    .bind(&key_hash)
    .fetch_one(pool)
    .await?;

    // 🔹 Log the action
    log_action(
        pool,
        organization_id,
        actor_id,
        "create_api_key",
        "api_keys",
    ).await?;

    Ok((key, raw_key))
}

pub async fn list_api_keys(
    pool: &PgPool,
    organization_id: Uuid,
) -> Result<Vec<ApiKey>, sqlx::Error> {
    let recs = sqlx::query_as::<_, ApiKey>(
        r#"
        SELECT id, organization_id, name, description, prefix, scopes, expires_at, created_at
        FROM api_keys
        WHERE organization_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(organization_id)
    .fetch_all(pool)
    .await?;

    Ok(recs)
}

pub async fn delete_api_key(
    pool: &PgPool,
    organization_id: Uuid,    // NEW: needed for logging
    actor_id: Option<Uuid>,   // NEW: who performed the action
    key_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        DELETE FROM api_keys
        WHERE id = $1
        "#,
    )
    .bind(key_id)
    .execute(pool)
    .await?;

    // 🔹 Log the action
    log_action(
        pool,
        organization_id,
        actor_id,
        "delete_api_key",
        "api_keys",
    ).await?;

    Ok(())
}
