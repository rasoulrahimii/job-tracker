use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::applications::{self, NewEvent};
use crate::models::{EventKind, JobApplication, TimelineEvent};

#[laravel::input(fills = TimelineEvent)]
#[validate(anyone)]
pub struct SaveEvent {
    #[validate(not_one_of([EventKind::StatusChange]))]
    pub kind: EventKind,
    #[validate(max_length(255))]
    pub title: Option<String>,
    #[validate(max_length(200000))]
    pub body: Option<String>,
    pub happened_on: Option<Date>,
}

pub async fn store(job_application: JobApplication, Valid(input): Valid<SaveEvent>) -> laravel::Result<Redirect> {
    let event = applications::record_event(
        job_application,
        NewEvent {
            kind: input.kind,
            title: input.title,
            body: input.body,
            happened_on: input.happened_on,
        },
    )
    .await?;

    inertia::flash("toast", format!("{} added to the timeline", event.kind.label()))?;

    Ok(Redirect::back())
}

pub async fn update(mut timeline_event: TimelineEvent, Valid(input): Valid<SaveEvent>) -> laravel::Result<Redirect> {
    update!(timeline_event { ..input }).await?;

    inertia::flash("toast", "Timeline updated")?;

    Ok(Redirect::back())
}

pub async fn destroy(timeline_event: TimelineEvent) -> laravel::Result<Redirect> {
    timeline_event.delete().await?;

    inertia::flash("toast", "Removed from the timeline")?;

    Ok(Redirect::back())
}
