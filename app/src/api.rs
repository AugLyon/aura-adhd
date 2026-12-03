//! One function per server endpoint. GETs fall back to the device's copy when offline;
//! events go to the device's outbox first and are synced in batches (see [`crate::local`]).
use serde::de::DeserializeOwned;
use crate::local;
use shared::{
    AacCard, Activity, ApiErrorBody, AuthResp, EventKind, EventReq, LoginReq, NewStory, Period, PinReq, PinStatus, Profile, RegisterReq, Stars,
    Story, StorySummary, UpdateStory, WeeklyReport, PIN_LOCK_SECS, PIN_MAX_ATTEMPTS,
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

/// GET `path`; the answer is kept on the device and returned instead when the server can't be reached.
async fn get_cached<T: DeserializeOwned>(token: &str, path: &str) -> Result<T, ApiError> {
    let invalid = |_| ApiError { status: None, message: "Dữ liệu đã lưu không hợp lệ".into() };
    match send::<serde_json::Value>(CLIENT.get(format!("{BASE}{path}")).bearer_auth(token)).await {
        Ok(v) => {
            local::cache_put(path, &v.to_string()).await;
            serde_json::from_value(v).map_err(invalid)
        }
        Err(e) if e.status.is_none() => match local::cache_get(path).await {
            Some(json) => serde_json::from_str(&json).map_err(invalid),
            None => Err(e),
        },
        Err(e) => Err(e),
    }
}

pub async fn me(token: &str) -> Result<Profile, ApiError> {
    get_cached(token, "/api/v1/me").await
}

pub async fn pin_status(token: &str) -> Result<PinStatus, ApiError> {
    get_cached(token, "/api/v1/parent/pin").await
}

pub async fn set_pin(token: &str, pin: &str) -> Result<(), ApiError> {
    let req = CLIENT.put(format!("{BASE}/api/v1/parent/pin")).bearer_auth(token).json(&PinReq { pin: pin.into() });
    send::<()>(req).await?;
    remember_pin(pin).await;
    Ok(())
}

const PIN_HASH_KEY: &str = "device:pin_hash";
const PIN_LOCK_KEY: &str = "device:pin_lock";

/// After the server accepts a PIN, keep its Argon2 hash on the device so the gate also opens offline.
async fn remember_pin(pin: &str) {
    let pin = pin.to_string();
    if let Ok(Ok(hash)) = tokio::task::spawn_blocking(move || pin_hash(&pin)).await {
        local::cache_put(PIN_HASH_KEY, &hash).await;
    }
}

fn pin_hash(pin: &str) -> Result<String, argon2::password_hash::Error> {
    use argon2::password_hash::{rand_core::OsRng, PasswordHasher, SaltString};
    Ok(argon2::Argon2::default().hash_password(pin.as_bytes(), &SaltString::generate(&mut OsRng))?.to_string())
}

fn pin_matches(pin: &str, hash: &str) -> bool {
    use argon2::password_hash::{PasswordHash, PasswordVerifier};
    PasswordHash::new(hash).is_ok_and(|h| argon2::Argon2::default().verify_password(pin.as_bytes(), &h).is_ok())
}

pub async fn verify_pin(token: &str, pin: &str) -> Result<PinStatus, ApiError> {
    let req = CLIENT.post(format!("{BASE}/api/v1/parent/verify-pin")).bearer_auth(token).json(&PinReq { pin: pin.into() });
    match send::<PinStatus>(req).await {
        Ok(st) => {
            if st.unlocked {
                remember_pin(pin).await;
            }
            Ok(st)
        }
        Err(e) if e.status.is_none() => verify_pin_offline(pin).await.ok_or(e),
        Err(e) => Err(e),
    }
}

/// Offline: check against the hash kept on the device, with the same 5 tries / 60 s lock as the server.
/// `None` when this device has never unlocked the gate online.
async fn verify_pin_offline(pin: &str) -> Option<PinStatus> {
    let hash = local::cache_get(PIN_HASH_KEY).await?;
    let now = now_secs();
    let (failures, locked_until): (u8, i64) = local::cache_get(PIN_LOCK_KEY).await.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or((0, 0));
    let (st, next) = pin_attempt(now, failures, locked_until, || pin_matches(pin, &hash));
    local::cache_put(PIN_LOCK_KEY, &serde_json::to_string(&next).expect("tuple serializes")).await;
    Some(st)
}

/// One offline attempt: the answer and the new (failures, locked_until). `check` runs only when not locked.
fn pin_attempt(now: i64, failures: u8, locked_until: i64, check: impl FnOnce() -> bool) -> (PinStatus, (u8, i64)) {
    let status = |unlocked, failures: u8, locked_secs| PinStatus {
        has_pin: true,
        unlocked,
        attempts_left: PIN_MAX_ATTEMPTS.saturating_sub(failures),
        locked_secs,
    };
    if locked_until > now {
        return (status(false, 0, (locked_until - now) as u64), (0, locked_until));
    }
    if check() {
        return (status(true, 0, 0), (0, 0));
    }
    let failures = failures + 1;
    if failures >= PIN_MAX_ATTEMPTS {
        let until = now + PIN_LOCK_SECS as i64;
        (status(false, 0, PIN_LOCK_SECS), (0, until))
    } else {
        (status(false, failures, 0), (failures, 0))
    }
}

fn now_secs() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

pub async fn get_routine(token: &str, period: Period) -> Result<Vec<Activity>, ApiError> {
    get_cached(token, &format!("/api/v1/routine?period={}", period.as_str())).await
}

// shortcut: parent edits need the network (the child's screens don't); queue them like events if parents must edit offline
pub async fn put_routine(token: &str, period: Period, list: &[Activity]) -> Result<Vec<Activity>, ApiError> {
    let path = format!("/api/v1/routine?period={}", period.as_str());
    let saved: Vec<Activity> = send(CLIENT.put(format!("{BASE}{path}")).bearer_auth(token).json(list)).await?;
    local::cache_put(&path, &serde_json::to_string(&saved).expect("routine serializes")).await;
    Ok(saved)
}

pub async fn aac_cards(token: &str) -> Result<Vec<AacCard>, ApiError> {
    get_cached(token, "/api/v1/aac/cards").await
}

pub async fn list_stories(token: &str, approved_only: bool) -> Result<Vec<StorySummary>, ApiError> {
    let q = if approved_only { "?status=approved" } else { "" };
    get_cached(token, &format!("/api/v1/stories{q}")).await
}

pub async fn get_story(token: &str, id: i64) -> Result<Story, ApiError> {
    get_cached(token, &format!("/api/v1/stories/{id}")).await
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
    get_cached(token, &format!("/api/v1/report/weekly?tz={tz_min}")).await
}

/// Records what the child did: on the device first, then synced. Never lost offline (REQ-08).
/// Returns the stars including this event, counted by the server when it is reachable.
pub async fn post_event(token: &str, kind: EventKind, detail: &str) -> Result<Stars, ApiError> {
    let event = EventReq { kind, detail: detail.into(), client_event_id: Some(uuid::Uuid::new_v4().to_string()), created_at: Some(now_secs()) };
    if !local::enqueue(&event).await {
        // No device database: send it now, as before.
        return send(CLIENT.post(format!("{BASE}/api/v1/events")).bearer_auth(token).json(&[event])).await;
    }
    sync(token).await;
    get_stars(token).await
}

/// 50 KB of JSON per request (NFR-RES-03).
const SYNC_BATCH_BYTES: usize = 50 * 1024;

/// Sends waiting events in batches until the outbox is empty or the server can't be reached.
/// Safe to run twice at once: the server ignores event ids it already has.
pub async fn sync(token: &str) {
    loop {
        let batch = local::outbox_batch(SYNC_BATCH_BYTES).await;
        if batch.is_empty() {
            return;
        }
        match send::<Stars>(CLIENT.post(format!("{BASE}/api/v1/events")).bearer_auth(token).json(&batch)).await {
            Ok(stars) => {
                local::outbox_remove(&batch).await;
                local::cache_put(STARS_PATH, &serde_json::to_string(&stars).expect("stars serialize")).await;
            }
            Err(_) => return,
        }
    }
}

const STARS_PATH: &str = "/api/v1/stars";

/// The server's count plus what is still waiting in the outbox.
pub async fn get_stars(token: &str) -> Result<Stars, ApiError> {
    let server: Stars = get_cached(token, STARS_PATH).await.or_else(|e| if e.status.is_none() { Ok(Stars { stars: 0 }) } else { Err(e) })?;
    Ok(Stars { stars: server.stars + local::pending_stars().await })
}

pub async fn logout(token: &str) -> Result<(), ApiError> {
    let res = CLIENT.post(format!("{BASE}/api/v1/auth/logout")).bearer_auth(token).send().await;
    res.map(|_| ()).map_err(|_| ApiError { status: None, message: "Không kết nối được máy chủ.".into() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_pin_locks_after_five_wrong_tries_for_a_minute() {
        let (mut failures, mut until) = (0, 0);
        for left in (1..PIN_MAX_ATTEMPTS).rev() {
            let (st, next) = pin_attempt(100, failures, until, || false);
            assert_eq!((st.unlocked, st.attempts_left, st.locked_secs), (false, left, 0));
            (failures, until) = next;
        }
        let (st, (f, u)) = pin_attempt(100, failures, until, || false);
        assert_eq!((st.locked_secs, f, u), (PIN_LOCK_SECS, 0, 100 + PIN_LOCK_SECS as i64));
        // While locked, the PIN isn't even checked.
        let (st, _) = pin_attempt(130, f, u, || panic!("checked while locked"));
        assert_eq!(st.locked_secs, 30);
        // After the lock, the right PIN opens and resets the count.
        let (st, next) = pin_attempt(200, f, u, || true);
        assert!(st.unlocked);
        assert_eq!(next, (0, 0));
    }

    #[test]
    fn device_pin_hash_checks_the_pin() {
        let hash = pin_hash("2468").unwrap();
        assert!(pin_matches("2468", &hash));
        assert!(!pin_matches("1111", &hash));
        assert!(!pin_matches("2468", "not a hash"));
    }
}
