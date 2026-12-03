//! S1 Giao tiếp: pick up to 4 symbol cards, Pobi suggests the next word, the sentence is read aloud.
use crate::auth::{self, use_auth};
use crate::components::*;
use crate::{api, local, native};
use dioxus::prelude::*;
use shared::{AacCard, AacCategory, EventKind};
use std::collections::HashMap;

pub const MAX_CARDS: usize = 4;
/// Suggestions shown under the sentence.
const SUGGESTIONS: usize = 3;
/// Starting count for the most likely follower in the card list; the next ones get one less, down to 1.
const PRIOR: u32 = 3;

/// Bigram with Laplace smoothing (REQ-02): P(next | last) = (count + 1) / (total + V), where count adds the
/// card list's starting counts to what this child has said. Runs on the device, no network (NFR-PERF-03).
/// Only cards with a count are offered: smoothing gives every card a little probability, not a reason to suggest it.
pub fn predict(last: i64, cards: &[AacCard], said: &HashMap<(i64, i64), u32>) -> Vec<(AacCard, f64)> {
    let Some(from) = cards.iter().find(|c| c.id == last) else { return vec![] };
    let count = |next: i64| {
        let prior = from.next.iter().position(|&n| n == next).map_or(0, |p| PRIOR.saturating_sub(p as u32).max(1));
        prior + said.get(&(last, next)).copied().unwrap_or(0)
    };
    let total: u32 = cards.iter().map(|c| count(c.id)).sum();
    let vocab = cards.len() as f64;
    let mut scored: Vec<(AacCard, f64)> = cards
        .iter()
        .filter(|c| count(c.id) > 0)
        .map(|c| (c.clone(), (count(c.id) as f64 + 1.0) / (total as f64 + vocab)))
        .collect();
    // Stable sort: equal scores keep the card list's order.
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));
    scored.truncate(SUGGESTIONS);
    scored
}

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
    // What this child has said before, kept on the device.
    let mut said = use_signal(HashMap::<(i64, i64), u32>::new);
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

    use_future(move || async move { said.set(local::aac_pairs().await) });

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
            let ids: Vec<i64> = sentence.peek().iter().map(|c| c.id).collect();
            local::add_aac_sentence(&ids).await;
            for w in ids.windows(2) {
                *said.write().entry((w[0], w[1])).or_default() += 1;
            }
            let _ = api::post_event(&t, EventKind::AacSpoken, &text).await;
        }
    };

    let count = sentence.read().len();
    let full = count >= MAX_CARDS;
    let emotion = sentence.read().iter().find(|c| c.category == AacCategory::Emotions).cloned();
    let shown: Vec<AacCard> = cards.read().iter().filter(|c| c.category == tab()).cloned().collect();
    let preds: Vec<AacCard> = sentence.read().last().map_or(vec![], |c| predict(c.id, &cards.read(), &said.read()).into_iter().map(|(c, _)| c).collect());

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
                    } else if preds.is_empty() {
                        p { "Câu đã đủ ý. Bấm Đọc to nhé!" }
                    } else {
                        div { class: "pred-row",
                            for c in preds {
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
        AacCard { id, category: AacCategory::Needs, label: label.into(), icon: "hand-left".into(), next: vec![] }
    }

    /// The seeded cards that matter here: "Con muốn" → Nước, Nữa, Cảm ơn; Nước and Sữa → Nữa, Cảm ơn.
    fn seeded() -> Vec<AacCard> {
        let mut cards = vec![card(1, "Con muốn"), card(13, "Nước"), card(14, "Sữa"), card(19, "Nữa"), card(20, "Cảm ơn")];
        cards[0].next = vec![13, 19, 20];
        cards[1].next = vec![19, 20];
        cards[2].next = vec![19, 20];
        cards
    }

    fn labels(p: &[(AacCard, f64)]) -> Vec<&str> {
        p.iter().map(|(c, _)| c.label.as_str()).collect()
    }

    #[test]
    fn with_no_history_the_designed_suggestions_come_first() {
        let cards = seeded();
        let p = predict(1, &cards, &HashMap::new());
        assert_eq!(labels(&p), ["Nước", "Nữa", "Cảm ơn"]);
        // Laplace: (3+1) / (3+2+1 + 5 cards).
        assert!((p[0].1 - 4.0 / 11.0).abs() < 1e-9);
        assert!(predict(19, &cards, &HashMap::new()).is_empty());
        assert!(predict(999, &cards, &HashMap::new()).is_empty());
    }

    #[test]
    fn what_the_child_says_moves_up() {
        let cards = seeded();
        // "Con muốn sữa" said four times beats the starting counts.
        let said = HashMap::from([((1, 14), 4)]);
        let p = predict(1, &cards, &said);
        assert_eq!(labels(&p), ["Sữa", "Nước", "Nữa"]);
        let sum: f64 = p.iter().map(|(_, s)| s).sum();
        assert!(sum < 1.0, "smoothing keeps some probability for unseen cards: {sum}");
    }

    #[test]
    fn prediction_is_fast_enough_for_every_tap() {
        // 300 cards, a history on every pair from card 1: still far under 15 ms (NFR-PERF-03).
        let cards: Vec<AacCard> = (1..=300).map(|i| AacCard { next: (2..=10).collect(), ..card(i, "x") }).collect();
        let said: HashMap<(i64, i64), u32> = (1..=300).map(|n| ((1, n), n as u32)).collect();
        let start = std::time::Instant::now();
        predict(1, &cards, &said);
        assert!(start.elapsed() < std::time::Duration::from_millis(15), "{:?}", start.elapsed());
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
