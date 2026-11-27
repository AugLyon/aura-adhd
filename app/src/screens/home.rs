use crate::components::*;
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    let nav = navigator();
    // RequireAuth only renders this screen when logged in.
    let Some(session) = crate::auth::session(crate::auth::use_auth()) else { return rsx! {} };
    let (child_name, child_age) = (session.profile.child_name, session.profile.child_age);
    let initial = child_name.split_whitespace().last().and_then(|w| w.chars().next()).unwrap_or('?');

    rsx! {
        div { class: "screen",
            div { class: "screen-body home",
                header { class: "home-header",
                    div {
                        div { class: "brand", "AURA" }
                        p { "Chào buổi sáng!" }
                    }
                    div { class: "child",
                        div {
                            h2 { "{child_name}" }
                            p { "{child_age} tuổi" }
                        }
                        div { class: "avatar", "{initial}" }
                    }
                }
                PobiCard {
                    label: "Pobi ở đây cùng bé",
                    message: "Chào bé! Hôm nay mình cùng khám phá nhé!",
                    pobi: POBI_HAPPY,
                    PrimaryButton { label: "Giao tiếp", icon: ICON_HAND, onclick: move |_| { nav.push(Route::Aac {}); } }
                }
                h2 { class: "section-title", "Hôm nay bé muốn làm gì?" }
                FeatureCard { icon: ICON_WIND, title: "Góc Bình Yên", subtitle: "Thở chậm và thư giãn cùng Pobi.",
                    onclick: move |_| { nav.push(Route::Calm {}); } }
                FeatureCard { icon: ICON_HAPPY, title: "Cảm xúc", subtitle: "Khám phá và nhận biết cảm xúc.", variant: "rose",
                    onclick: move |_| { nav.push(Route::Stories {}); } }
                FeatureCard { icon: ICON_SHIELD, title: "Thời gian biểu", subtitle: "Các hoạt động trong ngày của bé.", variant: "dark",
                    onclick: move |_| { nav.push(Route::Routine {}); } }
                FeatureCard { icon: ICON_SETTINGS, title: "Phụ huynh", subtitle: "Cài đặt cho bé · vào bằng PIN.",
                    onclick: move |_| { nav.push(Route::ParentGate {}); } }
            }
            NavBar {}
        }
    }
}
