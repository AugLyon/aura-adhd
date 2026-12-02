//! S6-09 / S6-20 edit one activity, S6-10 / S6-18 its micro-steps and durations.
use super::schedule::{self, token, use_draft, SUBTITLE};
use super::shell::ParentShell;
use crate::api::{self, ApiError};
use crate::components::*;
use crate::Route;
use dioxus::prelude::*;
use shared::{format_duration, Period, ACTIVITY_ICONS};

const DURATIONS: [u32; 10] = [0, 15, 30, 60, 90, 120, 180, 240, 300, 600];

fn duration_label(secs: u32) -> String {
    if secs == 0 { "Không hẹn giờ".into() } else { format_duration(secs) }
}

#[component]
fn Missing() -> Element {
    let nav = navigator();
    rsx! {
        ParentShell { title: "Thời gian biểu", subtitle: SUBTITLE, tab: 0,
            action: rsx! {
                button { class: "btn-primary block", onclick: move |_| { nav.replace(Route::ParentSchedule {}); }, "Về thời gian biểu" }
            },
            p { "Không tìm thấy hoạt động này." }
        }
    }
}

#[component]
pub fn ActivityEdit(id: i64) -> Element {
    let mut draft = use_draft();
    let nav = navigator();
    let token = token();
    let idx = id as usize;
    let mut new_period = use_signal(|| draft.peek().period.unwrap_or(Period::Morning));
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let Some(a) = draft.read().list.get(idx).cloned() else { return rsx! { Missing {} } };

    let mut edit = move |f: &dyn Fn(&mut shared::Activity)| {
        let mut d = draft.write();
        f(&mut d.list[idx]);
        d.dirty = true;
    };

    let save_activity = move |_| {
        let token = token.clone();
        async move {
            busy.set(true);
            let res: Result<(), ApiError> = async {
                let to = new_period();
                if Some(to) != draft.peek().period {
                    // Add to the new period first, then remove here: a failure in between duplicates, never loses.
                    let moved = draft.peek().list[idx].clone();
                    let mut target = api::get_routine(&token, to).await?;
                    target.push(moved);
                    api::put_routine(&token, to, &target).await?;
                    draft.write().list.remove(idx);
                }
                schedule::save(draft).await
            }
            .await;
            busy.set(false);
            match res {
                Ok(()) => nav.go_back(),
                Err(e) => error.set(Some(e.message)),
            }
        }
    };

    let icon_label = ACTIVITY_ICONS.iter().find(|(k, _)| *k == a.icon).map_or("Sinh hoạt", |(_, l)| l);
    let steps_label = if a.total_secs() > 0 {
        format!("{} bước nhỏ · Tổng {} ›", a.steps.len(), format_duration(a.total_secs()))
    } else {
        format!("{} bước nhỏ ›", a.steps.len())
    };

    rsx! {
        ParentShell { title: "Thời gian biểu", subtitle: SUBTITLE, tab: 0,
            action: rsx! {
                button { class: "btn-primary block", disabled: busy(), onclick: save_activity,
                    if busy() { "Đang lưu..." } else { "Lưu hoạt động" }
                }
            },
            section { class: "form",
                h2 { "Chỉnh sửa hoạt động" }
                label { class: "form-field",
                    span { "Tên hoạt động" }
                    input { class: "box", value: "{a.name}", maxlength: "60",
                        oninput: move |e| edit(&|a| a.name = e.value()) }
                }
                div { class: "form-row",
                    label { class: "form-field",
                        span { "Buổi" }
                        select { class: "box", value: "{new_period().as_str()}",
                            onchange: move |e| {
                                if let Some(p) = Period::ALL.into_iter().find(|p| p.as_str() == e.value()) {
                                    new_period.set(p);
                                }
                            },
                            for p in Period::ALL {
                                option { value: "{p.as_str()}", selected: p == new_period(), "{p.label()}" }
                            }
                        }
                    }
                    label { class: "form-field",
                        span { "Giờ bắt đầu" }
                        input { class: "box", r#type: "time", value: "{a.start_time}",
                            onchange: move |e| edit(&|a| a.start_time = e.value()) }
                    }
                }
                label { class: "box icon-pick",
                    Icon { src: activity_icon(&a.icon) }
                    span { "Biểu tượng · {icon_label}" }
                    select { "aria-label": "Chọn biểu tượng",
                        onchange: move |e| edit(&|a| a.icon = e.value()),
                        for (key, label) in ACTIVITY_ICONS {
                            option { value: "{key}", selected: key == a.icon, "{label}" }
                        }
                    }
                }
                label { class: "form-field",
                    span { "Hướng dẫn thêm (không bắt buộc)" }
                    input { class: "box", value: "{a.note}", maxlength: "200", placeholder: "Ví dụ: Lên, xuống, rồi tròn xoe.",
                        oninput: move |e| edit(&|a| a.note = e.value()) }
                }
                button { class: "btn-outline block", onclick: move |_| { nav.push(Route::ActivitySteps { id }); }, "{steps_label}" }
                // Only the draft changes; "Lưu thay đổi" on the overview saves it (S6-16).
                button { class: "link center danger",
                    onclick: move |_| {
                        let mut d = draft.write();
                        d.list.remove(idx);
                        d.dirty = true;
                        d.reordered = false;
                        drop(d);
                        nav.go_back();
                    },
                    "Xóa hoạt động"
                }
                if let Some(msg) = error() {
                    p { class: "form-error", role: "alert", "{msg}" }
                }
            }
        }
    }
}

/// S6-11: new activity with its first micro-step, inserted by start time (S6-17).
#[component]
pub fn ActivityNew() -> Element {
    let mut draft = use_draft();
    let nav = navigator();
    let token = token();
    let current = draft.peek().period.unwrap_or(Period::Morning);
    let mut period = use_signal(|| current);
    let mut name = use_signal(String::new);
    let mut start = use_signal(|| draft.peek().list.last().map_or("07:00".into(), |a| a.start_time.clone()));
    let mut icon = use_signal(|| "daily".to_string());
    let mut note = use_signal(String::new);
    let mut step_title = use_signal(String::new);
    let mut step_desc = use_signal(String::new);
    let mut step_secs = use_signal(|| 60u32);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let add = move |_| {
        let token = token.clone();
        async move {
            if name().trim().is_empty() || step_title().trim().is_empty() {
                error.set(Some("Bạn nhập tên hoạt động và tên bước 1 nhé.".into()));
                return;
            }
            let activity = shared::Activity {
                name: name().trim().into(),
                start_time: start(),
                icon: icon(),
                note: note().trim().into(),
                steps: vec![shared::Step { title: step_title().trim().into(), description: step_desc().trim().into(), duration_secs: step_secs() }],
            };
            if period() == current {
                let mut d = draft.write();
                let at = schedule::insert_index(&d.list, &activity.start_time);
                d.list.insert(at, activity);
                d.dirty = true;
                d.reordered = false;
                drop(d);
                nav.go_back();
                return;
            }
            // Another period isn't loaded in the draft: add it there on the server right away.
            busy.set(true);
            let res: Result<(), ApiError> = async {
                let mut target = api::get_routine(&token, period()).await?;
                let at = schedule::insert_index(&target, &activity.start_time);
                target.insert(at, activity);
                api::put_routine(&token, period(), &target).await.map(|_| ())
            }
            .await;
            busy.set(false);
            match res {
                Ok(()) => nav.go_back(),
                Err(e) => error.set(Some(e.message)),
            }
        }
    };

    let icon_label = ACTIVITY_ICONS.iter().find(|(k, _)| *k == icon()).map_or("Sinh hoạt", |(_, l)| l);

    rsx! {
        ParentShell { title: "Thời gian biểu", subtitle: SUBTITLE, tab: 0,
            action: rsx! {
                button { class: "btn-primary block", disabled: busy(), onclick: add,
                    if busy() { "Đang lưu..." } else { "Thêm hoạt động" }
                }
            },
            section { class: "form",
                h2 { "Thêm hoạt động mới" }
                label { class: "form-field",
                    span { "Tên hoạt động" }
                    input { class: "box", value: "{name}", maxlength: "60", placeholder: "Ví dụ: Uống nước",
                        oninput: move |e| name.set(e.value()) }
                }
                div { class: "form-row",
                    label { class: "form-field",
                        span { "Buổi" }
                        select { class: "box",
                            onchange: move |e| {
                                if let Some(p) = Period::ALL.into_iter().find(|p| p.as_str() == e.value()) {
                                    period.set(p);
                                }
                            },
                            for p in Period::ALL {
                                option { value: "{p.as_str()}", selected: p == period(), "{p.label()}" }
                            }
                        }
                    }
                    label { class: "form-field",
                        span { "Giờ bắt đầu" }
                        input { class: "box", r#type: "time", value: "{start}", onchange: move |e| start.set(e.value()) }
                    }
                }
                label { class: "box icon-pick",
                    Icon { src: activity_icon(&icon()) }
                    span { "Biểu tượng · {icon_label}" }
                    select { "aria-label": "Chọn biểu tượng", onchange: move |e| icon.set(e.value()),
                        for (key, label) in ACTIVITY_ICONS {
                            option { value: "{key}", selected: key == icon(), "{label}" }
                        }
                    }
                }
                label { class: "form-field",
                    span { "Hướng dẫn thêm (không bắt buộc)" }
                    input { class: "box", value: "{note}", maxlength: "200", placeholder: "Ví dụ: Uống từng ngụm nhỏ cùng Pobi.",
                        oninput: move |e| note.set(e.value()) }
                }
                div { class: "step-card",
                    div { class: "step-title",
                        span { class: "step-no", "01" }
                        input { value: "{step_title}", maxlength: "80", placeholder: "Bước 1, ví dụ: Uống một cốc nước", "aria-label": "Tên bước 1",
                            oninput: move |e| step_title.set(e.value()) }
                    }
                    label { class: "duration-pill",
                        "Thời lượng: {duration_label(step_secs())} · Chạm để sửa"
                        select { "aria-label": "Thời lượng bước 1",
                            onchange: move |e| {
                                if let Ok(v) = e.value().parse() {
                                    step_secs.set(v);
                                }
                            },
                            for d in DURATIONS {
                                option { value: "{d}", selected: d == step_secs(), "{duration_label(d)}" }
                            }
                        }
                    }
                    input { class: "step-desc", value: "{step_desc}", maxlength: "200", placeholder: "Mô tả: Cầm cốc bằng hai tay.",
                        "aria-label": "Mô tả bước 1", oninput: move |e| step_desc.set(e.value()) }
                }
                if let Some(msg) = error() {
                    p { class: "form-error", role: "alert", "{msg}" }
                }
            }
        }
    }
}

#[component]
pub fn ActivitySteps(id: i64) -> Element {
    let mut draft = use_draft();
    let nav = navigator();
    let idx = id as usize;
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    // Step whose duration was just changed, for the liquid-timer note (S6-18).
    let mut changed = use_signal(|| None::<usize>);

    let Some(a) = draft.read().list.get(idx).cloned() else { return rsx! { Missing {} } };

    let mut edit_step = move |s: usize, f: &dyn Fn(&mut shared::Step)| {
        let mut d = draft.write();
        f(&mut d.list[idx].steps[s]);
        d.dirty = true;
    };

    let save_steps = move |_| async move {
        busy.set(true);
        let res = schedule::save(draft).await;
        // Stay in the editor flow: the saved panel shows once the parent is back on the overview.
        draft.write().just_saved = false;
        busy.set(false);
        match res {
            Ok(()) => nav.go_back(),
            Err(e) => error.set(Some(e.message)),
        }
    };

    let timer_note = match changed().and_then(|s| a.steps.get(s)) {
        Some(s) if s.duration_secs > 0 => {
            let d = format_duration(s.duration_secs);
            format!("Bước “{}”: {d}. Đồng hồ chất lỏng sẽ chạy trong {d}.", s.title)
        }
        _ => "Mỗi bước dùng thời lượng đã đặt. Danh sách hiện lần lượt trên màn hình bé.".into(),
    };

    rsx! {
        ParentShell { title: "Thời gian biểu", subtitle: SUBTITLE, tab: 0,
            action: rsx! {
                button { class: "btn-primary block", disabled: busy(), onclick: save_steps,
                    if busy() { "Đang lưu..." } else { "Lưu các bước" }
                }
            },
            section { class: "form",
                div { class: "steps-heading",
                    h2 { "Các bước {a.name.to_lowercase()}" }
                    if a.total_secs() > 0 {
                        span { "Tổng {format_duration(a.total_secs())}" }
                    }
                }
                for (s, step) in a.steps.iter().enumerate() {
                    div { class: "step-card", key: "{s}",
                        div { class: "step-title",
                            span { class: "step-no", "{s + 1:02}" }
                            input { value: "{step.title}", maxlength: "80", "aria-label": "Tên bước {s + 1}",
                                oninput: move |e| edit_step(s, &|st| st.title = e.value()) }
                        }
                        label { class: "duration-pill",
                            "Thời lượng: {duration_label(step.duration_secs)} · Chạm để sửa"
                            select { "aria-label": "Thời lượng bước {s + 1}",
                                onchange: move |e| {
                                    if let Ok(v) = e.value().parse::<u32>() {
                                        edit_step(s, &|st| st.duration_secs = v);
                                        changed.set(Some(s));
                                    }
                                },
                                for d in DURATIONS {
                                    option { value: "{d}", selected: d == step.duration_secs, "{duration_label(d)}" }
                                }
                            }
                        }
                        input { class: "step-desc", value: "{step.description}", maxlength: "200", placeholder: "Mô tả ngắn cho bé",
                            "aria-label": "Mô tả bước {s + 1}",
                            oninput: move |e| edit_step(s, &|st| st.description = e.value()) }
                    }
                }
                button { class: "btn-outline block", onclick: move |_| {
                    let timed = a.steps.iter().position(|s| s.duration_secs > 0).unwrap_or(0);
                    nav.push(Route::ActivityPreview { id, step: changed().unwrap_or(timed) });
                }, "Xem trước trên màn hình bé" }
                div { class: "note-card timer-note",
                    div { class: "honey-jar", span {} }
                    div {
                        h3 { "Đồng hồ chất lỏng của bé" }
                        p { "{timer_note}" }
                    }
                }
                if let Some(msg) = error() {
                    p { class: "form-error", role: "alert", "{msg}" }
                }
            }
        }
    }
}
