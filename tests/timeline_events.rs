use app::models::{EventKind, JobApplication, Status, TimelineEvent};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn timeline_events_move_an_application_forward_but_never_back(app: Application) -> laravel::Result<()> {
    let acme = JobApplication::factory().create().await?;
    let events = format!("/applications/{}/events", acme.id);

    app.post(&events)
        .form([
            ("kind", "technical_interview"),
            ("happened_on", "2026-03-10"),
            ("body", "System design round"),
        ])
        .await
        .assert_redirect();

    assert_eq!(
        JobApplication::find_or_fail(acme.id).await?.status,
        Status::Interviewing
    );

    app.post(&events)
        .form([("kind", "screening"), ("happened_on", "2026-03-01")])
        .await
        .assert_redirect();

    assert_eq!(
        JobApplication::find_or_fail(acme.id).await?.status,
        Status::Interviewing
    );

    app.post(&events)
        .form([("kind", "rejection"), ("happened_on", "2026-03-20")])
        .await
        .assert_redirect();

    assert_eq!(JobApplication::find_or_fail(acme.id).await?.status, Status::Rejected);

    app.get(format!("/applications/{}", acme.id))
        .await
        .assert_inertia()
        .component("Applications/Show")
        .has_count("application.timeline_events", 3);

    Ok(())
}

#[laravel::test]
async fn a_status_change_cannot_be_written_by_hand(app: Application) -> laravel::Result<()> {
    let acme = JobApplication::factory().create().await?;

    app.post(format!("/applications/{}/events", acme.id))
        .from(&format!("/applications/{}", acme.id))
        .form([("kind", "status_change"), ("title", "Applied → Offer")])
        .await
        .assert_redirect_back_with_errors(&["kind"]);

    app.assert_database_empty("timeline_events").await;

    Ok(())
}

#[laravel::test]
async fn a_timeline_event_can_be_corrected_and_removed(app: Application) -> laravel::Result<()> {
    let event = create!(TimelineEvent::factory() { kind: EventKind::Screening }).await?;

    app.put(format!("/events/{}", event.id))
        .form([
            ("kind", "interview"),
            ("title", "Call with the recruiter"),
            ("happened_on", "2026-03-12"),
        ])
        .await
        .assert_redirect();

    let corrected = TimelineEvent::find_or_fail(event.id).await?;

    assert_eq!(corrected.kind, EventKind::Interview);
    assert_eq!(corrected.title.as_deref(), Some("Call with the recruiter"));
    assert_eq!(
        corrected.happened_on.map(|date| date.to_string()).as_deref(),
        Some("2026-03-12")
    );

    app.delete(format!("/events/{}", event.id)).await.assert_redirect();

    app.assert_model_missing(&event).await;

    Ok(())
}
