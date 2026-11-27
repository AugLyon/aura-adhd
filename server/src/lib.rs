use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::extract::{FromRequestParts, State};
use axum::http::{header, request::Parts, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use shared::{ApiErrorBody, AuthResp, LoginReq, Profile, RegisterReq};
use sqlx::SqlitePool;

pub fn app(db: SqlitePool) -> Router {
    Router::new()
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/me", get(me))
        .route("/api/parent/pin", get(pin::status).put(pin::set))
        .route("/api/parent/verify-pin", post(pin::verify))
        .route("/api/routine", get(routine::get).put(routine::put))
        .route("/api/aac/cards", get(aac::cards))
        .route("/api/aac/predict", get(aac::predict))
        .route("/api/stories", get(stories::list).post(stories::create))
        .route("/api/stories/{id}", get(stories::get).put(stories::update).delete(stories::delete))
        .route("/api/stories/{id}/approve", post(stories::approve))
        .route("/api/report/weekly", get(report::weekly))
        .route("/api/events", post(events::post))
        .route("/api/stars", get(events::stars))
        .with_state(db)
}

mod aac;
mod events;
mod pin;
mod report;
mod routine;
mod stories;

pub async fn migrate(db: &SqlitePool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!().run(db).await
}

// ---------- errors ----------

pub struct ApiError(StatusCode, &'static str);

const UNAUTHORIZED: ApiError = ApiError(StatusCode::UNAUTHORIZED, "Phiên đăng nhập không hợp lệ");
const BAD_LOGIN: ApiError = ApiError(StatusCode::UNAUTHORIZED, "Email hoặc mật khẩu không đúng");

fn bad_request(msg: &'static str) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg)
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(ApiErrorBody { error: self.1.into() })).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        eprintln!("db error: {e}");
        ApiError(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi máy chủ")
    }
}

// ---------- auth extractor ----------

/// Logged-in user, from `Authorization: Bearer <token>`.
pub struct AuthUser {
    pub id: i64,
    pub token: String,
}

impl FromRequestParts<SqlitePool> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, db: &SqlitePool) -> Result<Self, ApiError> {
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(UNAUTHORIZED)?;
        let id: i64 = sqlx::query_scalar("SELECT user_id FROM sessions WHERE token = ?")
            .bind(token)
            .fetch_optional(db)
            .await?
            .ok_or(UNAUTHORIZED)?;
        Ok(AuthUser { id, token: token.to_string() })
    }
}

// ---------- handlers ----------

async fn register(State(db): State<SqlitePool>, Json(req): Json<RegisterReq>) -> Result<(StatusCode, Json<AuthResp>), ApiError> {
    let email = req.email.trim().to_string();
    let child_name = req.child_name.trim().to_string();
    if email.len() > 254 || email.split('@').filter(|p| !p.is_empty()).count() != 2 {
        return Err(bad_request("Email không hợp lệ"));
    }
    if !(8..=128).contains(&req.password.chars().count()) {
        return Err(bad_request("Mật khẩu cần từ 8 đến 128 ký tự"));
    }
    if child_name.is_empty() || child_name.chars().count() > 50 {
        return Err(bad_request("Tên bé cần từ 1 đến 50 ký tự"));
    }
    if !(1..=18).contains(&req.child_age) {
        return Err(bad_request("Tuổi của bé không hợp lệ"));
    }

    let hash = hash_secret(req.password).await?;

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO users (email, password_hash, child_name, child_age) VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind(&email)
    .bind(&hash)
    .bind(&child_name)
    .bind(req.child_age as i64)
    .fetch_one(&db)
    .await
    .map_err(|e| match e.as_database_error() {
        Some(d) if d.is_unique_violation() => ApiError(StatusCode::CONFLICT, "Email này đã được đăng ký"),
        _ => e.into(),
    })?;

    routine::seed(&db, id).await?;
    stories::seed(&db, id).await?;
    let token = new_session(&db, id).await?;
    let profile = Profile { email, child_name, child_age: req.child_age };
    Ok((StatusCode::CREATED, Json(AuthResp { token, profile })))
}

async fn login(State(db): State<SqlitePool>, Json(req): Json<LoginReq>) -> Result<Json<AuthResp>, ApiError> {
    let row: Option<(i64, String, String, String, i64)> = sqlx::query_as(
        "SELECT id, password_hash, email, child_name, child_age FROM users WHERE email = ?",
    )
    .bind(req.email.trim())
    .fetch_optional(&db)
    .await?;
    // shortcut: unknown email skips hashing, so response time hints whether an email exists; add a dummy verify if that matters
    let (id, hash, email, child_name, child_age) = row.ok_or(BAD_LOGIN)?;

    if !verify_secret(req.password, hash).await {
        return Err(BAD_LOGIN);
    }

    let token = new_session(&db, id).await?;
    Ok(Json(AuthResp { token, profile: Profile { email, child_name, child_age: child_age as u8 } }))
}

async fn logout(State(db): State<SqlitePool>, user: AuthUser) -> Result<StatusCode, ApiError> {
    sqlx::query("DELETE FROM sessions WHERE token = ?").bind(&user.token).execute(&db).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn me(State(db): State<SqlitePool>, user: AuthUser) -> Result<Json<Profile>, ApiError> {
    let (email, child_name, child_age): (String, String, i64) =
        sqlx::query_as("SELECT email, child_name, child_age FROM users WHERE id = ?")
            .bind(user.id)
            .fetch_one(&db)
            .await?;
    Ok(Json(Profile { email, child_name, child_age: child_age as u8 }))
}

/// Argon2id hash, on a blocking thread so it doesn't stall the server.
async fn hash_secret(secret: String) -> Result<String, ApiError> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(secret.as_bytes(), &SaltString::generate(&mut OsRng))
            .map(|h| h.to_string())
    })
    .await
    .expect("hash task panicked")
    .map_err(|_| ApiError(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi máy chủ"))
}

async fn verify_secret(secret: String, hash: String) -> bool {
    tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash)
            .map(|h| Argon2::default().verify_password(secret.as_bytes(), &h).is_ok())
            .unwrap_or(false)
    })
    .await
    .expect("verify task panicked")
}

// shortcut: sessions never expire; add an expiry column + check if tokens must time out
async fn new_session(db: &SqlitePool, user_id: i64) -> Result<String, ApiError> {
    let token = uuid::Uuid::new_v4().simple().to_string();
    sqlx::query("INSERT INTO sessions (token, user_id) VALUES (?, ?)")
        .bind(&token)
        .bind(user_id)
        .execute(db)
        .await?;
    Ok(token)
}
