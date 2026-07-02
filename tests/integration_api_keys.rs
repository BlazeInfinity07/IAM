#[tokio::test]
async fn test_api_key_lifecycle() {
    let client = reqwest::Client::new();

    // Create API key
    let res = client.post("http://localhost:3000/api-keys")
        .json(&serde_json::json!({
            "name": "Test Key",
            "description": "For testing",
            "scopes": ["user:create"]
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status(), 201);

    // List API keys
    let res = client.get("http://localhost:3000/api-keys")
        .header("Authorization", "Bearer valid_token_here")
        .send()
        .await
        .unwrap();

    assert_eq!(res.status(), 200);

    // Delete API key
    let res = client.delete("http://localhost:3000/api-keys/1")
        .header("Authorization", "Bearer valid_token_here")
        .send()
        .await
        .unwrap();

    assert_eq!(res.status(), 200);
}
