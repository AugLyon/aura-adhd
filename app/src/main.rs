use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        main { style: "font-family: system-ui; padding: 48px 24px;",
            h1 { "AURA" }
            p { "Xin chào!" }
        }
    }
}
