use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::sqlite::SqlitePoolOptions;
use tower::ServiceExt;

async fn setup() -> Router {
    // One connection: every `sqlite::memory:` connection is its own empty database.
    let db = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
    server::migrate(&db).await.unwrap();
    server::app(db)
}

async fn call(app: &Router, method: &str, uri: &str, token: Option<&str>, body: Option<Value>) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri).header("content-type", "application/json");
    if let Some(t) = token {
        req = req.header("authorization", format!("Bearer {t}"));
    }
    let body = body.map_or(Body::empty(), |b| Body::from(b.to_string()));
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

fn nam() -> Value {
    json!({ "email": "me@aura.test", "password": "matkhau123", "child_name": "Bé Nam", "child_age": 5 })
}

#[tokio::test]
async fn register_login_me_logout() {
    let app = setup().await;

    let (s, reg) = call(&app, "POST", "/api/auth/register", None, Some(nam())).await;
    assert_eq!(s, StatusCode::CREATED);
    let token = reg["token"].as_str().unwrap().to_string();
    assert_eq!(reg["profile"]["child_name"], "Bé Nam");

    let (s, me) = call(&app, "GET", "/api/me", Some(&token), None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(me, json!({ "email": "me@aura.test", "child_name": "Bé Nam", "child_age": 5 }));

    let (s, _) = call(&app, "POST", "/api/auth/login", None, Some(json!({ "email": "me@aura.test", "password": "sai-mat-khau" }))).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let (s, _) = call(&app, "POST", "/api/auth/login", None, Some(json!({ "email": "ai@aura.test", "password": "matkhau123" }))).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    // Email match ignores case and surrounding spaces.
    let (s, login) = call(&app, "POST", "/api/auth/login", None, Some(json!({ "email": " ME@aura.test ", "password": "matkhau123" }))).await;
    assert_eq!(s, StatusCode::OK);
    let token2 = login["token"].as_str().unwrap().to_string();
    assert_ne!(token, token2);

    let (s, _) = call(&app, "POST", "/api/auth/logout", Some(&token), None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = call(&app, "GET", "/api/me", Some(&token), None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    // Logging out one device keeps the other session.
    let (s, _) = call(&app, "GET", "/api/me", Some(&token2), None).await;
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn register_rejects_bad_input_and_duplicates() {
    let app = setup().await;
    let cases = [
        ("email", json!("khong-co-a-cong")),
        ("email", json!("@aura.test")),
        ("password", json!("ngan")),
        ("child_name", json!("   ")),
        ("child_age", json!(0)),
        ("child_age", json!(19)),
    ];
    for (field, value) in cases {
        let mut body = nam();
        body[field] = value.clone();
        let (s, err) = call(&app, "POST", "/api/auth/register", None, Some(body)).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{field} = {value}");
        assert!(err["error"].is_string());
    }

    assert_eq!(call(&app, "POST", "/api/auth/register", None, Some(nam())).await.0, StatusCode::CREATED);
    let mut dup = nam();
    dup["email"] = json!("ME@AURA.TEST");
    assert_eq!(call(&app, "POST", "/api/auth/register", None, Some(dup)).await.0, StatusCode::CONFLICT);
}

#[tokio::test]
async fn protected_routes_need_a_valid_token() {
    let app = setup().await;
    assert_eq!(call(&app, "GET", "/api/me", None, None).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(call(&app, "GET", "/api/me", Some("khong-ton-tai"), None).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(call(&app, "POST", "/api/auth/logout", None, None).await.0, StatusCode::UNAUTHORIZED);
}
