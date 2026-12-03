//! API types shared by `app` and `server`.
use serde::{Deserialize, Serialize};

/// The child's age group (NFR-SEC-02: no exact age is stored). AURA is for children aged 3 to 10.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AgeBand {
    #[serde(rename = "BAND_3_5")]
    Band3To5,
    #[default]
    #[serde(rename = "BAND_6_10")]
    Band6To10,
}

impl AgeBand {
    pub const ALL: [AgeBand; 2] = [AgeBand::Band3To5, AgeBand::Band6To10];

    pub fn as_str(self) -> &'static str {
        match self {
            AgeBand::Band3To5 => "BAND_3_5",
            AgeBand::Band6To10 => "BAND_6_10",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.as_str() == s)
    }

    pub fn label(self) -> &'static str {
        match self {
            AgeBand::Band3To5 => "3–5 tuổi",
            AgeBand::Band6To10 => "6–10 tuổi",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterReq {
    pub email: String,
    pub password: String,
    /// A nickname for the child, not their real name.
    pub display_alias: String,
    pub age_band: AgeBand,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginReq {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub email: String,
    /// `child_name` in sessions saved by older app versions, so an update doesn't log parents out.
    #[serde(alias = "child_name")]
    pub display_alias: String,
    /// Missing from those old sessions until the next `/me` refreshes it.
    #[serde(default)]
    pub age_band: AgeBand,
}

/// Returned by register and login; `token` goes in `Authorization: Bearer <token>`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResp {
    pub token: String,
    pub profile: Profile,
}

/// Body of every non-2xx response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorBody {
    pub error: String,
}

/// Body of PUT /api/v1/parent/pin and POST /api/v1/parent/verify-pin. Exactly 4 digits.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PinReq {
    pub pin: String,
}

/// Parent gate state, returned by GET /api/v1/parent/pin and POST /api/v1/parent/verify-pin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PinStatus {
    pub has_pin: bool,
    /// True only in the response to a correct verify-pin.
    pub unlocked: bool,
    pub attempts_left: u8,
    /// Seconds until the gate unlocks again; 0 when not locked.
    pub locked_secs: u64,
}

// ---------- routine (thời gian biểu) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Period {
    Morning,
    Noon,
    Evening,
}

impl Period {
    pub const ALL: [Period; 3] = [Period::Morning, Period::Noon, Period::Evening];

    pub fn as_str(self) -> &'static str {
        match self {
            Period::Morning => "morning",
            Period::Noon => "noon",
            Period::Evening => "evening",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Period::Morning => "Buổi sáng",
            Period::Noon => "Buổi trưa",
            Period::Evening => "Buổi tối",
        }
    }
}

/// Activity icon keys and their category labels; the app maps each key to an image.
pub const ACTIVITY_ICONS: [(&str, &str); 6] = [
    ("hygiene", "Vệ sinh cá nhân"),
    ("chores", "Việc nhà"),
    ("meal", "Ăn uống"),
    ("school", "Đi học"),
    ("daily", "Sinh hoạt"),
    ("sleep", "Nghỉ ngơi"),
];

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Step {
    pub title: String,
    #[serde(default)]
    pub description: String,
    /// 0 = no timer for this step.
    #[serde(default)]
    pub duration_secs: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Activity {
    pub name: String,
    /// "HH:MM", 24h.
    pub start_time: String,
    /// A key of [`ACTIVITY_ICONS`].
    pub icon: String,
    #[serde(default)]
    pub note: String,
    pub steps: Vec<Step>,
}

impl Activity {
    pub fn total_secs(&self) -> u32 {
        self.steps.iter().map(|s| s.duration_secs).sum()
    }

    /// "06:40 · 3 bước · 3 phút" (duration only when some step has a timer).
    pub fn summary(&self) -> String {
        let mut s = format!("{} · {} bước", self.start_time, self.steps.len());
        if self.total_secs() > 0 {
            s += &format!(" · {}", format_duration(self.total_secs()));
        }
        s
    }
}

/// "30 giây", "2 phút", "1 phút 30 giây".
pub fn format_duration(secs: u32) -> String {
    match (secs / 60, secs % 60) {
        (0, s) => format!("{s} giây"),
        (m, 0) => format!("{m} phút"),
        (m, s) => format!("{m} phút {s} giây"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessions_saved_by_older_apps_still_load() {
        let old: Profile = serde_json::from_str(r#"{"email":"a@b.vn","child_name":"Bin","child_age":4}"#).unwrap();
        assert_eq!((old.display_alias.as_str(), old.age_band), ("Bin", AgeBand::Band6To10));
        let new: Profile = serde_json::from_str(r#"{"email":"a@b.vn","display_alias":"Bin","age_band":"BAND_3_5"}"#).unwrap();
        assert_eq!(new.age_band, AgeBand::Band3To5);
    }

    #[test]
    fn durations_and_summary() {
        assert_eq!(format_duration(30), "30 giây");
        assert_eq!(format_duration(180), "3 phút");
        assert_eq!(format_duration(90), "1 phút 30 giây");
        let step = |d| Step { title: "x".into(), description: String::new(), duration_secs: d };
        let mut a = Activity { name: "Đánh răng".into(), start_time: "06:40".into(), icon: "hygiene".into(), note: String::new(), steps: vec![step(30), step(120), step(30)] };
        assert_eq!(a.summary(), "06:40 · 3 bước · 3 phút");
        a.steps.iter_mut().for_each(|s| s.duration_secs = 0);
        assert_eq!(a.summary(), "06:40 · 3 bước");
    }
}

// ---------- events (for stars and the weekly report) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    RoutineStepDone,
    RoutineActivityDone,
    AacSpoken,
    CalmDone,
    StoryRead,
    EmotionDone,
}

impl EventKind {
    pub const ALL: [EventKind; 6] = [
        EventKind::RoutineStepDone,
        EventKind::RoutineActivityDone,
        EventKind::AacSpoken,
        EventKind::CalmDone,
        EventKind::StoryRead,
        EventKind::EmotionDone,
    ];

    /// Stars one event earns: +3 per finished activity (REQ-05), +5 bonus for a finished Emotion Gym round (REQ-04).
    pub fn stars(self) -> u32 {
        match self {
            EventKind::RoutineActivityDone => 3,
            EventKind::EmotionDone => 5,
            EventKind::CalmDone | EventKind::StoryRead => 1,
            EventKind::RoutineStepDone | EventKind::AacSpoken => 0,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            EventKind::RoutineStepDone => "routine_step_done",
            EventKind::RoutineActivityDone => "routine_activity_done",
            EventKind::AacSpoken => "aac_spoken",
            EventKind::CalmDone => "calm_done",
            EventKind::StoryRead => "story_read",
            EventKind::EmotionDone => "emotion_done",
        }
    }
}

/// One item of the batch in POST /api/v1/events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventReq {
    pub kind: EventKind,
    /// Short context, e.g. the activity name.
    #[serde(default)]
    pub detail: String,
    /// Made by the app when the event happens; the same id sent again is ignored (REQ-08 dedup).
    #[serde(default)]
    pub client_event_id: Option<String>,
    /// Unix seconds when it happened on the device, so events synced later land on the right day.
    #[serde(default)]
    pub created_at: Option<i64>,
}

/// Parent gate: wrong PINs before the lock, and how long it lasts (REQ-07). Shared so the app's offline check matches the server.
pub const PIN_MAX_ATTEMPTS: u8 = 5;
pub const PIN_LOCK_SECS: u64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Stars {
    pub stars: u32,
}

// ---------- AAC (giao tiếp bằng thẻ) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AacCategory {
    Needs,
    Emotions,
    Food,
    Activities,
    Toys,
    /// Connecting words ("Nữa", "Cảm ơn"): only offered as predictions, no tab.
    Words,
}

impl AacCategory {
    pub const ALL: [AacCategory; 6] = [
        AacCategory::Needs,
        AacCategory::Emotions,
        AacCategory::Food,
        AacCategory::Activities,
        AacCategory::Toys,
        AacCategory::Words,
    ];
    /// Categories that get a tab.
    pub const TABS: [AacCategory; 5] = [
        AacCategory::Needs,
        AacCategory::Emotions,
        AacCategory::Food,
        AacCategory::Activities,
        AacCategory::Toys,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            AacCategory::Needs => "needs",
            AacCategory::Emotions => "emotions",
            AacCategory::Food => "food",
            AacCategory::Activities => "activities",
            AacCategory::Toys => "toys",
            AacCategory::Words => "words",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.as_str() == s)
    }

    pub fn label(self) -> &'static str {
        match self {
            AacCategory::Needs => "Nhu cầu",
            AacCategory::Emotions => "Cảm xúc",
            AacCategory::Food => "Ăn uống",
            AacCategory::Activities => "Hoạt động",
            AacCategory::Toys => "Đồ chơi",
            AacCategory::Words => "Từ nối",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AacCard {
    pub id: i64,
    pub category: AacCategory,
    pub label: String,
    /// Image key; the app maps it to an icon.
    pub icon: String,
    /// Card ids that usually come next, most likely first: the starting counts of the app's bigram model (REQ-02).
    #[serde(default)]
    pub next: Vec<i64>,
}

// ---------- social stories (truyện xã hội) ----------

/// The four kinds of sentence a social story is built from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SentenceType {
    Descriptive,
    Perspective,
    Directive,
    Affirmative,
}

impl SentenceType {
    /// Pages of a story, in reading order.
    pub const ALL: [SentenceType; 4] =
        [SentenceType::Descriptive, SentenceType::Perspective, SentenceType::Directive, SentenceType::Affirmative];

    pub fn label(self) -> &'static str {
        match self {
            SentenceType::Descriptive => "Mô tả tình huống",
            SentenceType::Perspective => "Cảm xúc của mọi người",
            SentenceType::Directive => "Bé có thể làm gì",
            SentenceType::Affirmative => "Lời động viên",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StoryStatus {
    /// Draft waiting for a parent; the child can't see it yet.
    Pending,
    Approved,
}

impl StoryStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            StoryStatus::Pending => "pending",
            StoryStatus::Approved => "approved",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [StoryStatus::Pending, StoryStatus::Approved].into_iter().find(|x| x.as_str() == s)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoryPage {
    pub sentence_type: SentenceType,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StorySummary {
    pub id: i64,
    pub title: String,
    pub pages: u32,
    pub status: StoryStatus,
    /// The child has finished reading it at least once.
    pub read: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Story {
    pub id: i64,
    pub title: String,
    pub topic: String,
    pub context: String,
    pub status: StoryStatus,
    pub pages: Vec<StoryPage>,
}

/// POST /api/v1/stories: what the parent types; the server drafts the four pages.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewStory {
    pub topic: String,
    #[serde(default)]
    pub context: String,
}

/// PUT /api/v1/stories/:id: the parent's edits to a draft.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStory {
    pub title: String,
    pub pages: Vec<StoryPage>,
}

// ---------- weekly report ----------

/// One tracked activity over the last 7 days (oldest day first).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeeklyMetric {
    pub kind: EventKind,
    pub total: u32,
    pub per_day: [u32; 7],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeeklyReport {
    /// First and last day of the window, "dd/mm".
    pub from: String,
    pub to: String,
    /// Weekday initials for each of the 7 days, "T2" … "CN".
    pub day_labels: [String; 7],
    /// Emotion practice, stories, routine, calm corner, in that order.
    pub metrics: Vec<WeeklyMetric>,
    /// Too little activity to say anything about the week.
    pub enough_data: bool,
}
