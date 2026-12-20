use std::collections::HashMap;

use laravel::db::Builder;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions;
use crate::models::{Category, EventKind, JobApplication, Status, TimelineEvent, WorkMode};

const PER_PAGE: u64 = 50;

#[laravel::query]
#[derive(Serialize, Clone)]
pub struct Filters {
    #[validate(max_length(200))]
    pub q: Option<String>,
    pub category: Option<i64>,
    #[validate(max_length(20))]
    pub status: Option<String>,
    pub work_mode: Option<WorkMode>,
    pub starred: Option<bool>,
    #[validate(one_of(["newest", "oldest", "company", "updated"]))]
    pub sort: Option<String>,
}

impl Filters {
    /// Every filter except the status, which the page shows as tabs with their own counts.
    pub fn scope(&self) -> Builder<JobApplication> {
        JobApplication::query()
            .filter(self.q.as_deref().map(JobApplication::matching))
            .filter(JobApplication::category_id.eq_if_some(self.category))
            .filter(JobApplication::work_mode.eq_if_some(self.work_mode))
            .when(self.starred == Some(true), |query| {
                query.filter(JobApplication::starred.eq(true))
            })
    }

    fn statuses(&self) -> Option<Vec<Status>> {
        match self.status.as_deref()? {
            "active" => Some(Status::ACTIVE.to_vec()),
            "closed" => Some(Status::CLOSED.to_vec()),
            key => Status::from_key(key).map(|status| vec![status]),
        }
    }

    fn sorted(&self, query: Builder<JobApplication>) -> Builder<JobApplication> {
        let query = match self.sort.as_deref() {
            Some("oldest") => query.order_by(JobApplication::applied_on.asc()),
            Some("company") => query.order_by(JobApplication::company_name.asc()),
            Some("updated") => query.order_by(JobApplication::updated_at.desc()),
            _ => query.order_by(JobApplication::applied_on.desc()),
        };

        query.order_by(JobApplication::id.desc())
    }
}

/// The columns a list or board needs, without the long texts.
#[derive(Serialize)]
pub struct Summary {
    pub id: i64,
    pub category_id: Option<i64>,
    pub company_name: String,
    pub position: String,
    pub status: Status,
    pub starred: bool,
    pub location: Option<String>,
    pub work_mode: Option<WorkMode>,
    pub salary: Option<String>,
    pub job_url: Option<String>,
    pub applied_on: Option<Date>,
    pub follow_up_on: Option<Date>,
    pub interviews: u64,
}

impl From<JobApplication> for Summary {
    fn from(application: JobApplication) -> Self {
        Self {
            interviews: application.timeline_events.count(),
            id: application.id,
            category_id: application.category_id,
            company_name: application.company_name,
            position: application.position,
            status: application.status,
            starred: application.starred,
            location: application.location,
            work_mode: application.work_mode,
            salary: application.salary,
            job_url: application.job_url,
            applied_on: application.applied_on,
            follow_up_on: application.follow_up_on,
        }
    }
}

#[laravel::input(fills = JobApplication)]
#[validate(anyone)]
pub struct SaveApplication {
    #[validate(required, max_length(255))]
    pub company_name: String,
    #[validate(required, max_length(2000))]
    pub position: String,
    pub status: Status,
    #[validate(exists(Category::id))]
    pub category_id: Option<i64>,
    pub applied_on: Option<Date>,
    pub follow_up_on: Option<Date>,
    #[validate(max_length(1000))]
    pub location: Option<String>,
    pub work_mode: Option<WorkMode>,
    #[validate(max_length(1000))]
    pub visa_sponsorship: Option<String>,
    #[validate(max_length(2000))]
    pub salary: Option<String>,
    #[validate(max_length(4000))]
    pub job_url: Option<String>,
    #[validate(max_length(2000))]
    pub company_website: Option<String>,
    #[validate(max_length(4000))]
    pub source: Option<String>,
    #[validate(max_length(200000))]
    pub notes: Option<String>,
    #[validate(max_length(200000))]
    pub cover_letter: Option<String>,
    #[validate(max_length(200000))]
    pub job_description: Option<String>,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let scope = filters.scope();

    let mut counts: HashMap<&'static str, usize> = HashMap::new();

    for status in scope.pluck(JobApplication::status).await? {
        *counts.entry(status.key()).or_default() += 1;
        *counts
            .entry(if status.is_active() { "active" } else { "closed" })
            .or_default() += 1;
        *counts.entry("all").or_default() += 1;
    }

    let query = scope
        .filter(
            filters
                .statuses()
                .map(|statuses| JobApplication::status.is_in(statuses)),
        )
        .with_count_where(JobApplication::timeline_events, JobApplication::interviews());

    let applications = filters
        .sorted(query)
        .paginate(PER_PAGE)
        .await?
        .appends(&filters)
        .map(Summary::from);

    let today = laravel::time::today();

    let follow_ups: Vec<Summary> = JobApplication::query()
        .filter(JobApplication::is_active() & JobApplication::follow_up_on.le(today))
        .with_count_where(JobApplication::timeline_events, JobApplication::interviews())
        .order_by(JobApplication::follow_up_on.asc())
        .limit(6)
        .get()
        .await?
        .into_iter()
        .map(Summary::from)
        .collect();

    let upcoming = TimelineEvent::query()
        .filter(TimelineEvent::happened_on.ge(today) & TimelineEvent::kind.is_in(EventKind::SCHEDULABLE))
        .with(TimelineEvent::job_application)
        .order_by(TimelineEvent::happened_on.asc())
        .limit(6)
        .get()
        .await?
        .into_iter()
        .map(|event| Upcoming {
            id: event.id,
            kind: event.kind.key(),
            title: event.title.clone(),
            happened_on: event.happened_on,
            application_id: event.job_application_id,
            company_name: event.job_application.company_name.clone(),
        })
        .collect::<Vec<_>>();

    head::merge(Head::new().title("Applications"));

    Ok(inertia::render(
        "Applications/Index",
        props! { applications, filters, counts, follow_ups, upcoming },
    ))
}

#[derive(Serialize)]
struct Upcoming {
    id: i64,
    kind: &'static str,
    title: Option<String>,
    happened_on: Option<Date>,
    application_id: i64,
    company_name: String,
}

#[laravel::query]
pub struct CreateDefaults {
    category: Option<i64>,
    status: Option<Status>,
}

pub async fn create(Query(query): Query<CreateDefaults>) -> laravel::Result<Page> {
    let categories = Category::ordered().await?;
    let defaults = serde_json::json!({
        "category_id": query.category,
        "status": query.status.unwrap_or(Status::Applied),
        "applied_on": laravel::time::today(),
    });

    head::merge(Head::new().title("New application"));

    Ok(inertia::render("Applications/Create", props! { categories, defaults }))
}

pub async fn store(Valid(input): Valid<SaveApplication>) -> laravel::Result<Redirect> {
    let application = create!(JobApplication { ..input }).await?;

    inertia::flash("toast", format!("{} added", application.company_name))?;

    Ok(redirect!(show, &application))
}

pub async fn show(mut job_application: JobApplication) -> laravel::Result<Page> {
    job_application
        .load((JobApplication::category, JobApplication::timeline_events))
        .await?;

    let application = job_application;
    let categories = Category::ordered().await?;

    head::merge(Head::new().title(&application.company_name));

    Ok(inertia::render("Applications/Show", props! { application, categories }))
}

pub async fn edit(job_application: JobApplication) -> laravel::Result<Page> {
    let application = job_application;
    let categories = Category::ordered().await?;

    head::merge(Head::new().title(format!("Edit {}", application.company_name)));

    Ok(inertia::render("Applications/Edit", props! { application, categories }))
}

pub async fn update(
    mut job_application: JobApplication,
    Valid(input): Valid<SaveApplication>,
) -> laravel::Result<Redirect> {
    let previous = job_application.status;

    update!(job_application { ..input }).await?;

    if previous != job_application.status {
        actions::applications::log_status_change(&job_application, previous).await?;
    }

    inertia::flash("toast", "Changes saved")?;

    Ok(redirect!(show, &job_application))
}

pub async fn destroy(job_application: JobApplication) -> laravel::Result<Redirect> {
    let company = job_application.company_name.clone();

    job_application.delete().await?;

    inertia::flash("toast", format!("{company} deleted"))?;

    Ok(redirect!(index))
}
