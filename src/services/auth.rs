use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{SaltString, PasswordHash, rand_core::OsRng};
use jsonwebtoken::{encode, decode, Header, EncodingKey, DecodingKey, Validation, TokenData};
use serde::{Serialize, Deserialize};
use chrono::{Utc, Duration};
use sqlx::PgPool;
use uuid::Uuid;
use sha2::{Sha256, Digest};

/// Hash a plain-text password
pub fn hash_password(password: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .unwrap()
        .to_string()
}

/// Verify a plain-text password against a stored hash
pub fn verify_password(password: &str, hashed: &str) -> bool {
    let parsed_hash = PasswordHash::new(hashed).unwrap();
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
}

/// Deterministically hash a refresh token for storage/lookup.
pub fn hash_refresh_token(token: &str) -> Result<String, std::convert::Infallible> {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    let result = hasher.finalize();
    Ok(hex::encode(result))
}

/// JWT claims structure
#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
}

/// Generate a short-lived access token
pub fn generate_jwt(user_id: &str, secret: &str) -> String {
    let now = Utc::now();
    let claims = Claims {
        sub: user_id.to_string(),
        exp: (now + Duration::minutes(15)).timestamp() as usize,
        iat: now.timestamp() as usize,
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_ref())).unwrap()
}

/// Decode and validate a JWT
pub fn validate_jwt(token: &str, secret: &str) -> Option<TokenData<Claims>> {
    match decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default(),
    ) {
        Ok(data) => Some(data),
        Err(_) => None,
    }
}

/// Check if a user has a specific permission in an organization
pub async fn has_permission(
    pool: &PgPool,
    user_id: Uuid,
    org_id: Uuid,
    permission_name: &str,
) -> Result<bool, sqlx::Error> {
    let result: (bool,) = sqlx::query_as(
        "SELECT EXISTS (
            SELECT 1
            FROM memberships m
            JOIN member_roles mr ON m.id = mr.membership_id
            JOIN roles r ON mr.role_id = r.id
            JOIN role_permissions rp ON r.id = rp.role_id
            JOIN permissions p ON rp.permission_id = p.id
            WHERE m.user_id = $1
              AND m.organization_id = $2
              AND p.name = $3
        )"
    )
    .bind(user_id)
    .bind(org_id)
    .bind(permission_name)
    .fetch_one(pool)
    .await?;

    Ok(result.0)
}