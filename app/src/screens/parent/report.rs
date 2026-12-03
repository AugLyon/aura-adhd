//! S6-07 weekly report with too little data, S6-08 with data.
use super::shell::ParentShell;
use crate::auth::{self, use_auth};
use crate::components::*;
use crate::{api, Route};
use dioxus::prelude::*;
use shared::{EventKind, WeeklyMetric, WeeklyReport};

const SUBTITLE: &str = "Cùng nhìn lại các hoạt động của bé.";

/// Card title, and how a count reads ("3 truyện").
fn describe(kind: EventKind) -> (&'static str, &'static str) {
    match kind {
        EventKind::EmotionDone => ("Emotion Gym", "vòng"),
        EventKind::StoryRead => ("Truyện xã hội", "truyện"),
        EventKind::RoutineActivityDone => ("Thời gian biểu", "hoạt động"),
        EventKind::CalmDone => ("Góc Bình Yên", "lần"),
        EventKind::AacSpoken => ("Giao tiếp", "câu"),
        _ => ("", ""),
    }
}

fn total_of(report: &WeeklyReport, kind: EventKind) -> u32 {
    report.metrics.iter().find(|m| m.kind == kind).map_or(0, |m| m.total)
}

pub fn summary(report: &WeeklyReport) -> String {
    if !report.enough_data {
        return "Bé cần dùng AURA thêm vài ngày. Khi có đủ dữ liệu, nhận xét sẽ hiện ở đây.".into();
    }
    let n = |k| total_of(report, k);
    format!(
        "Tuần này bé hoàn thành {} hoạt động, đọc {} truyện, luyện cảm xúc {} vòng, thở cùng Pobi {} lần và nói {} câu bằng thẻ. Bố mẹ khen bé nhé!",
        n(EventKind::RoutineActivityDone),
        n(EventKind::StoryRead),
        n(EventKind::EmotionDone),
        n(EventKind::CalmDone),
        n(EventKind::AacSpoken),
    )
}

#[component]
fn MetricCard(metric: WeeklyMetric, labels: [String; 7]) -> Element {
    let (title, unit) = describe(metric.kind);
    let max = metric.per_day.iter().copied().max().unwrap_or(0).max(1);
    rsx! {
        div { class: "metric",
            h3 { "{title}" }
            if metric.total == 0 {
                div { class: "chart empty", span { "Không có giá trị" } }
                p { "Chưa có dữ liệu" }
            } else {
                div { class: "chart", role: "img", "aria-label": "{title}: {metric.total} {unit} trong 7 ngày",
                    for (i, n) in metric.per_day.into_iter().enumerate() {
                        div { class: "bar-col", key: "{i}",
                            span { class: if n > 0 { "bar on" } else { "bar" }, style: "height: {n * 100 / max}%" }
                        }
                    }
                }
                p { "{metric.total} {unit}" }
            }
            div { class: "day-labels", "aria-hidden": "true",
                for (i, l) in labels.iter().enumerate() {
                    span { key: "{i}", class: if i == 6 { "today" } else { "" }, "{l}" }
                }
            }
        }
    }
}

#[component]
pub fn ParentReport() -> Element {
    let auth = use_auth();
    let token = auth::session(auth).map(|s| s.token).unwrap_or_default();
    let mut report = use_signal(|| None::<WeeklyReport>);
    let mut error = use_signal(|| None::<String>);

    use_resource(move || {
        let t = token.clone();
        async move {
            let tz = document::eval("return -new Date().getTimezoneOffset()").await.ok().and_then(|v| v.as_i64()).unwrap_or(0);
            match api::weekly_report(&t, tz).await {
                Ok(r) => {
                    report.set(Some(r));
                    error.set(None);
                }
                Err(e) => error.set(Some(e.message)),
            }
        }
    });

    rsx! {
        ParentShell { title: "Báo cáo tuần", subtitle: SUBTITLE, tab: 2,
            action: rsx! { button { class: "btn-outline block", onclick: move |_| { navigator().replace(Route::Home {}); }, "Quay lại với bé" } },
            if let Some(msg) = error() {
                p { class: "form-error", role: "alert", "{msg}" }
            }
            match report() {
                None => rsx! { if error().is_none() { p { "Đang tải..." } } },
                Some(r) => rsx! {
                    div { class: "range", Icon { src: ICON_CALENDAR, size: 20 } "Tuần này · {r.from} – {r.to}" }
                    div { class: "note-card",
                        Icon { src: ICON_CHART, size: 28 }
                        p { if r.enough_data { "Đã tổng hợp từ 7 ngày gần nhất." } else { "Chưa có đủ dữ liệu để tổng hợp báo cáo." } }
                    }
                    div { class: "metrics",
                        for m in r.metrics.clone() {
                            MetricCard { key: "{m.kind.as_str()}", metric: m, labels: r.day_labels.clone() }
                        }
                    }
                    section { class: "story-part",
                        h3 { "Nhận xét hoạt động" }
                        p { "{summary(&r)}" }
                    }
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(enough: bool, totals: [u32; 5]) -> WeeklyReport {
        let kinds = [EventKind::EmotionDone, EventKind::StoryRead, EventKind::RoutineActivityDone, EventKind::CalmDone, EventKind::AacSpoken];
        WeeklyReport {
            from: "21/11".into(),
            to: "27/11".into(),
            day_labels: std::array::from_fn(|i| format!("d{i}")),
            metrics: kinds.iter().zip(totals).map(|(&kind, total)| WeeklyMetric { kind, total, per_day: [0; 7] }).collect(),
            enough_data: enough,
        }
    }

    #[test]
    fn summary_reads_the_totals_or_asks_for_more_days() {
        assert!(summary(&report(false, [0, 1, 0, 1, 0])).contains("thêm vài ngày"));
        let s = summary(&report(true, [2, 3, 5, 4, 7]));
        assert!(s.contains("5 hoạt động") && s.contains("3 truyện") && s.contains("2 vòng") && s.contains("4 lần") && s.contains("7 câu"), "{s}");
    }
}
