use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use serde::Deserialize;
use axum::{
    async_trait,
    extract::FromRequestParts,
    http::request::Parts,
    http::StatusCode,
};

/// Struct injected into handlers after JWT validation
pub struct CurrentUser {
    pub user_id: String,
}

/// JWT claims structure
#[derive(Debug, Deserialize)]
pub struct Claims {
    pub user_id: String,
    pub exp: usize, // expiration timestamp
    pub iat: usize, // issued at
}

#[async_trait]
impl<S> FromRequestParts<S> for CurrentUser
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, String);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // 1. Extract Authorization header
        let auth_header = parts.headers.get(axum::http::header::AUTHORIZATION)
            .ok_or((StatusCode::UNAUTHORIZED, "Missing Authorization header".to_string()))?;

        let auth_str = auth_header.to_str().map_err(|_| {
            (StatusCode::UNAUTHORIZED, "Invalid Authorization header".to_string())
        })?;

        // 2. Ensure "Bearer <token>"
        if !auth_str.starts_with("Bearer ") {
            return Err((StatusCode::UNAUTHORIZED, "Expected Bearer token".to_string()));
        }
        let token = &auth_str[7..];

        // 3. Validate JWT
        let claims = validate_jwt(token).map_err(|_| {
            (StatusCode::UNAUTHORIZED, "Invalid or expired token".to_string())
        })?;

        // 4. Return CurrentUser
        Ok(CurrentUser { user_id: claims.user_id })
    }
}

/// Helper to validate JWT and return claims
fn validate_jwt(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let validation = Validation::new(Algorithm::HS256);

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &validation,
    )?;

    Ok(token_data.claims)
}