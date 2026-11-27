use dioxus::prelude::*;

mod components;
use components::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut selected = use_signal(|| None::<usize>);

    rsx! {
        // shortcut: font loads from Google Fonts at runtime, falls back to system font offline; bundle the .ttf if the app must work offline
        document::Link { rel: "stylesheet", href: "https://fonts.googleapis.com/css2?family=Lexend:wght@400;600;700&display=swap" }
        document::Stylesheet { href: MAIN_CSS }

        // Step 1 component demo; replaced by the Home screen in Step 2.
        main { style: "display: flex; flex-direction: column; gap: 16px; padding: 64px 16px 24px;",
            PobiCard {
                label: "Pobi ở đây cùng bé",
                message: "Chào bé! Hôm nay mình cùng khám phá nhé!",
                pobi: POBI_HAPPY,
                PrimaryButton { label: "Giao tiếp", icon: ICON_HAND, onclick: |_| {} }
            }
            h2 { "Hôm nay bé muốn làm gì?" }
            FeatureCard { icon: ICON_WIND, title: "Góc Bình Yên", subtitle: "Thở chậm và thư giãn cùng Pobi.", onclick: |_| {} }
            FeatureCard { icon: ICON_HAPPY, title: "Cảm xúc", subtitle: "Khám phá và nhận biết cảm xúc.", variant: "rose", onclick: |_| {} }
            FeatureCard { icon: ICON_SHIELD, title: "Thời gian biểu", subtitle: "Các hoạt động trong ngày của bé.", variant: "dark", onclick: |_| {} }
            FeatureCard { icon: ICON_SETTINGS, title: "Phụ huynh", subtitle: "Cài đặt cho bé · vào bằng PIN.", onclick: |_| {} }
        }
        NavBar { selected: selected(), onselect: move |i| selected.set(Some(i)) }
    }
}
