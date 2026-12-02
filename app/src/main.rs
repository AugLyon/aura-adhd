use dioxus::prelude::*;

mod api;
mod auth;
mod native;
mod components;
mod screens;
use auth::Auth;
use screens::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");
const LEXEND_REGULAR: Asset = asset!("/assets/fonts/Lexend-Regular.ttf");
const LEXEND_SEMIBOLD: Asset = asset!("/assets/fonts/Lexend-SemiBold.ttf");
const LEXEND_BOLD: Asset = asset!("/assets/fonts/Lexend-Bold.ttf");

#[derive(Routable, Clone, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(BackBridge)]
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
    #[route("/parent/activity/:id/preview/:step")]
    ActivityPreview { id: i64, step: usize },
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
        // Asset URLs are hashed at build time, so the @font-face rules are written here instead of in main.css.
        style { "@font-face {{ font-family: 'Lexend'; font-weight: 400; src: url({LEXEND_REGULAR}); }} @font-face {{ font-family: 'Lexend'; font-weight: 600; src: url({LEXEND_SEMIBOLD}); }} @font-face {{ font-family: 'Lexend'; font-weight: 700; src: url({LEXEND_BOLD}); }}" }
        document::Stylesheet { href: MAIN_CSS }
        Router::<Route> {}
    }
}

/// Lets the Android Back key (see android/MainActivity.kt) use the router's history instead of closing the app.
#[component]
fn BackBridge() -> Element {
    let nav = navigator();
    // Reading the route re-renders this on every screen change; the history itself isn't reactive.
    let _route = use_route::<Route>();
    let can_go_back = nav.can_go_back();
    // The page answers the native side's question "can you go back?" from this flag.
    use_effect(use_reactive!(|can_go_back| {
        document::eval(&format!("window.__auraCanBack = {can_go_back}"));
    }));
    use_future(move || async move {
        let mut back = document::eval(
            r#"window.__auraBack = () => {
                if (!window.__auraCanBack) return 'exit';
                dioxus.send('back');
                return 'handled';
            };
            await new Promise(() => {});"#,
        );
        while back.recv::<String>().await.is_ok() {
            nav.go_back();
        }
    });
    rsx! { Outlet::<Route> {} }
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
