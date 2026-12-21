use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::applications::{Filters, Summary};
use crate::models::{JobApplication, Status, TimelineEvent};

/// Closed columns only show their most recent applications; the list page has the rest.
const CLOSED_COLUMN_LIMIT: u64 = 15;

#[derive(Serialize)]
struct Column {
    status: Status,
    total: u64,
    applications: Vec<Summary>,
}

pub async fn show(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let mut columns = Vec::new();

    for status in Status::ALL {
        let query = filters.scope().filter(JobApplication::status.eq(status));
        let total = query.count().await?;

        let applications = query
            .with_count_where(JobApplication::timeline_events, TimelineEvent::is_interview())
            .order_by(JobApplication::applied_on.desc())
            .order_by(JobApplication::id.desc())
            .when(!status.is_active(), |query| query.limit(CLOSED_COLUMN_LIMIT))
            .get()
            .await?
            .into_iter()
            .map(Summary::from)
            .collect();

        columns.push(Column {
            status,
            total,
            applications,
        });
    }

    head::merge(Head::new().title("Board"));

    Ok(inertia::render("Board", props! { columns, filters }))
}
