//! The records the browser stores. Their field names match what the server sends, so the same pages render both.

use job_tracker_core::{AttachmentKind, Day, EventKind, Status, WorkMode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Application {
    pub id: i64,
    #[serde(default)]
    pub category_id: Option<i64>,
    pub company_name: String,
    pub position: String,
    pub status: Status,
    #[serde(default)]
    pub starred: bool,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub work_mode: Option<WorkMode>,
    #[serde(default)]
    pub visa_sponsorship: Option<String>,
    #[serde(default)]
    pub salary: Option<String>,
    #[serde(default)]
    pub job_url: Option<String>,
    #[serde(default)]
    pub company_website: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub applied_on: Option<Day>,
    #[serde(default)]
    pub follow_up_on: Option<Day>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub cover_letter: Option<String>,
    #[serde(default)]
    pub job_description: Option<String>,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelineEvent {
    pub id: i64,
    pub job_application_id: i64,
    pub kind: EventKind,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub happened_on: Option<Day>,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

/// A file kept with an application. The file itself never passes through here: the page keeps it in the
/// browser's storage under this record's id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attachment {
    pub id: i64,
    pub job_application_id: i64,
    #[serde(default)]
    pub kind: AttachmentKind,
    pub name: String,
    pub size: u64,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Category {
    pub id: i64,
    pub name: String,
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub position: i64,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

fn default_color() -> String {
    "indigo".to_owned()
}

pub const COLORS: [&str; 9] = [
    "indigo", "sky", "emerald", "amber", "rose", "violet", "teal", "orange", "zinc",
];
