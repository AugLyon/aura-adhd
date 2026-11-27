//! AAC symbol cards and "what usually comes next" suggestions.
use crate::{ApiError, AuthUser};
use axum::extract::{Query, State};
use axum::Json;
use serde::Deserialize;
use shared::{AacCard, AacCategory};
use sqlx::SqlitePool;

type Row = (i64, String, String, String);

fn to_card((id, category, label, icon): Row) -> Option<AacCard> {
    Some(AacCard { id, category: AacCategory::parse(&category)?, label, icon })
}

pub async fn cards(State(db): State<SqlitePool>, _user: AuthUser) -> Result<Json<Vec<AacCard>>, ApiError> {
    let rows: Vec<Row> = sqlx::query_as("SELECT id, category, label, icon FROM aac_cards ORDER BY id").fetch_all(&db).await?;
    Ok(Json(rows.into_iter().filter_map(to_card).collect()))
}

#[derive(Deserialize)]
pub struct Last {
    last: i64,
}

/// Cards to offer after `last`; an unknown card simply has no suggestions.
pub async fn predict(State(db): State<SqlitePool>, _user: AuthUser, Query(q): Query<Last>) -> Result<Json<Vec<AacCard>>, ApiError> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT c.id, c.category, c.label, c.icon FROM aac_next n JOIN aac_cards c ON c.id = n.next_card_id
         WHERE n.card_id = ? ORDER BY n.position",
    )
    .bind(q.last)
    .fetch_all(&db)
    .await?;
    Ok(Json(rows.into_iter().filter_map(to_card).collect()))
}
