mod common;
use common::*;

#[tokio::test]
async fn finished_activities_earn_their_stars() {
    let app = setup().await;
    let token = register(&app).await;
    let stars = |v: &Value| v["stars"].as_u64().unwrap();

    let (s, st) = call(&app, "GET", "/api/v1/stars", Some(&token), None).await;
    assert_eq!((s, stars(&st)), (StatusCode::OK, 0));

    let (_, st) = call(&app, "POST", "/api/v1/events", Some(&token), Some(json!([{ "kind": "routine_step_done", "detail": "Đánh răng" }]))).await;
    assert_eq!(stars(&st), 0);
    let (_, st) = call(&app, "POST", "/api/v1/events", Some(&token), Some(json!([{ "kind": "routine_activity_done", "detail": "Đánh răng" }]))).await;
    assert_eq!(stars(&st), 3);
    let (_, st) = call(&app, "POST", "/api/v1/events", Some(&token), Some(json!([{ "kind": "calm_done" }]))).await;
    assert_eq!(stars(&st), 4);
    for kind in ["story_read", "emotion_done"] {
        call(&app, "POST", "/api/v1/events", Some(&token), Some(json!([{ "kind": kind }]))).await;
    }
    // Chatting with the AAC cards earns nothing.
    call(&app, "POST", "/api/v1/events", Some(&token), Some(json!([{ "kind": "aac_spoken" }]))).await;

    let (_, st) = call(&app, "GET", "/api/v1/stars", Some(&token), None).await;
    assert_eq!(stars(&st), 4 + 1 + 5);
}

#[tokio::test]
async fn events_are_validated_and_private() {
    let app = setup().await;
    let token = register(&app).await;
    let (s, _) = call(&app, "POST", "/api/v1/events", Some(&token), Some(json!([{ "kind": "hack" }]))).await;
    assert!(s.is_client_error(), "{s}");
    let (s, _) = call(&app, "POST", "/api/v1/events", Some(&token), Some(json!([{ "kind": "calm_done", "detail": "x".repeat(201) }]))).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(call(&app, "POST", "/api/v1/events", None, Some(json!([{ "kind": "calm_done" }]))).await.0, StatusCode::UNAUTHORIZED);

    // Another family's stars are separate.
    call(&app, "POST", "/api/v1/events", Some(&token), Some(json!([{ "kind": "calm_done" }]))).await;
    let mut other = nam();
    other["email"] = json!("other@aura.test");
    let (_, reg) = call(&app, "POST", "/api/v1/auth/register", None, Some(other)).await;
    let (_, st) = call(&app, "GET", "/api/v1/stars", Some(reg["token"].as_str().unwrap()), None).await;
    assert_eq!(st["stars"], 0);
}

#[tokio::test]
async fn a_batch_sent_twice_is_stored_once() {
    let (app, db) = setup_with_db().await;
    let token = register(&app).await;
    let batch = json!([
        { "kind": "routine_activity_done", "detail": "Đánh răng", "client_event_id": "a1", "created_at": 1 },
        { "kind": "calm_done", "client_event_id": "a2" },
    ]);
    let (s, st) = call(&app, "POST", "/api/v1/events", Some(&token), Some(batch.clone())).await;
    assert_eq!((s, st["stars"].as_u64()), (StatusCode::OK, Some(4)));
    // The app retries after a lost response: nothing is counted twice.
    let (_, st) = call(&app, "POST", "/api/v1/events", Some(&token), Some(batch)).await;
    assert_eq!(st["stars"], 4);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM events").fetch_one(&db).await.unwrap();
    assert_eq!(n, 2);

    // A device clock far in the past is clamped to 30 days ago; one in the future to now.
    let (min_at, max_at): (i64, i64) = sqlx::query_as("SELECT min(created_at) - unixepoch(), max(created_at) - unixepoch() FROM events").fetch_one(&db).await.unwrap();
    assert!((-30 * 86400 - 2..=-30 * 86400 + 2).contains(&min_at), "{min_at}");
    assert!((-2..=0).contains(&max_at), "{max_at}");
    call(&app, "POST", "/api/v1/events", Some(&token), Some(json!([{ "kind": "calm_done", "client_event_id": "f", "created_at": 9_999_999_999i64 }]))).await;
    let future: i64 = sqlx::query_scalar("SELECT created_at - unixepoch() FROM events WHERE client_event_id = 'f'").fetch_one(&db).await.unwrap();
    assert!(future <= 0, "{future}");

    // Bad ids and oversized batches are refused.
    let (s, _) = call(&app, "POST", "/api/v1/events", Some(&token), Some(json!([{ "kind": "calm_done", "client_event_id": "" }]))).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let big: Vec<Value> = (0..501).map(|_| json!({ "kind": "calm_done" })).collect();
    assert_eq!(call(&app, "POST", "/api/v1/events", Some(&token), Some(json!(big))).await.0, StatusCode::BAD_REQUEST);
}
