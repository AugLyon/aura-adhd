use dioxus::prelude::*;

mod components;
mod screens;
use screens::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");

#[derive(Routable, Clone, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[route("/")]
    Home {},
    #[route("/login")]
    Login {},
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
    #[route("/parent/activity/:id")]
    ActivityEdit { id: i64 },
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
    rsx! {
        // shortcut: font loads from Google Fonts at runtime, falls back to system font offline; bundle the .ttf if the app must work offline
        document::Link { rel: "stylesheet", href: "https://fonts.googleapis.com/css2?family=Lexend:wght@400;600;700&display=swap" }
        document::Stylesheet { href: MAIN_CSS }
        Router::<Route> {}
    }
}
