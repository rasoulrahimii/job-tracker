use std::collections::HashMap;

use job_tracker_core::demo;
use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Category, JobApplication, TimelineEvent};
use crate::support::{date, day};

/// Fill an empty tracker with made-up applications, so there is something to click around in.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if JobApplication::query().exists().await? {
        return Ok(());
    }

    let Some(today) = day(laravel::time::today()) else {
        return Ok(());
    };

    let mut categories = HashMap::new();

    for name in demo::CATEGORIES {
        categories.insert(name, Category::named(name).await?.id);
    }

    for sample in demo::samples(today) {
        let application = create!(JobApplication {
            category_id: categories.get(sample.category).copied(),
            company_name: sample.company_name,
            position: sample.position,
            status: sample.status,
            starred: sample.starred,
            location: sample.location.map(str::to_owned),
            work_mode: sample.work_mode,
            salary: sample.salary.map(str::to_owned),
            visa_sponsorship: sample.visa_sponsorship.map(str::to_owned),
            job_url: sample.job_url.map(str::to_owned),
            company_website: sample.company_website.map(str::to_owned),
            source: sample.source.map(str::to_owned),
            applied_on: sample.applied_on.map(date),
            follow_up_on: sample.follow_up_on.map(date),
            notes: sample.notes.map(str::to_owned),
            cover_letter: sample.cover_letter.map(str::to_owned),
            job_description: sample.job_description.map(str::to_owned),
        })
        .await?;

        for entry in sample.timeline {
            create!(TimelineEvent {
                job_application_id: application.id,
                kind: entry.kind,
                title: entry.title.map(str::to_owned),
                body: entry.body.map(str::to_owned),
                happened_on: date(entry.happened_on),
            })
            .await?;
        }
    }

    Ok(())
}
