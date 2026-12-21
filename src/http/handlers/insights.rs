use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

use crate::actions;
use crate::http::handlers::applications::Activity;
use crate::models::TimelineEvent;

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
        .map(Activity::from)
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
