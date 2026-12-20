use std::collections::HashMap;

use job_tracker_core::import::{Draft, Reading};
use laravel::db;
use laravel::model::create;

pub use job_tracker_core::import::{Summary, TARGETS, guess_target, guess_targets, is_target};

use crate::models::{Category, JobApplication, Status, TimelineEvent};
use crate::support::spreadsheet::Table;
use crate::support::{date, day};

pub struct Options {
    /// The category for rows that don't name their own.
    pub category: Option<Category>,
    /// The status for rows whose status can't be told from the sheet.
    pub default_status: Status,
    /// Mark applications that are still waiting after this many days as "no response".
    pub stale_after_days: Option<u32>,
    /// Read `3/4/2025` as 3 April rather than March 4.
    pub day_first: bool,
    pub skip_duplicates: bool,
}

pub async fn run(table: &Table, mapping: &[String], options: &Options) -> laravel::Result<Summary> {
    let Some(today) = day(laravel::time::today()) else {
        return Err(laravel::Error::msg("today's date is out of range"));
    };
    let reading = Reading {
        default_status: options.default_status,
        stale_after_days: options.stale_after_days,
        day_first: options.day_first,
        today,
    };

    db::transaction(async |_| {
        let mut summary = Summary::default();
        let mut categories: HashMap<String, Category> = HashMap::new();

        for row in &table.rows {
            let Some(draft) = Draft::read(row, mapping, &reading) else {
                summary.blank += 1;
                continue;
            };

            if options.skip_duplicates && exists(&draft).await? {
                summary.duplicates += 1;
                continue;
            }

            let category_id = match &draft.category {
                Some(name) => {
                    if !categories.contains_key(name) {
                        categories.insert(name.clone(), Category::named(name).await?);
                    }

                    categories.get(name).map(|category| category.id)
                }
                None => options.category.as_ref().map(|category| category.id),
            };

            save(draft, category_id).await?;
            summary.imported += 1;
        }

        Ok(summary)
    })
    .await
}

async fn exists(draft: &Draft) -> laravel::Result<bool> {
    JobApplication::query()
        .filter(JobApplication::company_name.eq(&draft.company_name))
        .filter(JobApplication::position.eq(&draft.position))
        .filter(JobApplication::applied_on.eq(draft.applied_on.map(date)))
        .exists()
        .await
}

async fn save(draft: Draft, category_id: Option<i64>) -> laravel::Result<()> {
    let application = create!(JobApplication {
        category_id,
        company_name: draft.company_name,
        position: draft.position,
        status: draft.status,
        applied_on: draft.applied_on.map(date),
        follow_up_on: draft.follow_up_on.map(date),
        location: draft.location,
        work_mode: draft.work_mode,
        visa_sponsorship: draft.visa_sponsorship,
        salary: draft.salary,
        job_url: draft.job_url,
        company_website: draft.company_website,
        source: draft.source,
        notes: draft.notes,
        cover_letter: draft.cover_letter,
        job_description: draft.job_description,
    })
    .await?;

    for event in draft.events {
        create!(TimelineEvent {
            job_application_id: application.id,
            kind: event.kind,
            title: event.title,
            body: event.body,
            happened_on: event.on.map(date),
        })
        .await?;
    }

    Ok(())
}
