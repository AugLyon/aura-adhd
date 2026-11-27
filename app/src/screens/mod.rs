#![allow(unused_braces)] // false positive from #[component] on one-line bodies
mod aac;
mod calm;
mod home;
mod login;
mod parent;
mod routine;
mod stories;
pub use aac::Aac;
pub use calm::Calm;
pub use home::Home;
pub use login::Login;
pub use routine::Routine;
pub use stories::{StoryRead, Stories};
pub use parent::{ActivityEdit, ActivityNew, ActivitySteps, Draft, ParentGate, ParentSchedule, ParentStories, StoryEdit};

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
pub fn ParentReport() -> Element { rsx! { Placeholder { title: "Báo cáo tuần" } } }
