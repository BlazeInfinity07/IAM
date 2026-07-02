use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey};
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
}

#[test]
fn test_jwt_generation_and_validation() {
    let claims = Claims { sub: "user123".to_string(), exp: 2000000000 };
    let token = encode(&Header::default(), &claims, &EncodingKey::from_secret("secret".as_ref())).unwrap();

    let decoded = decode::<Claims>(&token, &DecodingKey::from_secret("secret".as_ref()), &Validation::default()).unwrap();
    assert_eq!(decoded.claims.sub, "user123");
}

#[test]
fn test_jwt_invalid_signature() {
    let claims = Claims { sub: "user123".to_string(), exp: 2000000000 };
    let token = encode(&Header::default(), &claims, &EncodingKey::from_secret("secret".as_ref())).unwrap();

    let result = decode::<Claims>(&token, &DecodingKey::from_secret("wrongsecret".as_ref()), &Validation::default());
    assert!(result.is_err());
}
