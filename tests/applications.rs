use app::models::{Category, EventKind, JobApplication, Status, TimelineEvent};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil::Date};

async fn application(company: &str, status: Status) -> laravel::Result<JobApplication> {
    create!(JobApplication::factory() {
        company_name: company,
        status
    })
    .await
}

#[laravel::test]
async fn the_tracker_is_open_until_sign_in_is_turned_on(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Applications/Index")
        .equals("auth.enabled", false);
}

#[laravel::test]
async fn an_application_can_be_added(app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;

    app.post("/applications")
        .form([
            ("company_name", "Acme"),
            ("position", "Senior Backend Engineer"),
            ("status", "applied"),
            ("category_id", &category.id.to_string()),
            ("applied_on", "2026-03-04"),
            ("work_mode", "remote"),
            ("salary", ""),
        ])
        .await
        .assert_redirect();

    let stored = JobApplication::first_where(JobApplication::company_name.eq("Acme"))
        .await?
        .expect("stored");

    assert_eq!(stored.status, Status::Applied);
    assert_eq!(stored.category_id, Some(category.id));
    assert_eq!(
        stored.applied_on.map(|date| date.to_string()).as_deref(),
        Some("2026-03-04")
    );
    assert_eq!(stored.salary, None);

    Ok(())
}

#[laravel::test]
async fn an_application_needs_a_company_and_a_position(app: Application) {
    app.post("/applications")
        .from("/applications/create")
        .form([("company_name", ""), ("position", ""), ("status", "applied")])
        .await
        .assert_redirect_back_with_errors(&["company_name", "position"]);
}

#[laravel::test]
async fn search_looks_through_fields_and_the_timeline(app: Application) -> laravel::Result<()> {
    let acme = create!(JobApplication {
        company_name: "Acme",
        position: "Backend Engineer",
        notes: "They use Rust and PostgreSQL",
    })
    .await?;
    let globex = application("Globex", Status::Applied).await?;

    create!(TimelineEvent {
        job_application_id: globex.id,
        kind: EventKind::TechnicalInterview,
        body: "Pair programming on a rate limiter",
    })
    .await?;

    app.get("/?q=rust+acme")
        .await
        .assert_inertia()
        .has_count("applications.data", 1)
        .equals("applications.data.0.id", acme.id);
    app.get("/?q=rate+limiter")
        .await
        .assert_inertia()
        .has_count("applications.data", 1)
        .equals("applications.data.0.id", globex.id);
    app.get("/?q=cobol")
        .await
        .assert_inertia()
        .has_count("applications.data", 0);

    Ok(())
}

#[laravel::test]
async fn applications_filter_by_status_and_category(app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;

    create!(JobApplication::factory() {
        company_name: "Acme",
        category_id: category.id
    })
    .await?;
    application("Globex", Status::Rejected).await?;
    application("Initech", Status::Interviewing).await?;

    app.get("/?status=active")
        .await
        .assert_inertia()
        .has_count("applications.data", 2)
        .equals("counts.all", 3)
        .equals("counts.active", 2)
        .equals("counts.rejected", 1);

    app.get(format!("/?category={}", category.id))
        .await
        .assert_inertia()
        .has_count("applications.data", 1)
        .equals("applications.data.0.company_name", "Acme");

    Ok(())
}

#[laravel::test]
async fn applications_can_be_sorted(app: Application) -> laravel::Result<()> {
    let globex = create!(JobApplication::factory() {
        company_name: "Globex",
        applied_on: "2026-03-01".parse::<Date>()?,
    })
    .await?;
    let acme = create!(JobApplication::factory() {
        company_name: "Acme",
        applied_on: "2026-03-05".parse::<Date>()?,
    })
    .await?;

    app.get("/")
        .await
        .assert_inertia()
        .equals("filters.sort", json!(null))
        .equals("applications.data.0.id", acme.id);

    app.get("/?sort=oldest")
        .await
        .assert_inertia()
        .equals("filters.sort", "oldest")
        .equals("applications.data.0.id", globex.id);

    app.get("/?sort=company")
        .await
        .assert_inertia()
        .equals("applications.data.0.id", acme.id);

    app.get("/?sort=salary")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.sort", json!(null))
        .equals("applications.data.0.id", acme.id);

    Ok(())
}

#[laravel::test]
async fn an_application_can_be_edited(app: Application) -> laravel::Result<()> {
    let acme = application("Acme", Status::Applied).await?;

    app.get(format!("/applications/{}/edit", acme.id))
        .await
        .assert_inertia()
        .component("Applications/Edit")
        .equals("application.id", acme.id);

    app.put(format!("/applications/{}", acme.id))
        .form([
            ("company_name", "Acme Robotics"),
            ("position", "Staff Engineer"),
            ("status", "offer"),
            ("salary", "€95k"),
        ])
        .await
        .assert_redirect_to(format!("/applications/{}", acme.id));

    let stored = JobApplication::find_or_fail(acme.id).await?;

    assert_eq!(stored.company_name, "Acme Robotics");
    assert_eq!(stored.status, Status::Offer);
    assert_eq!(stored.salary.as_deref(), Some("€95k"));

    let event = TimelineEvent::first_where(TimelineEvent::job_application_id.eq(acme.id))
        .await?
        .expect("logged");

    assert_eq!(event.title.as_deref(), Some("Applied → Offer"));

    Ok(())
}

#[laravel::test]
async fn deleting_an_application_takes_its_timeline_with_it(app: Application) -> laravel::Result<()> {
    let event = TimelineEvent::factory().create().await?;

    app.delete(format!("/applications/{}", event.job_application_id))
        .await
        .assert_redirect_to("/");

    app.assert_database_empty("job_applications").await;
    app.assert_model_missing(&event).await;

    Ok(())
}

#[laravel::test]
async fn changing_the_status_is_noted_on_the_timeline(app: Application) -> laravel::Result<()> {
    let acme = application("Acme", Status::Applied).await?;

    app.put(format!("/applications/{}/status", acme.id))
        .form([("status", "interviewing")])
        .await
        .assert_redirect();

    assert_eq!(
        JobApplication::find_or_fail(acme.id).await?.status,
        Status::Interviewing
    );

    let event = TimelineEvent::first_where(TimelineEvent::job_application_id.eq(acme.id))
        .await?
        .expect("logged");

    assert_eq!(event.kind, EventKind::StatusChange);
    assert_eq!(event.title.as_deref(), Some("Applied → Interviewing"));

    Ok(())
}

#[laravel::test]
async fn in_place_edits_only_change_what_is_sent(app: Application) -> laravel::Result<()> {
    let acme = create!(JobApplication::factory() { notes: "Keep me" }).await?;

    app.patch(format!("/applications/{}/details", acme.id))
        .json(json!({ "starred": true }))
        .await
        .assert_redirect();

    let stored = JobApplication::find_or_fail(acme.id).await?;

    assert!(stored.starred);
    assert_eq!(stored.notes.as_deref(), Some("Keep me"));

    app.patch(format!("/applications/{}/details", acme.id))
        .json(json!({ "notes": null }))
        .await
        .assert_redirect();

    assert_eq!(JobApplication::find_or_fail(acme.id).await?.notes, None);

    Ok(())
}

#[laravel::test]
async fn several_applications_can_be_changed_at_once(app: Application) -> laravel::Result<()> {
    let acme = application("Acme", Status::Applied).await?;
    let globex = application("Globex", Status::Applied).await?;
    let initech = application("Initech", Status::Applied).await?;

    app.post("/applications/bulk")
        .json(json!({ "ids": [acme.id, globex.id], "action": "status", "status": "no_response" }))
        .await
        .assert_redirect();

    assert_eq!(JobApplication::find_or_fail(acme.id).await?.status, Status::NoResponse);
    assert_eq!(JobApplication::find_or_fail(initech.id).await?.status, Status::Applied);

    app.post("/applications/bulk")
        .json(json!({ "ids": [acme.id, globex.id], "action": "delete" }))
        .await
        .assert_redirect();

    assert_eq!(JobApplication::query().count().await?, 1);
    assert_eq!(TimelineEvent::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_board_groups_applications_by_status(app: Application) -> laravel::Result<()> {
    application("Acme", Status::Applied).await?;
    application("Globex", Status::Offer).await?;

    app.get("/board")
        .await
        .assert_inertia()
        .component("Board")
        .has_count("columns", 10)
        .equals("columns.1.status", "applied")
        .equals("columns.1.total", 1)
        .equals("columns.5.applications.0.company_name", "Globex");

    Ok(())
}

#[laravel::test]
async fn insights_summarise_the_search(app: Application) -> laravel::Result<()> {
    application("Acme", Status::Applied).await?;
    application("Globex", Status::Rejected).await?;
    application("Initech", Status::Offer).await?;
    application("Hooli", Status::Saved).await?;

    app.get("/insights")
        .await
        .assert_inertia()
        .component("Insights")
        .equals("totals.total", 4)
        .equals("totals.sent", 3)
        .equals("totals.heard_back", 2)
        .equals("totals.offers", 1);

    Ok(())
}

#[laravel::test]
async fn everything_can_be_exported_as_csv(app: Application) -> laravel::Result<()> {
    let acme = create!(JobApplication {
        company_name: "Acme, Inc.",
        position: "Engineer",
        notes: "Line one\nLine two"
    })
    .await?;

    create!(TimelineEvent {
        job_application_id: acme.id,
        kind: EventKind::Offer,
        title: "Verbal offer"
    })
    .await?;

    let response = app.get("/export").await;
    let csv = response.assert_ok().text();

    assert!(csv.starts_with("Company,Position,Status"));
    assert!(csv.contains("\"Acme, Inc.\",Engineer,Applied"));
    assert!(csv.contains("Offer: Verbal offer"));

    Ok(())
}

#[laravel::test]
async fn upcoming_interviews_and_due_follow_ups_are_surfaced(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-03-10T09:00:00Z".parse::<Timestamp>()?);

    let acme = create!(JobApplication::factory() {
        company_name: "Acme",
        follow_up_on: "2026-03-09".parse::<Date>()?,
    })
    .await?;

    create!(TimelineEvent {
        job_application_id: acme.id,
        kind: EventKind::FinalInterview,
        happened_on: "2026-03-12".parse::<Date>()?,
    })
    .await?;
    create!(TimelineEvent {
        job_application_id: acme.id,
        kind: EventKind::StatusChange,
        happened_on: "2026-03-10".parse::<Date>()?,
    })
    .await?;

    app.get("/")
        .await
        .assert_inertia()
        .has_count("upcoming", 1)
        .equals("upcoming.0.kind", "final_interview")
        .has_count("follow_ups", 1)
        .equals("follow_ups.0.company_name", "Acme");

    Ok(())
}

#[laravel::test]
async fn the_new_application_form_knows_what_is_already_tracked(app: Application) -> laravel::Result<()> {
    let acme = create!(JobApplication::factory() {
        company_name: "Acme",
        status: Status::Rejected,
    })
    .await?;

    app.get("/applications/create")
        .await
        .assert_inertia()
        .component("Applications/Create")
        .has_count("known", 1)
        .equals("known.0.id", acme.id)
        .equals("known.0.company_name", "Acme")
        .equals("known.0.status", "rejected");

    Ok(())
}
