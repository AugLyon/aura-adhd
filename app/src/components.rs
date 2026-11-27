use crate::Route;
use dioxus::prelude::*;

pub const POBI_HAPPY: Asset = asset!("/assets/pobi/pobi-happy.svg");
pub const POBI_SPEAKING: Asset = asset!("/assets/pobi/pobi-speaking.svg");
pub const POBI_LISTENING: Asset = asset!("/assets/pobi/pobi-listening.svg");

pub const ICON_HAND: Asset = asset!("/assets/ionicons/hand-left-outline.svg");
pub const ICON_WIND: Asset = asset!("/assets/feather/wind.svg");
pub const ICON_HAPPY: Asset = asset!("/assets/ionicons/happy-outline.svg");
pub const ICON_SHIELD: Asset = asset!("/assets/ionicons/shield-outline.svg");
pub const ICON_SETTINGS: Asset = asset!("/assets/ionicons/settings-outline.svg");
pub const ICON_BACK: Asset = asset!("/assets/ionicons/chevron-back-outline.svg");
pub const ICON_MAIL: Asset = asset!("/assets/feather/mail.svg");
pub const ICON_LOCK: Asset = asset!("/assets/feather/lock.svg");
pub const ICON_EYE: Asset = asset!("/assets/feather/eye.svg");
pub const ICON_EYE_OFF: Asset = asset!("/assets/feather/eye-off.svg");

/// Monochrome icon that takes the surrounding text color.
#[component]
pub fn Icon(src: Asset, #[props(default = 24)] size: u32) -> Element {
    rsx! {
        span {
            class: "icon",
            "aria-hidden": "true",
            style: "--src: url({src}); width: {size}px; height: {size}px;",
        }
    }
}

#[component]
pub fn PrimaryButton(label: String, icon: Option<Asset>, onclick: EventHandler<MouseEvent>) -> Element {
    rsx! {
        button { class: "btn-primary", onclick: move |e| onclick.call(e),
            if let Some(icon) = icon {
                Icon { src: icon, size: 22 }
            }
            "{label}"
        }
    }
}

/// `variant`: "" (stone), "rose" or "dark".
#[component]
pub fn FeatureCard(
    icon: Asset,
    title: String,
    subtitle: String,
    #[props(default)] variant: String,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button { class: "feature-card {variant}", onclick: move |e| onclick.call(e),
            span { class: "tile", Icon { src: icon } }
            span {
                h2 { "{title}" }
                p { "{subtitle}" }
            }
        }
    }
}

/// Pobi's greeting card; `children` is the action under the message.
#[component]
pub fn PobiCard(label: String, message: String, pobi: Asset, children: Element) -> Element {
    rsx! {
        section { class: "pobi-card",
            div {
                div { class: "label", "{label}" }
                h2 { "{message}" }
                {children}
            }
            img { src: pobi, alt: "Pobi" }
        }
    }
}

const NAV_ITEMS: [(&str, Asset, Route); 5] = [
    ("Giao tiếp", ICON_HAND, Route::Aac {}),
    ("Bình yên", ICON_WIND, Route::Calm {}),
    ("Cảm xúc", ICON_HAPPY, Route::Stories {}),
    ("Lịch", ICON_SHIELD, Route::Routine {}),
    ("Cha mẹ", ICON_SETTINGS, Route::ParentGate {}),
];

/// Bottom navigation; only the Home screen has it in the design.
#[component]
pub fn NavBar() -> Element {
    rsx! {
        nav { class: "nav-bar",
            for (label, icon, to) in NAV_ITEMS {
                Link { class: "nav-item", to,
                    Icon { src: icon }
                    "{label}"
                }
            }
        }
    }
}
