use job_tracker_core::export::{self, Entry, Row};
use laravel::http::Download;
use laravel::prelude::*;

use crate::models::JobApplication;
use crate::support::day;

pub async fn show() -> laravel::Result<Download> {
    let applications = JobApplication::query()
        .with((JobApplication::category, JobApplication::timeline_events))
        .order_by(JobApplication::applied_on.desc())
        .order_by(JobApplication::id.desc())
        .get()
        .await?;

    let rows = applications.into_iter().map(|application| Row {
        category: application.category.as_ref().map(|category| category.name.clone()),
        timeline: application
            .timeline_events
            .iter()
            .map(|event| Entry {
                id: event.id,
                kind: event.kind,
                title: event.title.clone(),
                body: event.body.clone(),
                happened_on: event.happened_on.and_then(day),
            })
            .collect(),
        applied_on: application.applied_on.and_then(day),
        follow_up_on: application.follow_up_on.and_then(day),
        company_name: application.company_name,
        position: application.position,
        status: application.status,
        location: application.location,
        work_mode: application.work_mode,
        visa_sponsorship: application.visa_sponsorship,
        salary: application.salary,
        job_url: application.job_url,
        company_website: application.company_website,
        source: application.source,
        notes: application.notes,
        cover_letter: application.cover_letter,
        job_description: application.job_description,
    });

    let csv = export::write(rows).context("the applications can't be written as CSV")?;

    Ok(Download::new(
        format!("job-applications-{}.csv", laravel::time::today()),
        csv,
    ))
}
