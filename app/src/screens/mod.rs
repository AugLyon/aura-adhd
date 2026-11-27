#![allow(unused_braces)] // false positive from #[component] on one-line bodies
mod home;
mod login;
pub use home::Home;
pub use login::Login;

use crate::components::{Icon, ICON_BACK};
use dioxus::prelude::*;

/// Screen not built yet: back button + title. Each one is replaced in its own step.
#[component]
fn Placeholder(title: String, children: Element) -> Element {
    rsx! {
        div { class: "screen",
            header { class: "back-header",
                button { class: "back-btn", "aria-label": "Quay lại", onclick: |_| navigator().go_back(),
                    Icon { src: ICON_BACK }
                }
                h2 { "{title}" }
            }
            div { class: "screen-body",
                p { "Màn hình này sẽ được làm ở bước sau." }
                {children}
            }
        }
    }
}

#[component]
pub fn Aac() -> Element { rsx! { Placeholder { title: "Giao tiếp" } } }
#[component]
pub fn Calm() -> Element { rsx! { Placeholder { title: "Góc Bình Yên" } } }
#[component]
pub fn Stories() -> Element { rsx! { Placeholder { title: "Cảm xúc" } } }
#[component]
pub fn StoryRead(id: i64) -> Element { rsx! { Placeholder { title: "Truyện #{id}" } } }
#[component]
pub fn Routine() -> Element { rsx! { Placeholder { title: "Thời gian biểu" } } }
#[component]
pub fn ParentGate() -> Element {
    let auth = crate::auth::use_auth();
    // shortcut: logout sits here until the PIN-gated parent area exists (Step 5)
    rsx! {
        Placeholder { title: "Phụ huynh",
            button { class: "btn-outline block", onclick: move |_| crate::auth::sign_out(auth), "Đăng xuất" }
        }
    }
}
#[component]
pub fn ParentSchedule() -> Element { rsx! { Placeholder { title: "Thời gian biểu" } } }
#[component]
pub fn ActivityEdit(id: i64) -> Element { rsx! { Placeholder { title: "Sửa hoạt động #{id}" } } }
#[component]
pub fn StoryEdit(id: i64) -> Element { rsx! { Placeholder { title: "Sửa truyện #{id}" } } }
#[component]
pub fn ParentReport() -> Element { rsx! { Placeholder { title: "Báo cáo tuần" } } }
