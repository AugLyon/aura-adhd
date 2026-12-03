//! S1 Giao tiếp: pick up to 4 symbol cards, Pobi suggests the next word, the sentence is read aloud.
use crate::auth::{self, use_auth};
use crate::components::*;
use crate::{api, native};
use dioxus::prelude::*;
use shared::{AacCard, AacCategory, EventKind};

pub const MAX_CARDS: usize = 4;

/// Adds `card` unless the sentence already has [`MAX_CARDS`]; returns whether it was added.
pub fn add_card(sentence: &mut Vec<AacCard>, card: AacCard) -> bool {
    if sentence.len() >= MAX_CARDS {
        return false;
    }
    sentence.push(card);
    true
}

/// "Con muốn nước": first card as written, the rest in lowercase so it reads like a sentence.
pub fn sentence_text(sentence: &[AacCard]) -> String {
    sentence
        .iter()
        .enumerate()
        .map(|(i, c)| if i == 0 { c.label.clone() } else { c.label.to_lowercase() })
        .collect::<Vec<_>>()
        .join(" ")
}

const ICON_TRASH: Asset = asset!("/assets/ionicons/trash-outline.svg");

/// Image for an icon key the app ships; a placeholder for any other key.
pub fn card_icon(key: &str) -> Asset {
    known_icon(key).unwrap_or(asset!("/assets/ionicons/help-outline.svg"))
}

/// Card image for an icon key stored on the server; `None` for a key the app has no image for (shown as a text card).
pub fn known_icon(key: &str) -> Option<Asset> {
    Some(match key {
        "hand-left" => asset!("/assets/ionicons/hand-left-outline.svg"),
        "thumbs-down" => asset!("/assets/ionicons/thumbs-down-outline.svg"),
        "help-buoy" => asset!("/assets/ionicons/help-buoy-outline.svg"),
        "body" => asset!("/assets/ionicons/body-outline.svg"),
        "bed" => asset!("/assets/ionicons/bed-outline.svg"),
        "home" => asset!("/assets/ionicons/home-outline.svg"),
        "happy" => asset!("/assets/ionicons/happy-outline.svg"),
        "sad" => asset!("/assets/ionicons/sad-outline.svg"),
        "flame" => asset!("/assets/ionicons/flame-outline.svg"),
        "alert-circle" => asset!("/assets/ionicons/alert-circle-outline.svg"),
        "eye" => asset!("/assets/ionicons/eye-outline.svg"),
        "battery-dead" => asset!("/assets/ionicons/battery-dead-outline.svg"),
        "water" => asset!("/assets/ionicons/water-outline.svg"),
        "cafe" => asset!("/assets/ionicons/cafe-outline.svg"),
        "restaurant" => asset!("/assets/ionicons/restaurant-outline.svg"),
        "pizza" => asset!("/assets/ionicons/pizza-outline.svg"),
        "nutrition" => asset!("/assets/ionicons/nutrition-outline.svg"),
        "leaf" => asset!("/assets/ionicons/leaf-outline.svg"),
        "add-circle" => asset!("/assets/ionicons/add-circle-outline.svg"),
        "heart" => asset!("/assets/ionicons/heart-outline.svg"),
        "walk" => asset!("/assets/ionicons/walk-outline.svg"),
        "school" => asset!("/assets/ionicons/school-outline.svg"),
        "rainy" => asset!("/assets/ionicons/rainy-outline.svg"),
        "color-palette" => asset!("/assets/ionicons/color-palette-outline.svg"),
        "book" => asset!("/assets/ionicons/book-outline.svg"),
        "tv" => asset!("/assets/ionicons/tv-outline.svg"),
        "football" => asset!("/assets/ionicons/football-outline.svg"),
        "car" => asset!("/assets/ionicons/car-outline.svg"),
        "extension-puzzle" => asset!("/assets/ionicons/extension-puzzle-outline.svg"),
        "paw" => asset!("/assets/ionicons/paw-outline.svg"),
        "musical-notes" => asset!("/assets/ionicons/musical-notes-outline.svg"),
        "flower" => asset!("/assets/ionicons/flower-outline.svg"),
        _ => return None,
    })
}

#[component]
pub fn Aac() -> Element {
    let auth = use_auth();
    let nav = navigator();
    let token = auth::session(auth).map(|s| s.token).unwrap_or_default();

    let mut cards = use_signal(Vec::<AacCard>::new);
    let mut sentence = use_signal(Vec::<AacCard>::new);
    let mut tab = use_signal(|| AacCategory::Needs);
    let mut preds = use_signal(Vec::<AacCard>::new);
    let mut thinking = use_signal(|| false);
    let mut note = use_signal(|| None::<String>);
    let mut error = use_signal(|| None::<String>);

    use_hook(native::unlock_speech);

    let t = token.clone();
    use_resource(move || {
        let t = t.clone();
        async move {
            match api::aac_cards(&t).await {
                Ok(c) => cards.set(c),
                Err(e) => error.set(Some(e.message)),
            }
        }
    });

    // Pobi's suggestions follow the last card; a slow answer for an older card is dropped.
    let t = token.clone();
    use_resource(move || {
        let t = t.clone();
        let last = sentence.read().last().map(|c| c.id);
        async move {
            let Some(id) = last else {
                preds.set(vec![]);
                thinking.set(false);
                return;
            };
            thinking.set(true);
            let list = api::aac_predict(&t, id).await.unwrap_or_default();
            if sentence.peek().last().map(|c| c.id) == Some(id) {
                preds.set(list);
                thinking.set(false);
            }
        }
    });

    let t = token.clone();
    let speak = move |_| {
        let t = t.clone();
        async move {
            let text = sentence_text(&sentence.peek());
            if text.is_empty() {
                return;
            }
            note.set(None);
            let spoken = native::speak(&text).await;
            if !spoken.started {
                note.set(Some("Máy này chưa đọc to được. Bạn kiểm tra âm thanh hoặc giọng đọc nhé.".into()));
            } else if !spoken.vietnamese_voice {
                note.set(Some("Máy chưa có giọng đọc tiếng Việt, Pobi đang đọc bằng giọng khác.".into()));
            }
            let _ = api::post_event(&t, EventKind::AacSpoken, &text).await;
        }
    };

    let count = sentence.read().len();
    let full = count >= MAX_CARDS;
    let emotion = sentence.read().iter().find(|c| c.category == AacCategory::Emotions).cloned();
    let shown: Vec<AacCard> = cards.read().iter().filter(|c| c.category == tab()).cloned().collect();

    rsx! {
        div { class: "screen",
            div { class: "screen-body aac",
                header { class: "kid-bar",
                    button { class: "back-btn", "aria-label": "Quay lại", onclick: move |_| nav.go_back(),
                        Icon { src: ICON_BACK, size: 20 }
                    }
                    h2 { "Giao tiếp" }
                }

                section { class: "sentence",
                    div { class: "sentence-head",
                        span { "Câu của bé" }
                        span { "{count}/{MAX_CARDS} thẻ" }
                    }
                    div { class: "slots",
                        if count == 0 {
                            span { class: "slot-empty", "Chạm vào thẻ để nói..." }
                        } else {
                            for i in 0..MAX_CARDS {
                                if let Some(c) = sentence.read().get(i).cloned() {
                                    button { class: "slot filled", key: "{i}", "aria-label": "Gỡ thẻ {c.label}",
                                        onclick: move |_| { sentence.write().remove(i); note.set(None); },
                                        if let Some(src) = known_icon(&c.icon) { Icon { src, size: 26 } }
                                        span { "{c.label}" }
                                        span { class: "slot-x", Icon { src: ICON_CLOSE, size: 12 } }
                                    }
                                } else {
                                    span { class: "slot", key: "{i}" }
                                }
                            }
                        }
                    }
                    div { class: "sentence-actions",
                        button { class: "icon-outline", "aria-label": "Xóa cả câu", disabled: count == 0,
                            onclick: move |_| { sentence.write().clear(); note.set(None); },
                            Icon { src: ICON_TRASH, size: 24 }
                        }
                        button { class: "btn-primary speak", disabled: count == 0, onclick: speak,
                            Icon { src: ICON_VOLUME, size: 24 }
                            "Đọc to câu"
                        }
                    }
                }
                if let Some(msg) = note() {
                    p { class: "form-error", role: "status", "{msg}" }
                }
                if let Some(msg) = error() {
                    p { class: "form-error", role: "alert", "{msg}" }
                }

                div { class: "cat-tabs", role: "tablist",
                    for c in AacCategory::TABS {
                        button { class: if c == tab() { "cat-tab active" } else { "cat-tab" }, role: "tab",
                            onclick: move |_| tab.set(c),
                            Icon { src: card_icon(match c { AacCategory::Needs => "hand-left", AacCategory::Emotions => "happy", AacCategory::Food => "cafe", AacCategory::Activities => "walk", _ => "football" }), size: 18 }
                            "{c.label()}" }
                    }
                }
                div { class: "aac-grid",
                    for c in shown {
                        // Not disabled when the sentence is full: a 5th tap gets a haptic nudge instead (REQ-01).
                        button { class: if full { "aac-card dim" } else if known_icon(&c.icon).is_none() { "aac-card text-only" } else { "aac-card" },
                            key: "{c.id}", "aria-disabled": "{full}",
                            onclick: {
                                let c = c.clone();
                                move |_| {
                                    if add_card(&mut sentence.write(), c.clone()) { note.set(None); } else { native::nudge(); }
                                }
                            },
                            if let Some(src) = known_icon(&c.icon) {
                                span { class: "aac-pic", Icon { src, size: 32 } }
                            }
                            "{c.label}"
                        }
                    }
                }

                if let Some(e) = emotion {
                    div { class: "note-card",
                        Icon { src: ICON_HAPPY, size: 24 }
                        div {
                            h3 { "Bé đang thấy {e.label.to_lowercase()}" }
                            p { "Bé nói cho bố mẹ biết nhé. Bố mẹ sẽ lắng nghe và giúp bé." }
                        }
                    }
                }
                section { class: "predict",
                    h3 { "Gợi ý tiếp theo" }
                    if count == 0 {
                        p { "Chọn một thẻ, Pobi sẽ gợi ý tiếp" }
                    } else if full {
                        p { "Câu đã đủ {MAX_CARDS} thẻ. Bấm Đọc to nhé!" }
                    } else if thinking() {
                        p { "Pobi đang gợi ý từ tiếp theo..." }
                    } else if preds.read().is_empty() {
                        p { "Câu đã đủ ý. Bấm Đọc to nhé!" }
                    } else {
                        div { class: "pred-row",
                            for c in preds.read().clone() {
                                button { class: "pred-chip", key: "{c.id}",
                                    onclick: {
                                        let c = c.clone();
                                        move |_| { add_card(&mut sentence.write(), c.clone()); note.set(None); }
                                    },
                                    "{c.label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(id: i64, label: &str) -> AacCard {
        AacCard { id, category: AacCategory::Needs, label: label.into(), icon: "hand-left".into() }
    }

    #[test]
    fn sentence_holds_at_most_four_cards() {
        let mut s = vec![];
        for i in 0..4 {
            assert!(add_card(&mut s, card(i, "x")));
        }
        assert!(!add_card(&mut s, card(9, "y")));
        assert_eq!(s.len(), MAX_CARDS);
        assert!(s.iter().all(|c| c.label == "x"));
    }

    #[test]
    fn unknown_icon_keys_become_text_cards() {
        assert!(known_icon("water").is_some());
        assert!(known_icon("not-shipped").is_none());
    }

    #[test]
    fn sentence_reads_naturally() {
        assert_eq!(sentence_text(&[]), "");
        assert_eq!(sentence_text(&[card(1, "Con muốn")]), "Con muốn");
        assert_eq!(sentence_text(&[card(1, "Con muốn"), card(13, "Nước"), card(19, "Nữa")]), "Con muốn nước nữa");
    }
}
