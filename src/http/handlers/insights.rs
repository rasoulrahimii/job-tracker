use job_tracker_core::insights::{self, CategoryName, Fact};
use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{Category, EventKind, Status, TimelineEvent, WorkMode};
use crate::support::day;

#[derive(db::FromRow)]
struct Row {
    id: i64,
    status: String,
    category_id: Option<i64>,
    work_mode: Option<String>,
    source: Option<String>,
    applied_on: Option<Date>,
}

#[derive(Serialize)]
struct Activity {
    id: i64,
    kind: &'static str,
    title: Option<String>,
    happened_on: Option<Date>,
    application_id: i64,
    company_name: String,
}

pub async fn show() -> laravel::Result<Page> {
    let rows: Vec<Row> = db::table("job_applications")
        .select(["id", "status", "category_id", "work_mode", "source", "applied_on"])
        .get()
        .await?;

    let facts: Vec<Fact> = rows
        .into_iter()
        .filter_map(|row| {
            Some(Fact {
                id: row.id,
                status: Status::from_key(&row.status)?,
                category_id: row.category_id,
                work_mode: row.work_mode.as_deref().and_then(WorkMode::from_key),
                source: row.source,
                applied_on: row.applied_on.and_then(day),
            })
        })
        .collect();

    let events: Vec<(i64, EventKind)> = db::table("timeline_events")
        .select(["job_application_id", "kind"])
        .get::<(i64, String)>()
        .await?
        .into_iter()
        .filter_map(|(application, kind)| Some((application, EventKind::from_key(&kind)?)))
        .collect();

    let categories: Vec<CategoryName> = Category::ordered()
        .await?
        .into_iter()
        .map(|category| CategoryName {
            id: category.id,
            name: category.name,
            color: category.color,
        })
        .collect();

    let insights = insights::compute(&facts, &events, &categories);

    let recent: Vec<Activity> = TimelineEvent::query()
        .filter(TimelineEvent::happened_on.le(laravel::time::today()))
        .with(TimelineEvent::job_application)
        .order_by(TimelineEvent::happened_on.desc())
        .order_by(TimelineEvent::id.desc())
        .limit(10)
        .get()
        .await?
        .into_iter()
        .map(|event| Activity {
            id: event.id,
            kind: event.kind.key(),
            title: event.title.clone(),
            happened_on: event.happened_on,
            application_id: event.job_application_id,
            company_name: event.job_application.company_name.clone(),
        })
        .collect();

    head::merge(Head::new().title("Insights"));

    Ok(inertia::render(
        "Insights",
        props! {
            totals => insights.totals,
            funnel => insights.funnel,
            statuses => insights.statuses,
            months => insights.months,
            categories => insights.categories,
            work_modes => insights.work_modes,
            sources => insights.sources,
            recent,
        },
    ))
}
