use laravel::http::Download;
use laravel::prelude::*;

use crate::models::JobApplication;

const HEADERS: [&str; 17] = [
    "Company",
    "Position",
    "Status",
    "Category",
    "Applied on",
    "Follow up on",
    "Location",
    "Work mode",
    "Visa sponsorship",
    "Salary",
    "Job posting link",
    "Company website",
    "Where you found it",
    "Notes",
    "Cover letter",
    "Job posting text",
    "Timeline",
];

pub async fn show() -> laravel::Result<Download> {
    let applications = JobApplication::query()
        .with((JobApplication::category, JobApplication::timeline_events))
        .order_by(JobApplication::applied_on.desc())
        .order_by(JobApplication::id.desc())
        .get()
        .await?;

    let mut csv = csv::Writer::from_writer(Vec::new());
    csv.write_record(HEADERS)
        .context("the export header can't be written")?;

    for application in &applications {
        let mut events: Vec<_> = application.timeline_events.iter().collect();
        events.sort_by_key(|event| (event.happened_on, event.id));

        let timeline = events
            .iter()
            .map(|event| {
                let date = event
                    .happened_on
                    .map(|date| date.to_string())
                    .unwrap_or_else(|| "No date".to_owned());
                let detail = [event.title.as_deref(), event.body.as_deref()]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(": ");

                if detail.is_empty() {
                    format!("{date} · {}", event.kind.label())
                } else {
                    format!("{date} · {}: {detail}", event.kind.label())
                }
            })
            .collect::<Vec<_>>()
            .join("\n");

        let date = |date: Option<laravel::time::civil::Date>| date.map(|date| date.to_string()).unwrap_or_default();
        let text = |text: &Option<String>| text.clone().unwrap_or_default();

        csv.write_record([
            application.company_name.clone(),
            application.position.clone(),
            application.status.label().to_owned(),
            application
                .category
                .as_ref()
                .map(|category| category.name.clone())
                .unwrap_or_default(),
            date(application.applied_on),
            date(application.follow_up_on),
            text(&application.location),
            application
                .work_mode
                .map(|mode| mode.label().to_owned())
                .unwrap_or_default(),
            text(&application.visa_sponsorship),
            text(&application.salary),
            text(&application.job_url),
            text(&application.company_website),
            text(&application.source),
            text(&application.notes),
            text(&application.cover_letter),
            text(&application.job_description),
            timeline,
        ])
        .context("an application can't be written to the export")?;
    }

    let bytes = csv
        .into_inner()
        .map_err(|error| laravel::Error::msg(error.to_string()))?;

    Ok(Download::new(
        format!("job-applications-{}.csv", laravel::time::today()),
        bytes,
    ))
}
