mod common;
use common::*;

async fn verify(app: &axum::Router, token: &str, pin: &str) -> (StatusCode, Value) {
    call(app, "POST", "/api/v1/parent/verify-pin", Some(token), Some(json!({ "pin": pin }))).await
}

#[tokio::test]
async fn set_pin_once_then_verify() {
    let app = setup().await;
    let token = register(&app).await;

    let (s, st) = call(&app, "GET", "/api/v1/parent/pin", Some(&token), None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(st, json!({ "has_pin": false, "unlocked": false, "attempts_left": 5, "locked_secs": 0 }));
    assert_eq!(verify(&app, &token, "1234").await.0, StatusCode::CONFLICT);

    for bad in ["123", "12345", "12a4", "١٢٣٤"] {
        let (s, _) = call(&app, "PUT", "/api/v1/parent/pin", Some(&token), Some(json!({ "pin": bad }))).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{bad}");
    }
    let (s, _) = call(&app, "PUT", "/api/v1/parent/pin", Some(&token), Some(json!({ "pin": "2468" }))).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    // Setting again must not overwrite the existing PIN.
    let (s, _) = call(&app, "PUT", "/api/v1/parent/pin", Some(&token), Some(json!({ "pin": "0000" }))).await;
    assert_eq!(s, StatusCode::CONFLICT);

    let (s, st) = verify(&app, &token, "2468").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(st["unlocked"], true);
    let (_, st) = verify(&app, &token, "0000").await;
    assert_eq!((st["unlocked"].clone(), st["attempts_left"].clone()), (json!(false), json!(4)));
    // A correct PIN resets the counter.
    verify(&app, &token, "2468").await;
    let (_, st) = call(&app, "GET", "/api/v1/parent/pin", Some(&token), None).await;
    assert_eq!(st["attempts_left"], 5);
}

#[tokio::test]
async fn five_wrong_pins_lock_the_gate() {
    let (app, db) = setup_with_db().await;
    let token = register(&app).await;
    call(&app, "PUT", "/api/v1/parent/pin", Some(&token), Some(json!({ "pin": "2468" }))).await;

    for left in (1..=4).rev() {
        let (_, st) = verify(&app, &token, "1111").await;
        assert_eq!(st["attempts_left"], left);
        assert_eq!(st["locked_secs"], 0);
    }
    let (_, st) = verify(&app, &token, "1111").await;
    let locked = st["locked_secs"].as_u64().unwrap();
    assert!((55..=60).contains(&locked), "locked for {locked}s");

    // While locked, even the right PIN is refused.
    let (_, st) = verify(&app, &token, "2468").await;
    assert_eq!(st["unlocked"], false);
    assert!(st["locked_secs"].as_u64().unwrap() > 0);

    // Lock expires.
    sqlx::query("UPDATE users SET pin_locked_until = unixepoch() - 1").execute(&db).await.unwrap();
    let (_, st) = verify(&app, &token, "2468").await;
    assert_eq!(st["unlocked"], true);
}

#[tokio::test]
async fn pin_routes_need_login() {
    let app = setup().await;
    assert_eq!(call(&app, "GET", "/api/v1/parent/pin", None, None).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(verify(&app, "khong-hop-le", "1234").await.0, StatusCode::UNAUTHORIZED);
}
