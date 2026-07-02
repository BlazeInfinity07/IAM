use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, NaiveDateTime, Utc};
use crate::models::sessions::{Session, SessionResponse};
use crate::services::auth::hash_refresh_token;
use crate::errors::app_error::AppError;
use chrono::TimeZone;


// Create a new session (used at login and refresh)
pub async fn create(
    db: &PgPool,
    user_id: Uuid,
    refresh_token_hash: String,
    device_info: Option<String>,
    ip_address: Option<String>,
    expires_at: DateTime<Utc>,
) -> Result<Session, sqlx::Error> {
    let record = sqlx::query_as::<_, Session>(
        r#"
        INSERT INTO sessions (id, user_id, refresh_token_hash, device_info, ip_address, created_at, expires_at)
        VALUES ($1, $2, $3, $4, $5, NOW(), $6)
        RETURNING id, user_id, refresh_token_hash, device_info, ip_address, created_at, expires_at
        "#
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(refresh_token_hash)
    .bind(device_info)
    .bind(ip_address)
    .bind(expires_at)
    .fetch_one(db)
    .await?;

    Ok(record)
}

// Find session by refresh token
pub async fn find_by_token(db: &PgPool, token: &str) -> Result<Session, sqlx::Error> {
    let token_hash = hash_refresh_token(token).unwrap();

    let record = sqlx::query_as::<_, Session>(
        r#"
        SELECT id, user_id, refresh_token_hash, device_info, ip_address, created_at, expires_at
        FROM sessions
        WHERE refresh_token_hash = $1
        "#
    )
    .bind(token_hash)
    .fetch_one(db)
    .await?;

    Ok(record)
}

// Revoke by session_id
pub async fn revoke(db: &PgPool, session_id: &Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM sessions WHERE id = $1", session_id)
        .execute(db)
        .await?;
    Ok(())
}

// Revoke by refresh token
pub async fn revoke_by_token(db: &PgPool, token: &str) -> Result<(), sqlx::Error> {
    let token_hash = hash_refresh_token(token).unwrap();

    sqlx::query!("DELETE FROM sessions WHERE refresh_token_hash = $1", token_hash)
        .execute(db)
        .await?;
    Ok(())
}

// List all sessions for a user
pub async fn list_by_user_id(db: &PgPool, user_id: Uuid) -> Result<Vec<Session>, sqlx::Error> {
    sqlx::query_as::<_, Session>(
        r#"
        SELECT id, user_id, refresh_token_hash, device_info, ip_address, created_at, expires_at
        FROM sessions
        WHERE user_id = $1
        ORDER BY created_at DESC
        "#
    )
    .bind(user_id)
    .fetch_all(db)
    .await
}

// Find session by id
pub async fn find_by_id(db: &PgPool, session_id: &Uuid) -> Result<Session, sqlx::Error> {
    let record = sqlx::query_as::<_, Session>(
        r#"
        SELECT id, user_id, refresh_token_hash, device_info, ip_address, created_at, expires_at
        FROM sessions
        WHERE id = $1
        "#
    )
    .bind(session_id)
    .fetch_one(db)
    .await?;

    Ok(record)
}

// Paginated list with manual conversion
pub async fn find_sessions_paginated(
    pool: &PgPool,
    user_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<SessionResponse>, AppError> {
    let rows = sqlx::query!(
        r#"
        SELECT id, user_id, device_info, ip_address, created_at, expires_at
        FROM sessions
        WHERE user_id = $1
        ORDER BY created_at DESC
        LIMIT $2 OFFSET $3
        "#,
        user_id,
        limit,
        offset
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::from)?;

    let sessions: Vec<SessionResponse> = rows
        .into_iter()
        .map(|row| SessionResponse {
            id: row.id,
            user_id: row.user_id,
            device_info: row.device_info,
            ip_address: row.ip_address,
            created_at: row.created_at.map(|dt: NaiveDateTime| Utc.from_utc_datetime(&dt)),
            expires_at: row.expires_at.map(|dt: NaiveDateTime| Utc.from_utc_datetime(&dt)),


        })
        .collect();

    Ok(sessions)
}

// Count sessions for a user
pub async fn count_sessions_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<i64, AppError> {
    let row = sqlx::query!(
        r#"
        SELECT COUNT(*) as "count!: i64"
        FROM sessions 
        WHERE user_id = $1
        "#,
        user_id
    )
    .fetch_one(pool)
    .await
    .map_err(AppError::from)?;

    Ok(row.count)
}