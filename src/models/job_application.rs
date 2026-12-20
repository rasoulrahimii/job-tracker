use laravel::db::{self, Condition};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Category, EventKind, Status, TimelineEvent, WorkMode};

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
