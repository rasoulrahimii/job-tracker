use app::actions::imports::{self, Options};
use app::models::{Category, EventKind, JobApplication, Status, TimelineEvent, WorkMode};
use app::support::spreadsheet::Table;
use laravel::http::client::Attachment;
use laravel::storage::{self, FakeDisk};
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;

const SHEET: &str = "\
Company Name,Date I've applied,Company Location,Remote/Hybrid/On-site,Position Name,Notes,HR interview,Technical Interview,Result
Acme,\"Apr 11, 2024\nJul 13, 2024\",\"Lisbon, Portugal\",Hybrid,\"Backend Engineer\nPlatform Engineer\",-,\"Apr 20, 2024\",\"Apr 28, 2024\",Rejected on May 2
Globex,2024/05/01,Remote,-,PHP Developer,Applied via email,,,
Initech,\"May 9, 2024\",Berlin,Remote with relocation,Engineer,,,,I declined their offer.
,,,,Orphan row without a company,,,,
";

fn options(default_status: Status) -> Options {
    Options {
        category: None,
        default_status,
        stale_after_days: None,
        day_first: false,
        skip_duplicates: true,
    }
}

fn mapping(table: &Table) -> Vec<String> {
    imports::guess_targets(&table.headers)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

#[laravel::test]
async fn a_spreadsheet_becomes_applications_with_timelines(_app: Application) -> laravel::Result<()> {
    let table = Table::read(SHEET.as_bytes())?;
    let summary = imports::run(&table, &mapping(&table), &options(Status::Applied)).await?;

    assert_eq!((summary.imported, summary.blank, summary.duplicates), (3, 1, 0));

    let acme = JobApplication::first_where(JobApplication::company_name.eq("Acme"))
        .await?
        .expect("Acme");

    assert_eq!(acme.status, Status::Rejected);
    assert_eq!(acme.position, "Backend Engineer\nPlatform Engineer");
    assert_eq!(acme.work_mode, Some(WorkMode::Hybrid));
    assert_eq!(acme.location.as_deref(), Some("Lisbon, Portugal"));
    assert_eq!(
        acme.applied_on.map(|date| date.to_string()).as_deref(),
        Some("2024-04-11")
    );
    assert_eq!(acme.notes, None);

    let events = TimelineEvent::query()
        .filter(TimelineEvent::job_application_id.eq(acme.id))
        .order_by(TimelineEvent::happened_on)
        .get()
        .await?;
    let timeline: Vec<(EventKind, String)> = events
        .iter()
        .map(|event| {
            (
                event.kind,
                event.happened_on.map(|date| date.to_string()).unwrap_or_default(),
            )
        })
        .collect();

    assert_eq!(
        timeline,
        [
            (EventKind::Screening, "2024-04-20".to_owned()),
            (EventKind::TechnicalInterview, "2024-04-28".to_owned()),
            (EventKind::Rejection, "2024-05-02".to_owned()),
            (EventKind::Applied, "2024-07-13".to_owned()),
        ]
    );

    let globex = JobApplication::first_where(JobApplication::company_name.eq("Globex"))
        .await?
        .expect("Globex");

    assert_eq!(globex.status, Status::Applied);
    assert_eq!(globex.work_mode, Some(WorkMode::Remote));
    assert_eq!(globex.location, None);
    assert_eq!(globex.notes.as_deref(), Some("Applied via email"));

    let initech = JobApplication::first_where(JobApplication::company_name.eq("Initech"))
        .await?
        .expect("Initech");

    assert_eq!(initech.status, Status::Withdrawn);
    assert_eq!(initech.notes.as_deref(), Some("Work mode: Remote with relocation"));

    Ok(())
}

#[laravel::test]
async fn importing_twice_skips_what_is_already_there(_app: Application) -> laravel::Result<()> {
    let table = Table::read(SHEET.as_bytes())?;
    let mapping = mapping(&table);

    imports::run(&table, &mapping, &options(Status::Applied)).await?;

    let again = imports::run(&table, &mapping, &options(Status::Applied)).await?;

    assert_eq!((again.imported, again.duplicates), (0, 3));
    assert_eq!(JobApplication::query().count().await?, 3);

    Ok(())
}

#[laravel::test]
async fn old_unanswered_applications_can_be_marked_as_no_response(app: Application) -> laravel::Result<()> {
    app.travel_to("2024-12-01T12:00:00Z".parse::<laravel::time::Timestamp>()?);

    let table = Table::read(SHEET.as_bytes())?;
    let options = Options {
        stale_after_days: Some(60),
        ..options(Status::Applied)
    };

    imports::run(&table, &mapping(&table), &options).await?;

    let status = |company: &'static str| async move {
        JobApplication::first_where(JobApplication::company_name.eq(company))
            .await
            .map(|found| found.map(|found| found.status))
    };

    assert_eq!(status("Globex").await?, Some(Status::NoResponse));
    assert_eq!(status("Acme").await?, Some(Status::Rejected));
    assert_eq!(status("Initech").await?, Some(Status::Withdrawn));

    Ok(())
}

#[laravel::test]
async fn a_spreadsheet_can_be_imported_through_the_browser(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    let upload = app
        .post("/import/file")
        .attach(
            "file",
            Attachment::from_data(SHEET.as_bytes().to_vec(), "search-2024.csv"),
        )
        .await;

    upload.assert_redirect_to("/import");
    assert_eq!(pending_files(&disk).await?.len(), 1);

    let page = app.get("/import").with_cookies_from(&upload).await;

    page.assert_inertia()
        .component("Import")
        .equals("file.name", "search-2024.csv")
        .equals("file.rows", 4)
        .equals("file.columns.0.guess", "company_name")
        .equals("file.columns.6.guess", "event:screening");

    let table = Table::read(SHEET.as_bytes())?;

    app.post("/import")
        .with_cookies_from(&upload)
        .json(json!({
            "mapping": mapping(&table),
            "new_category": "Search 2024",
            "default_status": "applied",
            "skip_duplicates": true,
        }))
        .await
        .assert_redirect_to("/");

    let category = Category::first_where(Category::name.eq("Search 2024"))
        .await?
        .expect("category");

    assert_eq!(
        JobApplication::query()
            .filter(JobApplication::category_id.eq(category.id))
            .count()
            .await?,
        3
    );
    assert!(pending_files(&disk).await?.is_empty());

    Ok(())
}

async fn pending_files(disk: &FakeDisk) -> laravel::Result<Vec<String>> {
    disk.files("imports").try_collect().await
}

#[laravel::test]
async fn a_file_that_is_not_a_spreadsheet_is_refused(app: Application) {
    app.post("/import/file")
        .from("/import")
        .attach(
            "file",
            Attachment::from_data(vec![0xff, 0xfe, 0x00, 0x41], "broken.csv"),
        )
        .await
        .assert_redirect_back_with_errors(&["file"]);
}

#[laravel::test]
async fn the_import_command_reads_a_csv_file(app: Application) -> laravel::Result<()> {
    let path = std::env::temp_dir().join(format!("job-tracker-import-{}.csv", std::process::id()));
    std::fs::write(&path, SHEET)?;

    app.command(&format!(
        "applications:import {} --category Abroad --stale-after-days 30",
        path.display()
    ))
    .await
    .assert_successful()
    .assert_error_output_contains("Imported 3 applications");

    std::fs::remove_file(&path)?;

    let category = Category::first_where(Category::name.eq("Abroad"))
        .await?
        .expect("category");

    assert_eq!(
        JobApplication::query()
            .filter(JobApplication::category_id.eq(category.id))
            .count()
            .await?,
        3
    );

    Ok(())
}
