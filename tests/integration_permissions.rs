#[tokio::test]
async fn test_permission_denied() {
    let client = reqwest::Client::new();

    // Try accessing a protected endpoint without proper role
    let res = client.get("http://localhost:3000/organizations/1/settings")
        .header("Authorization", "Bearer invalid_or_low_privilege_token")
        .send()
        .await
        .unwrap();

    assert_eq!(res.status(), 403);
}
