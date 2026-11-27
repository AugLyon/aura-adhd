use dioxus::prelude::*;

mod api;
mod auth;
mod native;
mod components;
mod screens;
use auth::Auth;
use screens::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");

#[derive(Routable, Clone, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[route("/login")]
    Login {},
    #[layout(RequireAuth)]
    #[route("/")]
    Home {},
    #[route("/aac")]
    Aac {},
    #[route("/calm")]
    Calm {},
    #[route("/stories")]
    Stories {},
    #[route("/stories/:id")]
    StoryRead { id: i64 },
    #[route("/routine")]
    Routine {},
    #[route("/parent")]
    ParentGate {},
    #[route("/parent/schedule")]
    ParentSchedule {},
    #[route("/parent/activity/new")]
    ActivityNew {},
    #[route("/parent/activity/:id")]
    ActivityEdit { id: i64 },
    #[route("/parent/activity/:id/steps")]
    ActivitySteps { id: i64 },
    #[route("/parent/stories")]
    ParentStories {},
    #[route("/parent/stories/:id")]
    StoryEdit { id: i64 },
    #[route("/parent/report")]
    ParentReport {},
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let auth = use_context_provider(|| Signal::new(Auth::Loading));
    use_context_provider(|| Signal::new(Draft::default()));
    use_context_provider(|| Signal::new(std::collections::HashSet::<String>::new())); // routine::DoneToday
    use_context_provider(|| Signal::new(false)); // stories::ShelfOpen
    use_future(move || auth::restore(auth));

    rsx! {
        // shortcut: font loads from Google Fonts at runtime, falls back to system font offline; bundle the .ttf if the app must work offline
        document::Link { rel: "stylesheet", href: "https://fonts.googleapis.com/css2?family=Lexend:wght@400;600;700&display=swap" }
        document::Stylesheet { href: MAIN_CSS }
        Router::<Route> {}
    }
}

/// Every route except /login: wait for the saved session, send logged-out users to /login.
#[component]
fn RequireAuth() -> Element {
    let auth = auth::use_auth();
    let nav = navigator();
    use_effect(move || {
        if auth() == Auth::LoggedOut {
            nav.replace(Route::Login {});
        }
    });
    match auth() {
        Auth::LoggedIn(_) => rsx! { Outlet::<Route> {} },
        _ => rsx! {},
    }
}
