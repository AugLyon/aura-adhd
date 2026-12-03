//! Login state shared by every screen, persisted in the WebView's localStorage.
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use shared::{AuthResp, Profile};

const KEY: &str = "aura_session";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub token: String,
    pub profile: Profile,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Auth {
    /// Reading the saved session at startup.
    Loading,
    LoggedOut,
    LoggedIn(Session),
}

pub fn use_auth() -> Signal<Auth> {
    use_context()
}

pub fn session(auth: Signal<Auth>) -> Option<Session> {
    match auth() {
        Auth::LoggedIn(s) => Some(s),
        _ => None,
    }
}

// shortcut: token lives in WebView localStorage (app-private, not encrypted); move to Keychain/Keystore if the threat model needs it
async fn load() -> Option<Session> {
    let raw = document::eval(&format!("return localStorage.getItem('{KEY}')")).await.ok()?;
    serde_json::from_str(raw.as_str()?).ok()
}

fn save(session: Option<&Session>) {
    match session {
        Some(s) => {
            let eval = document::eval(&format!("localStorage.setItem('{KEY}', await dioxus.recv())"));
            let _ = eval.send(serde_json::to_string(s).expect("session serializes"));
        }
        None => {
            document::eval(&format!("localStorage.removeItem('{KEY}')"));
        }
    }
}

/// Startup: restore the saved session and check it with the server.
pub async fn restore(mut auth: Signal<Auth>) {
    let Some(saved) = load().await else {
        auth.set(Auth::LoggedOut);
        return;
    };
    match crate::api::me(&saved.token).await {
        Ok(profile) => sign_in(auth, Session { profile, ..saved }),
        Err(e) if e.is_unauthorized() => sign_out_local(auth),
        // Offline: keep the last known session.
        Err(_) => auth.set(Auth::LoggedIn(saved)),
    }
}

pub fn sign_in(mut auth: Signal<Auth>, session: Session) {
    save(Some(&session));
    // Another account's saved data and unsent events must not carry over to this one.
    spawn(crate::local::claim(session.profile.email.clone()));
    auth.set(Auth::LoggedIn(session));
}

pub fn from_resp(resp: AuthResp) -> Session {
    Session { token: resp.token, profile: resp.profile }
}

/// Keeps the device database: after an expired session the same parent logs in again and the unsent events still go out.
fn sign_out_local(mut auth: Signal<Auth>) {
    save(None);
    auth.set(Auth::LoggedOut);
}

pub async fn sign_out(auth: Signal<Auth>) {
    if let Some(s) = session(auth) {
        // Send what the child did before the device forgets it.
        crate::api::sync(&s.token).await;
        // Server-side cleanup is best effort; the device forgets the token either way.
        let _ = crate::api::logout(&s.token).await;
        crate::local::clear().await;
    }
    sign_out_local(auth);
}
