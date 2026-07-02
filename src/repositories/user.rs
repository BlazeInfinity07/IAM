use sqlx::PgPool;
use uuid::Uuid;


#[derive(Debug, Clone)]
pub struct User {
    pub id: Uuid,              
    pub email: String,
    pub password_hash: String,
}
pub async fn insert_user(db: &PgPool, email: &str, password_hash: &str) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO users (id, email, password_hash) VALUES ($1, $2, $3)",
        Uuid::new_v4(),   // ✅ generate UUID
        email,
        password_hash
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn find_by_email(db: &PgPool, email: &str) -> Result<User, sqlx::Error> {
    let record = sqlx::query!(
        "SELECT id, email, password_hash FROM users WHERE email = $1",
        email
    )
    .fetch_one(db)
    .await?;

    Ok(User {
        id: record.id,
        email: record.email,
        password_hash: record.password_hash,
    })
}

pub async fn find_user_by_id(db: &PgPool, user_id: Uuid) -> Result<User, sqlx::Error> {
    let record = sqlx::query!(
        "SELECT id, email, password_hash FROM users WHERE id = $1",
        user_id
    )
    .fetch_one(db)
    .await?;

    Ok(User {
        id: record.id,
        email: record.email,
        password_hash: record.password_hash,
    })
}

pub async fn update_user_profile(
    db: &PgPool,
    user_id: Uuid,
    email: Option<String>,
    password_hash: Option<String>,
) -> Result<User, sqlx::Error> {
    let record = sqlx::query!(
        "UPDATE users SET 
            email = COALESCE($2, email), 
            password_hash = COALESCE($3, password_hash)
         WHERE id = $1
         RETURNING id, email, password_hash",
        user_id,
        email,
        password_hash
    )
    .fetch_one(db)
    .await?;

    Ok(User {
        id: record.id,
        email: record.email,
        password_hash: record.password_hash,
    })
}

