use laravel::model::{create, update};
use laravel::time::civil::Date;

use crate::models::{EventKind, JobApplication, Status, TimelineEvent};

/// Move an application to a new status and note the change on its timeline.
pub async fn change_status(mut application: JobApplication, status: Status) -> laravel::Result<JobApplication> {
    let previous = application.status;

    if previous == status {
        return Ok(application);
    }

    update!(application { status }).await?;
    log_status_change(&application, previous).await?;

    Ok(application)
}

pub async fn log_status_change(application: &JobApplication, previous: Status) -> laravel::Result<()> {
    create!(TimelineEvent {
        job_application_id: application.id,
        kind: EventKind::StatusChange,
        title: format!("{} → {}", previous.label(), application.status.label()),
        happened_on: laravel::time::today(),
    })
    .await?;

    Ok(())
}

pub struct NewEvent {
    pub kind: EventKind,
    pub title: Option<String>,
    pub body: Option<String>,
    pub happened_on: Option<Date>,
}

/// Add an event to an application's timeline, moving the application forward when the event implies it:
/// an interview makes it "interviewing", a rejection closes it. Events never move an application backwards.
pub async fn record_event(mut application: JobApplication, event: NewEvent) -> laravel::Result<TimelineEvent> {
    let recorded = create!(TimelineEvent {
        job_application_id: application.id,
        kind: event.kind,
        title: event.title,
        body: event.body,
        happened_on: event.happened_on,
    })
    .await?;

    if let Some(status) = event.kind.implied_status()
        && advances(application.status, status)
    {
        update!(application { status }).await?;
    }

    Ok(recorded)
}

fn advances(current: Status, next: Status) -> bool {
    match (current.stage(), next.stage()) {
        (Some(current), Some(next)) => next > current,
        (Some(_), None) => true,
        (None, _) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_only_move_an_application_forward() {
        assert!(advances(Status::Applied, Status::Interviewing));
        assert!(advances(Status::Interviewing, Status::Rejected));
        assert!(!advances(Status::Interviewing, Status::Screening));
        assert!(!advances(Status::Offer, Status::Offer));
        assert!(!advances(Status::Rejected, Status::Interviewing));
    }
}
