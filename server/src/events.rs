//! What the child did (steps, activities, calm sessions…): stars now, the weekly report later.
use crate::{bad_request, ApiError, AuthUser};
use axum::extract::State;
use axum::Json;
use shared::{EventKind, EventReq, Stars};
use sqlx::SqlitePool;

pub async fn post(State(db): State<SqlitePool>, user: AuthUser, Json(req): Json<EventReq>) -> Result<Json<Stars>, ApiError> {
    if req.detail.chars().count() > 200 {
        return Err(bad_request("Nội dung sự kiện tối đa 200 ký tự"));
    }
    sqlx::query("INSERT INTO events (user_id, kind, detail) VALUES (?, ?, ?)")
        .bind(user.id)
        .bind(req.kind.as_str())
        .bind(req.detail.trim())
        .execute(&db)
        .await?;
    Ok(Json(count_stars(&db, user.id).await?))
}

pub async fn stars(State(db): State<SqlitePool>, user: AuthUser) -> Result<Json<Stars>, ApiError> {
    Ok(Json(count_stars(&db, user.id).await?))
}

async fn count_stars(db: &SqlitePool, user_id: i64) -> Result<Stars, ApiError> {
    let counts: Vec<(String, i64)> =
        sqlx::query_as("SELECT kind, count(*) FROM events WHERE user_id = ? GROUP BY kind").bind(user_id).fetch_all(db).await?;
    let stars = counts
        .iter()
        .filter_map(|(kind, n)| EventKind::ALL.iter().find(|k| k.as_str() == kind).map(|k| k.stars() * *n as u32))
        .sum();
    Ok(Stars { stars })
}
