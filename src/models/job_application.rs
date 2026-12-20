use laravel::db::{self, Condition};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::{Category, EventKind, TimelineEvent};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Saved,
    Applied,
    Screening,
    Assessment,
    Interviewing,
    Offer,
    Accepted,
    Rejected,
    Withdrawn,
    NoResponse,
}

impl Status {
    pub const ALL: [Status; 10] = [
        Status::Saved,
        Status::Applied,
        Status::Screening,
        Status::Assessment,
        Status::Interviewing,
        Status::Offer,
        Status::Accepted,
        Status::Rejected,
        Status::Withdrawn,
        Status::NoResponse,
    ];

    pub const ACTIVE: [Status; 6] = [
        Status::Saved,
        Status::Applied,
        Status::Screening,
        Status::Assessment,
        Status::Interviewing,
        Status::Offer,
    ];

    pub const CLOSED: [Status; 4] = [
        Status::Accepted,
        Status::Rejected,
        Status::Withdrawn,
        Status::NoResponse,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Status::Saved => "saved",
            Status::Applied => "applied",
            Status::Screening => "screening",
            Status::Assessment => "assessment",
            Status::Interviewing => "interviewing",
            Status::Offer => "offer",
            Status::Accepted => "accepted",
            Status::Rejected => "rejected",
            Status::Withdrawn => "withdrawn",
            Status::NoResponse => "no_response",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Status::Saved => "Saved",
            Status::Applied => "Applied",
            Status::Screening => "Screening",
            Status::Assessment => "Assessment",
            Status::Interviewing => "Interviewing",
            Status::Offer => "Offer",
            Status::Accepted => "Accepted",
            Status::Rejected => "Rejected",
            Status::Withdrawn => "Withdrawn",
            Status::NoResponse => "No response",
        }
    }

    pub fn from_key(key: &str) -> Option<Status> {
        Status::ALL.into_iter().find(|status| status.key() == key)
    }

    pub fn is_active(self) -> bool {
        Status::ACTIVE.contains(&self)
    }

    /// How far along the pipeline a status is. Closed statuses have no stage.
    pub fn stage(self) -> Option<usize> {
        Status::ACTIVE.iter().position(|status| *status == self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WorkMode {
    Remote,
    Hybrid,
    Onsite,
}

impl WorkMode {
    pub fn key(self) -> &'static str {
        match self {
            WorkMode::Remote => "remote",
            WorkMode::Hybrid => "hybrid",
            WorkMode::Onsite => "onsite",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WorkMode::Remote => "Remote",
            WorkMode::Hybrid => "Hybrid",
            WorkMode::Onsite => "On-site",
        }
    }

    pub fn from_key(key: &str) -> Option<WorkMode> {
        [WorkMode::Remote, WorkMode::Hybrid, WorkMode::Onsite]
            .into_iter()
            .find(|mode| mode.key() == key)
    }
}

#[model]
pub struct JobApplication {
    pub id: i64,
    pub category_id: Option<i64>,
    pub company_name: String,
    pub position: String,
    #[default]
    pub status: Status,
    #[default]
    pub starred: bool,
    pub location: Option<String>,
    pub work_mode: Option<WorkMode>,
    pub visa_sponsorship: Option<String>,
    pub salary: Option<String>,
    pub job_url: Option<String>,
    pub company_website: Option<String>,
    pub source: Option<String>,
    pub applied_on: Option<Date>,
    pub follow_up_on: Option<Date>,
    pub notes: Option<String>,
    pub cover_letter: Option<String>,
    pub job_description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[has_many]
    pub timeline_events: HasMany<TimelineEvent>,
}

impl JobApplication {
    /// Applications where every word of the search appears somewhere: in a field or on the timeline.
    pub fn matching(search: &str) -> Condition {
        db::all(search.split_whitespace().take(8).map(|word| {
            db::any([
                JobApplication::company_name.contains(word),
                JobApplication::position.contains(word),
                JobApplication::location.contains(word),
                JobApplication::salary.contains(word),
                JobApplication::source.contains(word),
                JobApplication::job_url.contains(word),
                JobApplication::visa_sponsorship.contains(word),
                JobApplication::notes.contains(word),
                JobApplication::cover_letter.contains(word),
                JobApplication::job_description.contains(word),
                JobApplication::timeline_events
                    .exists_where(TimelineEvent::title.contains(word) | TimelineEvent::body.contains(word)),
            ])
        }))
    }

    pub fn is_active() -> Condition {
        JobApplication::status.is_in(Status::ACTIVE)
    }

    pub fn is_closed() -> Condition {
        JobApplication::status.is_in(Status::CLOSED)
    }

    pub fn interviews() -> Condition {
        TimelineEvent::kind.is_in(EventKind::INTERVIEWS)
    }
}

#[factory(JobApplication)]
pub struct JobApplicationFactory;

impl JobApplicationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<JobApplication> {
        create!(JobApplication {
            company_name: fake.company(),
            position: fake.words(3),
        })
    }
}
