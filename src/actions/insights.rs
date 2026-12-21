use job_tracker_core::insights::{self, CategoryName, Fact, Insights};
use laravel::db;
use laravel::time::civil::Date;

use crate::models::{Category, EventKind, Status, WorkMode};
use crate::support::day;

#[derive(db::FromRow)]
struct Row {
    id: i64,
    status: Status,
    category_id: Option<i64>,
    work_mode: Option<WorkMode>,
    source: Option<String>,
    applied_on: Option<Date>,
}

/// The numbers behind the insights page, for every application in the tracker.
pub async fn summarise() -> laravel::Result<Insights> {
    let rows: Vec<Row> = db::table("job_applications")
        .select(["id", "status", "category_id", "work_mode", "source", "applied_on"])
        .get()
        .await?;

    let facts: Vec<Fact> = rows
        .into_iter()
        .map(|row| Fact {
            id: row.id,
            status: row.status,
            category_id: row.category_id,
            work_mode: row.work_mode,
            source: row.source,
            applied_on: row.applied_on.and_then(day),
        })
        .collect();

    let events: Vec<(i64, EventKind)> = db::table("timeline_events")
        .select(["job_application_id", "kind"])
        .get()
        .await?;

    let categories: Vec<CategoryName> = Category::ordered()
        .await?
        .into_iter()
        .map(|category| CategoryName {
            id: category.id,
            name: category.name,
            color: category.color,
        })
        .collect();

    Ok(insights::compute(&facts, &events, &categories))
}
