#![allow(dead_code)] // each test file uses a different subset
use axum::body::Body;
pub use axum::http::StatusCode;
use axum::http::Request;
use axum::Router;
use http_body_util::BodyExt;
pub use serde_json::{json, Value};
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::SqlitePool;
use tower::ServiceExt;

pub async fn setup_with_db() -> (Router, SqlitePool) {
    // One connection: every `sqlite::memory:` connection is its own empty database.
    let db = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
    server::migrate(&db).await.unwrap();
    (server::app(db.clone()), db)
}

pub async fn setup() -> Router {
    setup_with_db().await.0
}

pub async fn call(app: &Router, method: &str, uri: &str, token: Option<&str>, body: Option<Value>) -> (StatusCode, Value) {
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

pub fn nam() -> Value {
    json!({ "email": "me@aura.test", "password": "matkhau123", "display_alias": "Nam", "age_band": "BAND_3_5" })
}

/// Registers the default account and returns its token.
pub async fn register(app: &Router) -> String {
    let (_, reg) = call(app, "POST", "/api/v1/auth/register", None, Some(nam())).await;
    reg["token"].as_str().unwrap().to_string()
}
