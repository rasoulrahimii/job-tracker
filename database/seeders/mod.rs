use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::models::{Category, EventKind, JobApplication, Status, TimelineEvent, WorkMode};

/// Fill an empty tracker with made-up applications, so there is something to click around in.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if JobApplication::query().exists().await? {
        return Ok(());
    }

    let remote = Category::named("Remote roles").await?;
    let local = Category::named("Lisbon and Porto").await?;

    let acme = create!(JobApplication {
        category_id: remote.id,
        company_name: "Acme Robotics",
        position: "Senior Backend Engineer",
        status: Status::Interviewing,
        starred: true,
        location: "Berlin, Germany",
        work_mode: WorkMode::Remote,
        salary: "€85k–100k · I asked for 95k",
        job_url: "https://example.com/careers/senior-backend-engineer",
        company_website: "https://example.com",
        source: "https://www.linkedin.com/jobs/",
        applied_on: days_ago(24),
        follow_up_on: days_ago(-2),
        notes: "Referred by a former colleague. The team owns the fleet-scheduling API.",
        cover_letter: "Hi Acme team,\n\nScheduling problems are my favourite kind of problem…",
        job_description: "We are looking for a senior backend engineer to own our scheduling services.",
    })
    .await?;

    happened(
        &acme,
        EventKind::Screening,
        17,
        Some("Intro call with the recruiter"),
        Some("Talked about the team and the salary range. They move fast."),
    )
    .await?;
    happened(
        &acme,
        EventKind::Assignment,
        12,
        Some("Take-home: rate limiter"),
        Some("Four hours, in any language. Sent it back the next day."),
    )
    .await?;
    happened(
        &acme,
        EventKind::TechnicalInterview,
        5,
        None,
        Some("Walked through the take-home, then a system design question about retries."),
    )
    .await?;
    happened(
        &acme,
        EventKind::FinalInterview,
        -3,
        Some("Final round with the CTO"),
        None,
    )
    .await?;

    let globex = create!(JobApplication {
        category_id: remote.id,
        company_name: "Globex",
        position: "Staff Engineer, Payments",
        status: Status::Offer,
        location: "London, UK",
        work_mode: WorkMode::Remote,
        salary: "£95k + equity",
        applied_on: days_ago(41),
        source: "Company careers page",
    })
    .await?;

    happened(&globex, EventKind::Screening, 35, None, None).await?;
    happened(
        &globex,
        EventKind::TechnicalInterview,
        27,
        None,
        Some("Live coding: idempotent payment retries."),
    )
    .await?;
    happened(&globex, EventKind::FinalInterview, 15, None, None).await?;
    happened(
        &globex,
        EventKind::Offer,
        4,
        Some("Verbal offer"),
        Some("Written offer promised this week. Answer needed within ten days."),
    )
    .await?;

    let initech = create!(JobApplication {
        category_id: local.id,
        company_name: "Initech",
        position: "PHP Developer",
        status: Status::Rejected,
        location: "Porto, Portugal",
        work_mode: WorkMode::Hybrid,
        applied_on: days_ago(60),
    })
    .await?;

    happened(&initech, EventKind::Screening, 52, None, None).await?;
    happened(
        &initech,
        EventKind::Rejection,
        45,
        None,
        Some("They wanted someone with more front-end experience."),
    )
    .await?;

    for (company, position, status, mode, category, applied) in [
        (
            "Hooli",
            "Software Engineer, Infrastructure",
            Status::Applied,
            WorkMode::Remote,
            &remote,
            3,
        ),
        (
            "Umbrella Health",
            "Backend Engineer",
            Status::Applied,
            WorkMode::Remote,
            &remote,
            6,
        ),
        (
            "Stark Logistics",
            "Senior Software Engineer",
            Status::Screening,
            WorkMode::Hybrid,
            &local,
            9,
        ),
        (
            "Wayne Analytics",
            "Data Platform Engineer",
            Status::Assessment,
            WorkMode::Remote,
            &remote,
            13,
        ),
        (
            "Soylent Foods",
            "Full-Stack Developer",
            Status::NoResponse,
            WorkMode::Onsite,
            &local,
            75,
        ),
        (
            "Wonka Labs",
            "Laravel Developer",
            Status::NoResponse,
            WorkMode::Remote,
            &remote,
            90,
        ),
        (
            "Tyrell Systems",
            "Senior PHP Engineer",
            Status::Withdrawn,
            WorkMode::Hybrid,
            &local,
            50,
        ),
        (
            "Cyberdyne",
            "Platform Engineer",
            Status::Rejected,
            WorkMode::Remote,
            &remote,
            33,
        ),
    ] {
        create!(JobApplication {
            category_id: category.id,
            company_name: company,
            position,
            status,
            work_mode: mode,
            applied_on: days_ago(applied),
        })
        .await?;
    }

    create!(JobApplication {
        category_id: local.id,
        company_name: "Oscorp",
        position: "Engineering Manager",
        status: Status::Saved,
        location: "Lisbon, Portugal",
        work_mode: WorkMode::Hybrid,
        notes: "Closes at the end of the month. Tailor the CV first.",
    })
    .await?;

    Ok(())
}

fn days_ago(days: i64) -> Date {
    laravel::time::today().minus(days.days())
}

async fn happened(
    application: &JobApplication,
    kind: EventKind,
    days: i64,
    title: Option<&str>,
    body: Option<&str>,
) -> laravel::Result<()> {
    create!(TimelineEvent {
        job_application_id: application.id,
        kind,
        title: title.map(str::to_owned),
        body: body.map(str::to_owned),
        happened_on: days_ago(days),
    })
    .await?;

    Ok(())
}
