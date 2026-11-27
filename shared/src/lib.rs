//! API types shared by `app` and `server`.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterReq {
    pub email: String,
    pub password: String,
    pub child_name: String,
    pub child_age: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginReq {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub email: String,
    pub child_name: String,
    pub child_age: u8,
}

/// Returned by register and login; `token` goes in `Authorization: Bearer <token>`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResp {
    pub token: String,
    pub profile: Profile,
}

/// Body of every non-2xx response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorBody {
    pub error: String,
}

/// Body of PUT /api/parent/pin and POST /api/parent/verify-pin. Exactly 4 digits.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PinReq {
    pub pin: String,
}

/// Parent gate state, returned by GET /api/parent/pin and POST /api/parent/verify-pin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PinStatus {
    pub has_pin: bool,
    /// True only in the response to a correct verify-pin.
    pub unlocked: bool,
    pub attempts_left: u8,
    /// Seconds until the gate unlocks again; 0 when not locked.
    pub locked_secs: u64,
}
