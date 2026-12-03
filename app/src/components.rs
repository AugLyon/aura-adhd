use crate::Route;
use dioxus::prelude::*;

pub const POBI_HAPPY: Asset = asset!("/assets/pobi/pobi-happy.svg");
pub const POBI_SPEAKING: Asset = asset!("/assets/pobi/pobi-speaking.svg");
pub const POBI_LISTENING: Asset = asset!("/assets/pobi/pobi-listening.svg");
pub const POBI_JUMP: Asset = asset!("/assets/stories/pobi-jump.jpg");

const COVER_HAIRCUT: Asset = asset!("/assets/stories/cover-haircut.jpg");
const COVER_DENTIST: Asset = asset!("/assets/stories/cover-dentist.jpg");
const HAIRCUT_PAGES: [Asset; 4] = [
    asset!("/assets/stories/haircut-1.jpg"),
    asset!("/assets/stories/haircut-2.jpg"),
    asset!("/assets/stories/haircut-3.jpg"),
    asset!("/assets/stories/haircut-4.jpg"),
];

// shortcut: illustrations are matched by keyword in the title because only two stories were illustrated; store an image per story if parents' stories need art
pub fn story_cover(title: &str) -> Option<Asset> {
    let t = title.to_lowercase();
    if t.contains("cắt tóc") {
        Some(COVER_HAIRCUT)
    } else if t.contains("khám răng") {
        Some(COVER_DENTIST)
    } else {
        None
    }
}

/// Illustration for page `i` (0-based) of a story.
pub fn story_page_art(title: &str, i: usize) -> Option<Asset> {
    title.to_lowercase().contains("cắt tóc").then(|| HAIRCUT_PAGES.get(i).copied()).flatten()
}

pub const ICON_HAND: Asset = asset!("/assets/ionicons/hand-left-outline.svg");
pub const ICON_WIND: Asset = asset!("/assets/feather/wind.svg");
pub const ICON_HAPPY: Asset = asset!("/assets/ionicons/happy-outline.svg");
pub const ICON_SHIELD: Asset = asset!("/assets/ionicons/shield-outline.svg");
pub const ICON_SETTINGS: Asset = asset!("/assets/ionicons/settings-outline.svg");
pub const ICON_BACK: Asset = asset!("/assets/ionicons/chevron-back-outline.svg");
pub const ICON_BACKSPACE: Asset = asset!("/assets/ionicons/backspace-outline.svg");
pub const ICON_INFO: Asset = asset!("/assets/ionicons/information-circle-outline.svg");
pub const ICON_LOCK_CLOSED: Asset = asset!("/assets/ionicons/lock-closed-outline.svg");
pub const ICON_TIMER: Asset = asset!("/assets/ionicons/timer-outline.svg");
pub const ICON_EDIT: Asset = asset!("/assets/feather/edit.svg");
pub const ICON_LOGOUT: Asset = asset!("/assets/ionicons/log-out-outline.svg");
pub const ICON_CHECKLIST: Asset = asset!("/assets/ionicons/list-outline.svg");
const ICON_CHECK_SQUARE: Asset = asset!("/assets/feather/check-square.svg");
const ICON_RESTAURANT: Asset = asset!("/assets/ionicons/restaurant-outline.svg");
const ICON_SUNRISE: Asset = asset!("/assets/feather/sunrise.svg");
const ICON_MOON: Asset = asset!("/assets/ionicons/moon-outline.svg");
const ICON_SUN: Asset = asset!("/assets/feather/sun.svg");

pub fn period_icon(p: shared::Period) -> Asset {
    match p {
        shared::Period::Morning => ICON_SUNRISE,
        shared::Period::Noon => ICON_SUN,
        shared::Period::Evening => ICON_MOON,
    }
}
const ICON_CLOCK: Asset = asset!("/assets/feather/clock.svg");
pub const ICON_REORDER: Asset = asset!("/assets/ionicons/reorder-three-outline.svg");

/// Image for an activity icon key (see `shared::ACTIVITY_ICONS`).
pub fn activity_icon(key: &str) -> Asset {
    match key {
        "hygiene" => ICON_TIMER,
        "chores" => ICON_CHECK_SQUARE,
        "meal" => ICON_RESTAURANT,
        "school" => ICON_SUNRISE,
        "sleep" => ICON_MOON,
        _ => ICON_CLOCK,
    }
}

pub const ICON_STAR: Asset = asset!("/assets/ionicons/star.svg");
pub const ICON_DONE: Asset = asset!("/assets/ionicons/checkmark-circle.svg");
pub const ICON_ARROW_RIGHT: Asset = asset!("/assets/ionicons/arrow-forward-outline.svg");
pub const ICON_CLOSE: Asset = asset!("/assets/ionicons/close-outline.svg");
pub const ICON_VOLUME: Asset = asset!("/assets/ionicons/volume-high-outline.svg");
pub const ICON_BOOK: Asset = asset!("/assets/ionicons/book-outline.svg");
pub const ICON_CALENDAR: Asset = asset!("/assets/ionicons/calendar-outline.svg");
pub const ICON_CHART: Asset = asset!("/assets/ionicons/bar-chart-outline.svg");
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

/// NFR-PERF-04: shown while something loads. It fades in only after 300 ms, so quick loads never flash it.
#[component]
pub fn Loading() -> Element {
    rsx! {
        div { class: "shimmer", role: "status", "aria-label": "Đang tải",
            span {} span {} span {}
        }
    }
}

/// Honey-jar timer: `level` 0.0 (empty) to 1.0 (full); CSS animates each change over one second.
#[component]
pub fn LiquidTimer(level: f64) -> Element {
    let pct = (level.clamp(0.0, 1.0) * 100.0).round();
    rsx! {
        div { class: "jar", role: "img", "aria-label": "Bình mật ong còn {pct}%",
            div { class: "jar-lid" }
            div { class: "jar-body",
                div { class: "jar-honey", style: "height: {pct}%" }
                span { class: "jar-shine" }
                span { class: "bubble one" }
                span { class: "bubble two" }
            }
        }
    }
}

/// Star counter pill in the child screens' top bar.
#[component]
pub fn StarCount(stars: u32) -> Element {
    rsx! {
        span { class: "star-count", "aria-label": "{stars} sao",
            Icon { src: ICON_STAR, size: 16 }
            "{stars}"
        }
    }
}

pub const PIN_LEN: usize = 4;

/// Keypad input: `Some(d)` adds a digit, `None` deletes the last one.
pub fn pin_press(pin: &str, key: Option<char>) -> String {
    let mut pin = pin.to_string();
    match key {
        Some(d) if pin.len() < PIN_LEN => pin.push(d),
        Some(_) => {}
        None => {
            pin.pop();
        }
    }
    pin
}

/// Four PIN dots, filled up to `filled`.
#[component]
pub fn PinDots(filled: usize) -> Element {
    rsx! {
        div { class: "pin-dots", role: "img", "aria-label": "Đã nhập {filled}/{PIN_LEN} số",
            for i in 0..PIN_LEN {
                span { class: if i < filled { "dot on" } else { "dot" } }
            }
        }
    }
}

/// 3×4 number pad: 1–9, blank, 0, delete.
#[component]
pub fn PinPad(disabled: bool, onkey: EventHandler<Option<char>>) -> Element {
    rsx! {
        div { class: "pin-pad",
            for d in ['1', '2', '3', '4', '5', '6', '7', '8', '9'] {
                button { class: "key", disabled, onclick: move |_| onkey.call(Some(d)), "{d}" }
            }
            span {}
            button { class: "key", disabled, onclick: move |_| onkey.call(Some('0')), "0" }
            button { class: "key del", disabled, "aria-label": "Xóa chữ số", onclick: move |_| onkey.call(None),
                Icon { src: ICON_BACKSPACE }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn illustrations_follow_the_story_title() {
        assert!(story_cover("Đi cắt tóc cùng mẹ").is_some());
        assert!(story_cover("Đi khám răng").is_some());
        assert!(story_cover("Chia sẻ đồ chơi").is_none());
        assert!(story_page_art("Đi cắt tóc cùng mẹ", 3).is_some());
        assert!(story_page_art("Đi cắt tóc cùng mẹ", 4).is_none());
        assert!(story_page_art("Đi khám răng", 0).is_none());
    }
    use super::{pin_press, story_cover, story_page_art};

    #[test]
    fn pin_press_caps_at_four_and_deletes() {
        let mut pin = String::new();
        for d in "123456".chars() {
            pin = pin_press(&pin, Some(d));
        }
        assert_eq!(pin, "1234");
        assert_eq!(pin_press(&pin, None), "123");
        assert_eq!(pin_press("", None), "");
    }
}
