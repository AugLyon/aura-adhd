//! One function per server endpoint.
use serde::de::DeserializeOwned;
use shared::{
    AacCard, Activity, ApiErrorBody, AuthResp, EventKind, EventReq, LoginReq, NewStory, Period, PinReq, PinStatus, Profile, RegisterReq, Stars,
    Story, StorySummary, UpdateStory, WeeklyReport,
};
use std::sync::LazyLock;
use std::time::Duration;

/// Set `AURA_API` at build time to point at another server.
/// The Android emulator reaches the host machine as 10.0.2.2.
const BASE: &str = match option_env!("AURA_API") {
    Some(url) => url,
    None if cfg!(target_os = "android") => "http://10.0.2.2:3000",
    None => "http://127.0.0.1:3000",
};

static CLIENT: LazyLock<reqwest::Client> =
    LazyLock::new(|| reqwest::Client::builder().timeout(Duration::from_secs(10)).build().expect("http client"));

#[derive(Debug, Clone, PartialEq)]
pub struct ApiError {
    /// `None` when the server could not be reached.
    pub status: Option<u16>,
    pub message: String,
}

impl ApiError {
    pub fn is_unauthorized(&self) -> bool {
        self.status == Some(401)
    }
}

async fn send<T: DeserializeOwned>(req: reqwest::RequestBuilder) -> Result<T, ApiError> {
    let offline = |_| ApiError { status: None, message: "Không kết nối được máy chủ. Bạn thử lại nhé.".into() };
    let res = req.send().await.map_err(offline)?;
    let status = res.status();
    if status.is_success() {
        let bytes = res.bytes().await.map_err(offline)?;
        // 204 No Content has an empty body; read it as `null` so `T = ()` works.
        let body: &[u8] = if bytes.is_empty() { b"null" } else { &bytes };
        return serde_json::from_slice(body).map_err(|_| ApiError { status: Some(status.as_u16()), message: "Dữ liệu từ máy chủ không hợp lệ".into() });
    }
    let message = res
        .json::<ApiErrorBody>()
        .await
        .map(|b| b.error)
        .unwrap_or_else(|_| format!("Lỗi máy chủ ({status})"));
    Err(ApiError { status: Some(status.as_u16()), message })
}

pub async fn register(req: &RegisterReq) -> Result<AuthResp, ApiError> {
    send(CLIENT.post(format!("{BASE}/api/v1/auth/register")).json(req)).await
}

pub async fn login(req: &LoginReq) -> Result<AuthResp, ApiError> {
    send(CLIENT.post(format!("{BASE}/api/v1/auth/login")).json(req)).await
}

pub async fn me(token: &str) -> Result<Profile, ApiError> {
    send(CLIENT.get(format!("{BASE}/api/v1/me")).bearer_auth(token)).await
}

pub async fn pin_status(token: &str) -> Result<PinStatus, ApiError> {
    send(CLIENT.get(format!("{BASE}/api/v1/parent/pin")).bearer_auth(token)).await
}

pub async fn set_pin(token: &str, pin: &str) -> Result<(), ApiError> {
    let req = CLIENT.put(format!("{BASE}/api/v1/parent/pin")).bearer_auth(token).json(&PinReq { pin: pin.into() });
    send(req).await
}

pub async fn verify_pin(token: &str, pin: &str) -> Result<PinStatus, ApiError> {
    send(CLIENT.post(format!("{BASE}/api/v1/parent/verify-pin")).bearer_auth(token).json(&PinReq { pin: pin.into() })).await
}

pub async fn get_routine(token: &str, period: Period) -> Result<Vec<Activity>, ApiError> {
    send(CLIENT.get(format!("{BASE}/api/v1/routine?period={}", period.as_str())).bearer_auth(token)).await
}

pub async fn put_routine(token: &str, period: Period, list: &[Activity]) -> Result<Vec<Activity>, ApiError> {
    send(CLIENT.put(format!("{BASE}/api/v1/routine?period={}", period.as_str())).bearer_auth(token).json(list)).await
}

pub async fn aac_cards(token: &str) -> Result<Vec<AacCard>, ApiError> {
    send(CLIENT.get(format!("{BASE}/api/v1/aac/cards")).bearer_auth(token)).await
}

pub async fn aac_predict(token: &str, last: i64) -> Result<Vec<AacCard>, ApiError> {
    send(CLIENT.get(format!("{BASE}/api/v1/aac/predict?last={last}")).bearer_auth(token)).await
}

pub async fn list_stories(token: &str, approved_only: bool) -> Result<Vec<StorySummary>, ApiError> {
    let q = if approved_only { "?status=approved" } else { "" };
    send(CLIENT.get(format!("{BASE}/api/v1/stories{q}")).bearer_auth(token)).await
}

pub async fn get_story(token: &str, id: i64) -> Result<Story, ApiError> {
    send(CLIENT.get(format!("{BASE}/api/v1/stories/{id}")).bearer_auth(token)).await
}

pub async fn create_story(token: &str, req: &NewStory) -> Result<Story, ApiError> {
    send(CLIENT.post(format!("{BASE}/api/v1/stories")).bearer_auth(token).json(req)).await
}

pub async fn update_story(token: &str, id: i64, req: &UpdateStory) -> Result<Story, ApiError> {
    send(CLIENT.put(format!("{BASE}/api/v1/stories/{id}")).bearer_auth(token).json(req)).await
}

pub async fn approve_story(token: &str, id: i64) -> Result<Story, ApiError> {
    send(CLIENT.post(format!("{BASE}/api/v1/stories/{id}/approve")).bearer_auth(token)).await
}

pub async fn delete_story(token: &str, id: i64) -> Result<(), ApiError> {
    send(CLIENT.delete(format!("{BASE}/api/v1/stories/{id}")).bearer_auth(token)).await
}

pub async fn weekly_report(token: &str, tz_min: i64) -> Result<WeeklyReport, ApiError> {
    send(CLIENT.get(format!("{BASE}/api/v1/report/weekly?tz={tz_min}")).bearer_auth(token)).await
}

pub async fn post_event(token: &str, kind: EventKind, detail: &str) -> Result<Stars, ApiError> {
    let req = EventReq { kind, detail: detail.into() };
    send(CLIENT.post(format!("{BASE}/api/v1/events")).bearer_auth(token).json(&req)).await
}

pub async fn get_stars(token: &str) -> Result<Stars, ApiError> {
    send(CLIENT.get(format!("{BASE}/api/v1/stars")).bearer_auth(token)).await
}

pub async fn logout(token: &str) -> Result<(), ApiError> {
    let res = CLIENT.post(format!("{BASE}/api/v1/auth/logout")).bearer_auth(token).send().await;
    res.map(|_| ()).map_err(|_| ApiError { status: None, message: "Không kết nối được máy chủ.".into() })
}
