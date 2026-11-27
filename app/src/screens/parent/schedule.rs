//! S6-03 overview, S6-12 saved; also the draft every routine editor screen writes to.
use super::shell::ParentShell;
use crate::api::{self, ApiError};
use crate::auth::{self, use_auth};
use crate::components::*;
use crate::Route;
use dioxus::prelude::*;
use shared::{Activity, Period};

pub const SUBTITLE: &str = "Tạo và điều chỉnh các hoạt động hằng ngày của bé.";

/// One period's routine being edited; screens edit it in place, `save` sends it to the server.
#[derive(Clone, Default, PartialEq)]
pub struct Draft {
    /// Login it was loaded for, so another account never sees it.
    pub token: String,
    pub period: Option<Period>,
    pub list: Vec<Activity>,
    pub dirty: bool,
    pub just_saved: bool,
}

pub fn use_draft() -> Signal<Draft> {
    use_context()
}

pub fn token() -> String {
    auth::session(use_auth()).map(|s| s.token).unwrap_or_default()
}

async fn ensure_loaded(mut draft: Signal<Draft>, token: String, period: Period) -> Result<(), ApiError> {
    if draft.peek().token == token && draft.peek().period == Some(period) {
        return Ok(());
    }
    let list = api::get_routine(&token, period).await?;
    draft.set(Draft { token, period: Some(period), list, dirty: false, just_saved: false });
    Ok(())
}

pub async fn save(mut draft: Signal<Draft>) -> Result<(), ApiError> {
    let d = draft.peek().clone();
    let Some(period) = d.period else { return Ok(()) };
    let list = api::put_routine(&d.token, period, &d.list).await?;
    let mut w = draft.write();
    w.list = list;
    w.dirty = false;
    w.just_saved = true;
    Ok(())
}

#[component]
pub fn ParentSchedule() -> Element {
    let mut draft = use_draft();
    let nav = navigator();
    let token = token();
    let mut period = use_signal(|| draft.peek().period.unwrap_or(Period::Morning));
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let loading = use_resource(move || {
        let token = token.clone();
        let p = period();
        async move {
            if let Err(e) = ensure_loaded(draft, token, p).await {
                error.set(Some(e.message));
            }
        }
    });

    let save_all = move |_| async move {
        busy.set(true);
        let res = save(draft).await;
        busy.set(false);
        if let Err(e) = res {
            error.set(Some(e.message));
        }
    };

    let d = draft();
    if d.just_saved {
        return rsx! {
            ParentShell { title: "Thời gian biểu", subtitle: SUBTITLE, tab: 0,
                action: rsx! {
                    button { class: "btn-primary block", onclick: move |_| { nav.push(Route::Routine {}); }, "Xem thời gian biểu của bé" }
                },
                section { class: "saved",
                    img { src: POBI_HAPPY, alt: "" }
                    h2 { "Đã cập nhật thời gian biểu" }
                    p { "Các hoạt động và từng bước nhỏ đã được lưu. Bé có thể bắt đầu theo thời gian biểu mới." }
                    button { class: "link center", onclick: move |_| draft.write().just_saved = false, "Tiếp tục chỉnh sửa" }
                }
            }
        };
    }

    let shown = d.period == Some(period()) && loading.finished();
    rsx! {
        ParentShell { title: "Thời gian biểu", subtitle: SUBTITLE, tab: 0,
            action: rsx! {
                button { class: "btn-primary block", disabled: !d.dirty || busy(), onclick: save_all,
                    if busy() { "Đang lưu..." } else { "Lưu thay đổi" }
                }
            },
            div { class: "chips", role: "tablist",
                for p in Period::ALL {
                    button { class: if p == period() { "chip active" } else { "chip" }, role: "tab",
                        onclick: move |_| {
                            if p == period() {
                                return;
                            }
                            if draft.peek().dirty {
                                error.set(Some("Bạn lưu thay đổi trước khi đổi buổi nhé.".into()));
                            } else {
                                error.set(None);
                                period.set(p);
                            }
                        },
                        "{p.label()}"
                    }
                }
            }
            if let Some(msg) = error() {
                p { class: "form-error", role: "alert", "{msg}" }
            }
            if shown {
                div { class: "list-summary",
                    span { if d.dirty { "{d.list.len()} hoạt động · Chưa lưu" } else { "{d.list.len()} hoạt động · {period().label()}" } }
                }
                ul { class: "activity-list",
                    for (i, a) in d.list.iter().enumerate() {
                        li { class: "activity-row", key: "{i}",
                            span { class: "activity-icon", Icon { src: activity_icon(&a.icon) } }
                            div { class: "activity-text",
                                h3 { "{a.name}" }
                                p { "{a.summary()}" }
                            }
                            button { class: "icon-btn", "aria-label": "Sửa {a.name}",
                                onclick: move |_| { nav.push(Route::ActivityEdit { id: i as i64 }); },
                                Icon { src: ICON_EDIT, size: 20 }
                            }
                        }
                    }
                }
                div { class: "note-card",
                    Icon { src: ICON_CHECKLIST, size: 20 }
                    p { "Đồng bộ từng bước và thời lượng với thời gian biểu của bé." }
                }
            } else {
                p { "Đang tải..." }
            }
        }
    }
}
