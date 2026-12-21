use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions;
use crate::models::TimelineEvent;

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
    let insights = actions::insights::summarise().await?;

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
