mod common;
use common::*;

#[tokio::test]
async fn only_finished_activities_earn_stars() {
    let app = setup().await;
    let token = register(&app).await;
    let stars = |v: &Value| v["stars"].as_u64().unwrap();

    let (s, st) = call(&app, "GET", "/api/stars", Some(&token), None).await;
    assert_eq!((s, stars(&st)), (StatusCode::OK, 0));

    let (_, st) = call(&app, "POST", "/api/events", Some(&token), Some(json!({ "kind": "routine_step_done", "detail": "Đánh răng" }))).await;
    assert_eq!(stars(&st), 0);
    let (_, st) = call(&app, "POST", "/api/events", Some(&token), Some(json!({ "kind": "routine_activity_done", "detail": "Đánh răng" }))).await;
    assert_eq!(stars(&st), 1);
    let (_, st) = call(&app, "POST", "/api/events", Some(&token), Some(json!({ "kind": "calm_done" }))).await;
    assert_eq!(stars(&st), 2);
    for kind in ["story_read", "emotion_done"] {
        call(&app, "POST", "/api/events", Some(&token), Some(json!({ "kind": kind }))).await;
    }
    // Chatting with the AAC cards earns nothing.
    call(&app, "POST", "/api/events", Some(&token), Some(json!({ "kind": "aac_spoken" }))).await;

    let (_, st) = call(&app, "GET", "/api/stars", Some(&token), None).await;
    assert_eq!(stars(&st), 4);
}

#[tokio::test]
async fn events_are_validated_and_private() {
    let app = setup().await;
    let token = register(&app).await;
    let (s, _) = call(&app, "POST", "/api/events", Some(&token), Some(json!({ "kind": "hack" }))).await;
    assert!(s.is_client_error(), "{s}");
    let (s, _) = call(&app, "POST", "/api/events", Some(&token), Some(json!({ "kind": "calm_done", "detail": "x".repeat(201) }))).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(call(&app, "POST", "/api/events", None, Some(json!({ "kind": "calm_done" }))).await.0, StatusCode::UNAUTHORIZED);

    // Another family's stars are separate.
    call(&app, "POST", "/api/events", Some(&token), Some(json!({ "kind": "calm_done" }))).await;
    let mut other = nam();
    other["email"] = json!("other@aura.test");
    let (_, reg) = call(&app, "POST", "/api/auth/register", None, Some(other)).await;
    let (_, st) = call(&app, "GET", "/api/stars", Some(reg["token"].as_str().unwrap()), None).await;
    assert_eq!(st["stars"], 0);
}
