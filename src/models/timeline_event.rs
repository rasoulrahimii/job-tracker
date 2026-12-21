use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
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

impl TimelineEvent {
    pub fn is_interview() -> Condition {
        TimelineEvent::kind.is_in(EventKind::INTERVIEWS)
    }

    pub fn is_schedulable() -> Condition {
        TimelineEvent::kind.is_in(EventKind::SCHEDULABLE)
    }
}

#[factory(TimelineEvent)]
pub struct TimelineEventFactory;

impl TimelineEventFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TimelineEvent> {
        create!(TimelineEvent {
            job_application: JobApplication::factory(),
            title: fake.sentence(),
            happened_on: laravel::time::today(),
        })
    }
}
