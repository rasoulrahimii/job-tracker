use laravel::model::{BelongsTo, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{EventKind, JobApplication};

/// Something that happened to an application: an interview, an assignment, a note, a rejection.
#[model]
pub struct TimelineEvent {
    pub id: i64,
    pub job_application_id: i64,
    #[default]
    pub kind: EventKind,
    pub title: Option<String>,
    pub body: Option<String>,
    pub happened_on: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub job_application: BelongsTo<JobApplication>,
}
