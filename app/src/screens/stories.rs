//! Child's "Cảm xúc" area: S3 emotion practice and S3-B / S7 the Pobi story shelf and reader.
use super::aac::card_icon;
use crate::auth::{self, use_auth};
use crate::components::*;
use crate::{api, native, Route};
use dioxus::prelude::*;
use shared::{EventKind, SentenceType, Story, StorySummary};

/// Which tab of the "Cảm xúc" screen is open; kept in the app so coming back from a story lands on the shelf.
pub type ShelfOpen = Signal<bool>;

// ---------- emotion practice (S3) ----------

pub struct Question {
    pub situation: &'static str,
    /// (label, icon key) for each choice.
    pub options: [(&'static str, &'static str); 4],
    pub answer: usize,
    pub hint: &'static str,
    /// Shown with "Chính xác rồi!".
    pub reason: &'static str,
}

/// The four feelings every question offers, in the same order (S3-01).
const FEELINGS: [(&str, &str); 4] = [("Vui vẻ", "happy"), ("Buồn bã", "sad"), ("Tức giận", "flame"), ("Lo lắng", "help")];

// shortcut: fixed question set; move to the server if parents should add their own situations
pub const QUESTIONS: [Question; 5] = [
    Question {
        situation: "Pobi được tặng một món quà bất ngờ.",
        options: FEELINGS,
        answer: 0,
        hint: "Pobi đang cười thật tươi và nhảy lên.",
        reason: "Pobi vui vì có quà. Cảm ơn bé đã hiểu Pobi!",
    },
    Question {
        situation: "Quả bóng bay của Pobi bị tuột mất rồi…",
        options: FEELINGS,
        answer: 1,
        hint: "Mắt Pobi đang có nước. Pobi muốn khóc.",
        reason: "Pobi buồn vì mất bóng. Cảm ơn bé đã hiểu Pobi!",
    },
    Question {
        situation: "Bạn lấy đồ chơi của Pobi mà không hỏi.",
        options: FEELINGS,
        answer: 2,
        hint: "Pobi nhăn mặt và nắm chặt tay lại.",
        reason: "Pobi giận vì bị lấy đồ chơi. Cảm ơn bé đã hiểu Pobi!",
    },
    Question {
        situation: "Trời tối và Pobi nghe tiếng sấm thật to.",
        options: FEELINGS,
        answer: 3,
        hint: "Pobi run run và ôm chặt chiếc gối.",
        reason: "Pobi lo vì tiếng sấm. Cảm ơn bé đã hiểu Pobi!",
    },
    Question {
        situation: "Pobi thấy bạn nhỏ bị ngã và khóc.",
        options: FEELINGS,
        answer: 1,
        hint: "Pobi cúi xuống nhìn bạn và mắt hơi ươn ướt.",
        reason: "Pobi buồn thay bạn. Cảm ơn bé đã hiểu Pobi!",
    },
];

#[derive(Clone, PartialEq, Default, Debug)]
pub struct Quiz {
    pub index: usize,
    /// Wrong choices already tried on this question.
    pub tried: Vec<usize>,
    pub solved: bool,
    /// Questions answered correctly on the first try.
    pub score: u32,
}

impl Quiz {
    pub fn finished(&self) -> bool {
        self.index >= QUESTIONS.len()
    }

    pub fn question(&self) -> &'static Question {
        &QUESTIONS[self.index.min(QUESTIONS.len() - 1)]
    }

    /// Returns whether `option` was the right answer. Picking again after solving, or repeating a wrong choice, does nothing.
    pub fn pick(&mut self, option: usize) -> bool {
        if self.finished() || self.solved || self.tried.contains(&option) {
            return false;
        }
        if option == self.question().answer {
            self.solved = true;
            if self.tried.is_empty() {
                self.score += 1;
            }
            true
        } else {
            self.tried.push(option);
            false
        }
    }

    /// Moves to the next question once this one is solved; returns whether the round is over.
    pub fn next(&mut self) -> bool {
        if self.solved {
            self.index += 1;
            self.tried.clear();
            self.solved = false;
        }
        self.finished()
    }
}

#[component]
fn Practice(token: String, stars: Signal<u32>) -> Element {
    let nav = navigator();
    let mut quiz = use_signal(Quiz::default);
    let mut reward = use_signal(|| false);

    let t = token.clone();
    let mut next = move |_| {
        let over = quiz.write().next();
        if over && !reward() {
            reward.set(true);
            let t = t.clone();
            spawn(async move {
                if let Ok(s) = api::post_event(&t, EventKind::EmotionDone, "").await {
                    stars.set(s.stars);
                }
            });
        }
    };

    let q = quiz();
    if q.finished() {
        return rsx! {
            section { class: "done-hero",
                div { class: "reward-stage",
                    img { src: POBI_HAPPY, alt: "" }
                    span { class: "reward-star", Icon { src: ICON_STAR, size: 40 } }
                }
                h1 { "HOÀN THÀNH" br {} "XUẤT SẮC!" }
                p { "Bé đã hiểu thêm cảm xúc của Pobi." }
            }
            div { class: "stat-box",
                div { p { "Hoàn thành" } h2 { "{QUESTIONS.len()}/{QUESTIONS.len()} câu" } }
                div { p { "Bé nhận thêm" } h2 { "+{EventKind::EmotionDone.stars()} Sao" } }
            }
            p { class: "kid-foot", "“Cảm ơn bé đã lắng nghe và thấu hiểu Pobi!”" }
            div { class: "spacer" }
            button { class: "btn-primary block", onclick: move |_| { quiz.set(Quiz::default()); reward.set(false); }, "Luyện tập vòng mới" }
            button { class: "btn-outline block", onclick: move |_| { nav.replace(Route::Home {}); }, "Về trang chủ" }
        };
    }

    let question = q.question();
    let wrong_now = !q.tried.is_empty() && !q.solved;
    let last = q.index + 1 == QUESTIONS.len();
    let situation = question.situation;

    rsx! {
        div { class: "quiz-progress",
            div { class: "quiz-head", span { "Cùng hiểu cảm xúc" } span { "{q.index + 1}/{QUESTIONS.len()}" } }
            div { class: "segments",
                for i in 0..QUESTIONS.len() {
                    span { class: if i <= q.index { "on" } else { "" }, key: "{i}" }
                }
            }
        }
        if q.solved {
            section { class: "quiz-card correct",
                div { class: "quiz-situation", img { src: POBI_HAPPY, alt: "Pobi" } }
                h2 { "Chính xác rồi!" }
                p { "{question.reason}" }
            }
        } else {
            section { class: "quiz-card",
                div { class: "quiz-situation", img { src: POBI_LISTENING, alt: "Pobi" } }
                h3 { "{situation}" }
                p { "Pobi đang cảm thấy như thế nào nhỉ?" }
                button { class: "link center", onclick: move |_| { spawn(async move { native::speak(situation).await; }); },
                    Icon { src: ICON_VOLUME, size: 20 }
                    " Nghe đọc"
                }
            }
        }
        if wrong_now {
            div { class: "note-card", role: "status",
                Icon { src: card_icon("water"), size: 24 }
                div {
                    h3 { "Pobi có một gợi ý nè." }
                    p { "{question.hint}" }
                }
            }
        }
        div { class: "choices",
            for (i, (label, icon)) in question.options.into_iter().enumerate() {
                button {
                    class: if q.solved && i == question.answer { "choice right" } else { "choice" },
                    key: "{i}",
                    disabled: q.solved || q.tried.contains(&i),
                    onclick: move |_| {
                        native::wood_tap();
                        quiz.write().pick(i);
                    },
                    Icon { src: card_icon(icon), size: 24 }
                    span { class: "choice-label", "{label}" }
                    if q.solved && i == question.answer { span { class: "choice-check", "✓" } }
                }
            }
        }
        div { class: "spacer" }
        if q.solved {
            p { class: "kid-foot", "Bé đã nhận ra cảm xúc của Pobi." }
            button { class: "btn-primary block", onclick: move |e| next(e), if last { "Xem kết quả" } else { "Sang câu tiếp theo" } }
        } else if !wrong_now {
            p { class: "kid-foot", "Chọn theo cảm nhận của bé." }
        }
    }
}

// ---------- story shelf (S3-B) ----------

#[component]
fn Shelf(stories: Signal<Option<Vec<StorySummary>>>, error: Signal<Option<String>>) -> Element {
    let nav = navigator();

    rsx! {
        section { class: "praise-card",
            img { src: POBI_HAPPY, alt: "" }
            div {
                h2 { "Đọc cùng Pobi nhé!" }
                p { "Từng câu chuyện, thêm tự tin." }
            }
        }
        if let Some(msg) = error() {
            p { class: "form-error", role: "alert", "{msg}" }
        }
        match stories() {
            None => rsx! { Loading {} },
            Some(list) if list.is_empty() => rsx! { p { class: "kid-foot", "Chưa có truyện nào. Nhờ bố mẹ tạo truyện cùng Pobi nhé." } },
            Some(list) => rsx! {
                ul { class: "shelf",
                    for s in list {
                        li { key: "{s.id}",
                            button { class: "story-card", onclick: move |_| { nav.push(Route::StoryRead { id: s.id }); },
                                match story_cover(&s.title) {
                                    Some(src) => rsx! { img { class: "story-photo", src, alt: "" } },
                                    None => rsx! { div { class: "story-cover", img { src: POBI_HAPPY, alt: "" } } },
                                }
                                h3 { "{s.title}" }
                                div { class: "story-meta",
                                    span { "{s.pages} trang · Pobi đọc cùng bé" }
                                    span { class: if s.read { "kid-tag" } else { "kid-tag new" }, if s.read { "⭐ Đã đọc" } else { "Mới" } }
                                }
                            }
                        }
                    }
                }
            },
        }
    }
}

#[component]
pub fn Stories() -> Element {
    let auth = use_auth();
    let nav = navigator();
    let mut shelf: ShelfOpen = use_context();
    let token = auth::session(auth).map(|s| s.token).unwrap_or_default();
    let mut stars = use_signal(|| 0u32);
    let mut stories = use_signal(|| None::<Vec<StorySummary>>);
    let mut error = use_signal(|| None::<String>);
    let unread = stories().map_or(0, |l| l.iter().filter(|s| !s.read).count());

    let t = token.clone();
    use_resource(move || {
        let t = t.clone();
        async move {
            match api::list_stories(&t, true).await {
                Ok(l) => stories.set(Some(l)),
                Err(e) => error.set(Some(e.message)),
            }
        }
    });

    let t = token.clone();
    use_future(move || {
        let t = t.clone();
        async move {
            if let Ok(s) = api::get_stars(&t).await {
                stars.set(s.stars);
            }
        }
    });

    rsx! {
        div { class: "screen",
            div { class: "screen-body kid",
                header { class: "kid-bar",
                    button { class: "back-btn", "aria-label": "Quay lại", onclick: move |_| nav.go_back(),
                        Icon { src: ICON_BACK, size: 20 }
                    }
                    h2 { "Cảm xúc" }
                    button { class: "back-btn book-btn", "aria-label": "Tủ truyện Pobi", onclick: move |_| shelf.set(true),
                        Icon { src: ICON_BOOK, size: 22 }
                        if unread > 0 { span { class: "badge-count", "{unread}" } }
                    }
                    StarCount { stars: stars() }
                }
                div { class: "pill-switch", role: "tablist",
                    button { class: if !shelf() { "active" } else { "" }, role: "tab", onclick: move |_| shelf.set(false),
                        Icon { src: card_icon("happy"), size: 18 } " Biểu cảm" }
                    button { class: if shelf() { "active" } else { "" }, role: "tab", onclick: move |_| shelf.set(true),
                        Icon { src: ICON_BOOK, size: 18 } " Tủ truyện" }
                }
                if shelf() {
                    Shelf { stories, error }
                } else {
                    Practice { token: token.clone(), stars }
                }
            }
        }
    }
}

// ---------- reading a story (S7) ----------

fn page_icon(t: SentenceType) -> Asset {
    match t {
        SentenceType::Descriptive => ICON_BOOK,
        SentenceType::Perspective => card_icon("heart"),
        SentenceType::Directive => card_icon("walk"),
        SentenceType::Affirmative => ICON_STAR,
    }
}

#[component]
pub fn StoryRead(id: i64) -> Element {
    let auth = use_auth();
    let nav = navigator();
    let mut shelf: ShelfOpen = use_context();
    let session = auth::session(auth);
    let token = session.as_ref().map(|s| s.token.clone()).unwrap_or_default();
    let child = session.map(|s| s.profile.display_alias).unwrap_or_default();

    let mut story = use_signal(|| None::<Story>);
    let mut error = use_signal(|| None::<String>);
    let mut page = use_signal(|| 0usize);
    let mut done = use_signal(|| false);
    let mut stars = use_signal(|| None::<u32>);

    let t = token.clone();
    use_resource(move || {
        let t = t.clone();
        async move {
            match api::get_story(&t, id).await {
                Ok(s) => story.set(Some(s)),
                Err(e) => error.set(Some(e.message)),
            }
        }
    });

    let t = token.clone();
    let mut finish = move |_| {
        if done() {
            return;
        }
        done.set(true);
        let t = t.clone();
        spawn(async move {
            if let Ok(s) = api::post_event(&t, EventKind::StoryRead, &id.to_string()).await {
                stars.set(Some(s.stars));
            }
        });
    };
    // The reader is always opened on top of the shelf (or a parent's preview), so going back lands there.
    let mut to_shelf = move |_| {
        shelf.set(true);
        nav.go_back();
    };

    let Some(s) = story() else {
        return rsx! {
            div { class: "screen",
                div { class: "screen-body kid",
                    header { class: "kid-bar",
                        button { class: "back-btn", "aria-label": "Quay lại", onclick: move |_| nav.go_back(), Icon { src: ICON_BACK, size: 20 } }
                    }
                    if let Some(msg) = error() { p { class: "form-error", role: "alert", "{msg}" } } else { Loading {} }
                }
            }
        };
    };

    if done() {
        return rsx! {
            div { class: "screen",
                div { class: "screen-body kid",
                    header { class: "kid-bar",
                        Icon { src: ICON_BOOK, size: 24 }
                        h2 { "Tủ truyện Pobi" }
                        StarCount { stars: stars().unwrap_or(0) }
                    }
                    section { class: "done-hero",
                        img { class: "reward-photo", src: POBI_JUMP, alt: "" }
                        h1 { class: "reward-title", "Bé {child} thật dũng cảm!" br {} "+1 Ngôi sao" }
                        p { "Bé đã đọc hết câu chuyện rồi." br {} "Pobi tự hào về bé!" }
                    }
                }
                footer { class: "gate-actions",
                    button { class: "btn-primary block", onclick: move |_| { page.set(0); done.set(false); }, "Đọc lại" }
                    button { class: "btn-outline block", onclick: move |e| to_shelf(e), "Về tủ truyện" }
                }
            }
        };
    }

    let total = s.pages.len();
    let i = page().min(total.saturating_sub(1));
    let Some(current) = s.pages.get(i).cloned() else {
        return rsx! { p { "Truyện này chưa có nội dung." } };
    };
    let last = i + 1 == total;
    let text = current.text.clone();

    rsx! {
        div { class: "screen",
            div { class: "screen-body kid",
                header { class: "kid-bar",
                    h2 { "{s.title}" }
                    button { class: "back-btn", "aria-label": "Đóng truyện", onclick: move |_| nav.go_back(), Icon { src: ICON_CLOSE, size: 20 } }
                }
                div { class: "quiz-progress",
                    div { class: "quiz-head", span { "Tủ truyện Pobi" } span { "{i + 1}/{total}" } }
                    div { class: "segments",
                        for n in 0..total {
                            span { class: if n <= i { "on" } else { "" }, key: "{n}" }
                        }
                    }
                }
                section { class: "story-page",
                    match story_page_art(&s.title, i) {
                        Some(src) => rsx! { img { class: "story-photo", src, alt: "" } },
                        None => rsx! { div { class: "story-art", Icon { src: page_icon(current.sentence_type), size: 72 } } },
                    }
                    p { class: "story-text", "{current.text}" }
                    button { class: "btn-primary block", onclick: move |_| { let t = text.clone(); spawn(async move { native::speak(&t).await; }); },
                        Icon { src: ICON_VOLUME, size: 24 }
                        "Pobi đọc"
                    }
                }
            }
            footer { class: "gate-actions",
                if last {
                    button { class: "btn-primary block", onclick: move |e| finish(e), "Hoàn thành & Nhận sao ⭐" }
                } else {
                    button { class: "btn-primary block", onclick: move |_| page.set(i + 1), "Tiếp theo →" }
                }
                if i > 0 {
                    button { class: "link center", onclick: move |_| page.set(i - 1), "Quay lại" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_question_has_its_answer_among_four_distinct_choices() {
        for (n, q) in QUESTIONS.iter().enumerate() {
            assert!(q.answer < q.options.len(), "question {n}");
            let mut labels: Vec<_> = q.options.iter().map(|o| o.0).collect();
            labels.sort();
            labels.dedup();
            assert_eq!(labels.len(), 4, "question {n} repeats a choice");
        }
    }

    #[test]
    fn first_try_scores_and_a_wrong_try_does_not() {
        let mut q = Quiz::default();
        assert!(q.pick(QUESTIONS[0].answer));
        assert_eq!(q.score, 1);
        assert!(!q.pick(QUESTIONS[0].answer), "already solved");
        assert!(!q.next());

        // Question 2: one wrong try first, then right: no point.
        let wrong = (0..4).find(|o| *o != QUESTIONS[1].answer).unwrap();
        assert!(!q.pick(wrong));
        assert!(!q.pick(wrong), "a repeated wrong choice is ignored");
        assert_eq!(q.tried, [wrong]);
        assert!(q.pick(QUESTIONS[1].answer));
        assert_eq!(q.score, 1);
    }

    #[test]
    fn next_waits_for_the_right_answer_and_the_round_ends_after_the_last_question() {
        let mut q = Quiz::default();
        assert!(!q.next());
        assert_eq!(q.index, 0, "can't skip an unsolved question");
        for n in 0..QUESTIONS.len() {
            assert!(!q.finished());
            q.pick(QUESTIONS[n].answer);
            assert_eq!(q.next(), n + 1 == QUESTIONS.len());
        }
        assert!(q.finished());
        assert_eq!(q.score as usize, QUESTIONS.len());
        assert!(!q.pick(0), "nothing to pick once finished");
    }
}
