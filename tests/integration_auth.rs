#[tokio::test]
async fn test_registration_flow() {
    let client = reqwest::Client::new();

    let res = client.post("http://localhost:3000/auth/register")
        .json(&serde_json::json!({
            "email": "test@example.com",
            "password": "password123"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status(), 201);
}

#[tokio::test]
async fn test_login_flow() {
    let client = reqwest::Client::new();

    // Register first
    client.post("http://localhost:3000/auth/register")
        .json(&serde_json::json!({
            "email": "login@example.com",
            "password": "password123"
        }))
        .send()
        .await
        .unwrap();

    // Then login
    let res = client.post("http://localhost:3000/auth/login")
        .json(&serde_json::json!({
            "email": "login@example.com",
            "password": "password123"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status(), 200);
}

#[tokio::test]
async fn test_login_wrong_password() {
    let client = reqwest::Client::new();

    // Register
    client.post("http://localhost:3000/auth/register")
        .json(&serde_json::json!({
            "email": "wrongpass@example.com",
            "password": "password123"
        }))
        .send()
        .await
        .unwrap();

    // Try wrong password
    let res = client.post("http://localhost:3000/auth/login")
        .json(&serde_json::json!({
            "email": "wrongpass@example.com",
            "password": "wrongpassword"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status(), 401);
}
