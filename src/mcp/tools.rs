//! What an assistant can do with the tracker.

use laravel::model::create;
use laravel::time::civil::Date;
use serde_json::{Map, Value, json};

use crate::actions;
use crate::actions::applications::NewEvent;
use crate::models::{Category, EventKind, JobApplication, Status, TimelineEvent, WorkMode};

const NAMES: [&str; 7] = [
    "search_applications",
    "get_application",
    "add_application",
    "update_application",
    "add_timeline_event",
    "list_categories",
    "get_insights",
];

const LONG_TEXT: usize = 200_000;

/// A message for the assistant about why a tool call could not be carried out.
type Outcome = Result<Value, String>;

pub fn exists(name: &str) -> bool {
    NAMES.contains(&name)
}

pub async fn call(name: &str, arguments: &Value) -> Outcome {
    let Some(arguments) = arguments.as_object() else {
        return Err("The arguments must be an object.".to_owned());
    };
    let args = Args(arguments);

    match name {
        "search_applications" => search(&args).await,
        "get_application" => get(&args).await,
        "add_application" => add(&args).await,
        "update_application" => update(&args).await,
        "add_timeline_event" => add_event(&args).await,
        "list_categories" => categories().await,
        "get_insights" => insights().await,
        _ => Err(format!("There is no tool called `{name}`.")),
    }
}

pub fn definitions() -> Value {
    let statuses: Vec<&str> = Status::ALL.iter().map(|status| status.key()).collect();
    let work_modes: Vec<&str> = WorkMode::ALL.iter().map(|mode| mode.key()).collect();
    let kinds: Vec<&str> = EventKind::ALL
        .iter()
        .filter(|kind| **kind != EventKind::StatusChange)
        .map(|kind| kind.key())
        .collect();
    let status_filters: Vec<&str> = ["active", "closed"]
        .into_iter()
        .chain(statuses.iter().copied())
        .collect();

    let fields = json!({
        "company_name": { "type": "string", "description": "The company applied to." },
        "position": { "type": "string", "description": "The job title. Several positions at one company may go on separate lines." },
        "status": { "type": "string", "enum": statuses, "description": "Where the application stands. Defaults to `applied` when adding." },
        "category": { "type": "string", "description": "The name of the category to file it under. Created if it does not exist. Use list_categories to see the existing ones." },
        "applied_on": { "type": "string", "description": "The date applied, as YYYY-MM-DD. When adding, defaults to today unless the status is `saved`." },
        "follow_up_on": { "type": "string", "description": "A date to be reminded to follow up, as YYYY-MM-DD." },
        "location": { "type": "string", "description": "Where the company or the role is based." },
        "work_mode": { "type": "string", "enum": work_modes },
        "salary": { "type": "string", "description": "The advertised range, or what was asked for, in free text." },
        "visa_sponsorship": { "type": "string", "description": "Whether the company sponsors visas, in free text." },
        "job_url": { "type": "string", "description": "A link to the job posting." },
        "company_website": { "type": "string" },
        "source": { "type": "string", "description": "Where the job was found: a site, a link, or a person." },
        "notes": { "type": "string", "description": "Free-form notes, such as application questions and the answers given." },
        "cover_letter": { "type": "string", "description": "The cover letter that was sent." },
        "job_description": { "type": "string", "description": "The full text of the job posting, kept because postings disappear." },
        "starred": { "type": "boolean" },
    });

    let mut update_fields = fields.clone();
    update_fields["id"] = json!({ "type": "integer", "description": "The application to change." });

    json!([
        {
            "name": "search_applications",
            "title": "Search applications",
            "description": "Find job applications. With no arguments, lists the most recent ones. The search looks through companies, positions, notes, cover letters, job postings and timeline entries; every word must appear somewhere.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Words to look for, such as a company name." },
                    "status": { "type": "string", "enum": status_filters, "description": "`active` is everything still in play; `closed` is accepted, rejected, withdrawn or no response." },
                    "category": { "type": "string", "description": "Only applications in the category with this name." },
                    "work_mode": { "type": "string", "enum": work_modes },
                    "starred": { "type": "boolean", "description": "Only starred applications." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "description": "How many to return. Defaults to 20." },
                },
            },
            "annotations": { "readOnlyHint": true },
        },
        {
            "name": "get_application",
            "title": "Get an application",
            "description": "Everything about one application: all its fields, its notes, cover letter and job posting, and its timeline.",
            "inputSchema": {
                "type": "object",
                "properties": { "id": { "type": "integer" } },
                "required": ["id"],
            },
            "annotations": { "readOnlyHint": true },
        },
        {
            "name": "add_application",
            "title": "Add an application",
            "description": "Record a new job application. Search first, so an application that is already tracked is updated instead of added twice.",
            "inputSchema": { "type": "object", "properties": fields, "required": ["company_name", "position"] },
            "annotations": { "readOnlyHint": false, "destructiveHint": false },
        },
        {
            "name": "update_application",
            "title": "Update an application",
            "description": "Change fields of an application. Only the fields given are changed; an empty string clears an optional field. A status change is noted on the timeline. To record an interview, assignment, offer or rejection, use add_timeline_event instead: it moves the status by itself.",
            "inputSchema": { "type": "object", "properties": update_fields, "required": ["id"] },
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true },
        },
        {
            "name": "add_timeline_event",
            "title": "Add a timeline event",
            "description": "Record something that happened to an application: a recruiter getting in touch, a screening call, an assignment, an interview, an offer, a rejection, a follow-up, or a note. Put what was discussed in `details`. An event moves the application forward when it implies it: an interview makes it `interviewing`, a rejection makes it `rejected`. A future date records something scheduled.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "application_id": { "type": "integer" },
                    "kind": { "type": "string", "enum": kinds },
                    "title": { "type": "string", "description": "A short label, such as `Final round with the CTO`. Optional." },
                    "details": { "type": "string", "description": "What happened or was discussed." },
                    "date": { "type": "string", "description": "When it happened or is scheduled, as YYYY-MM-DD. Defaults to today." },
                },
                "required": ["application_id", "kind"],
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": false },
        },
        {
            "name": "list_categories",
            "title": "List categories",
            "description": "The categories applications are filed under, with how many applications each holds.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": { "readOnlyHint": true },
        },
        {
            "name": "get_insights",
            "title": "Get insights",
            "description": "How the job search is going: totals, response and interview rates, the funnel, and a breakdown by status, month, category, work mode and source.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": { "readOnlyHint": true },
        },
    ])
}

async fn search(args: &Args<'_>) -> Outcome {
    let query = args.text("query", 200)?;
    let limit = u64::try_from(args.integer("limit")?.unwrap_or(20).clamp(1, 100)).unwrap_or(20);
    let work_mode = args.choice("work_mode", WorkMode::from_key, &WorkMode::ALL.map(WorkMode::key))?;

    let statuses = match args.text("status", 20)?.as_deref() {
        None => None,
        Some("active") => Some(Status::ACTIVE.to_vec()),
        Some("closed") => Some(Status::CLOSED.to_vec()),
        Some(key) => Some(vec![
            Status::from_key(key).ok_or_else(|| unknown("status", key, &Status::ALL.map(Status::key)))?,
        ]),
    };

    let category = match args.text("category", 80)? {
        Some(name) => Some(category_named(&name).await?.id),
        None => None,
    };

    let found = JobApplication::query()
        .filter(query.as_deref().map(JobApplication::matching))
        .filter(statuses.map(|statuses| JobApplication::status.is_in(statuses)))
        .filter(JobApplication::category_id.eq_if_some(category))
        .filter(JobApplication::work_mode.eq_if_some(work_mode))
        .when(args.flag("starred") == Some(true), |query| {
            query.filter(JobApplication::starred.eq(true))
        });

    let total = found.count().await.map_err(internal)?;

    let applications = found
        .with(JobApplication::category)
        .with_count_where(JobApplication::timeline_events, JobApplication::interviews())
        .order_by(JobApplication::applied_on.desc())
        .order_by(JobApplication::id.desc())
        .limit(limit)
        .get()
        .await
        .map_err(internal)?;

    let applications: Vec<Value> = applications
        .iter()
        .map(|application| {
            json!({
                "id": application.id,
                "company_name": application.company_name,
                "position": application.position,
                "status": application.status,
                "category": application.category.as_ref().map(|category| &category.name),
                "applied_on": application.applied_on,
                "follow_up_on": application.follow_up_on,
                "location": application.location,
                "work_mode": application.work_mode,
                "salary": application.salary,
                "starred": application.starred,
                "interviews": application.timeline_events.count(),
                "url": url(application.id),
            })
        })
        .collect();

    Ok(json!({ "total": total, "returned": applications.len(), "applications": applications }))
}

async fn get(args: &Args<'_>) -> Outcome {
    let application = find(args, "id").await?;

    describe(application).await
}

async fn add(args: &Args<'_>) -> Outcome {
    let company_name = args.required("company_name", 255)?;
    let position = args.required("position", 2000)?;
    let status = args
        .choice("status", Status::from_key, &Status::ALL.map(Status::key))?
        .unwrap_or(Status::Applied);
    let work_mode = args.choice("work_mode", WorkMode::from_key, &WorkMode::ALL.map(WorkMode::key))?;

    let applied_on = match args.date("applied_on")? {
        Some(date) => Some(date),
        None if status == Status::Saved => None,
        None => Some(laravel::time::today()),
    };

    let category_id = match args.text("category", 80)? {
        Some(name) => Some(Category::named(&name).await.map_err(internal)?.id),
        None => None,
    };

    let application = create!(JobApplication {
        category_id,
        company_name,
        position,
        status,
        starred: args.flag("starred").unwrap_or(false),
        applied_on,
        follow_up_on: args.date("follow_up_on")?,
        location: args.text("location", 1000)?,
        work_mode,
        visa_sponsorship: args.text("visa_sponsorship", 1000)?,
        salary: args.text("salary", 2000)?,
        job_url: args.text("job_url", 4000)?,
        company_website: args.text("company_website", 2000)?,
        source: args.text("source", 4000)?,
        notes: args.text("notes", LONG_TEXT)?,
        cover_letter: args.text("cover_letter", LONG_TEXT)?,
        job_description: args.text("job_description", LONG_TEXT)?,
    })
    .await
    .map_err(internal)?;

    describe(application).await
}

async fn update(args: &Args<'_>) -> Outcome {
    let mut application = find(args, "id").await?;

    // Read and check every argument before changing anything...
    let company_name = args
        .has("company_name")
        .then(|| args.required("company_name", 255))
        .transpose()?;
    let position = args
        .has("position")
        .then(|| args.required("position", 2000))
        .transpose()?;
    let status = args.choice("status", Status::from_key, &Status::ALL.map(Status::key))?;
    let work_mode = args.choice("work_mode", WorkMode::from_key, &WorkMode::ALL.map(WorkMode::key))?;
    let applied_on = args.date("applied_on")?;
    let follow_up_on = args.date("follow_up_on")?;
    let location = args.text("location", 1000)?;
    let visa_sponsorship = args.text("visa_sponsorship", 1000)?;
    let salary = args.text("salary", 2000)?;
    let job_url = args.text("job_url", 4000)?;
    let company_website = args.text("company_website", 2000)?;
    let source = args.text("source", 4000)?;
    let notes = args.text("notes", LONG_TEXT)?;
    let cover_letter = args.text("cover_letter", LONG_TEXT)?;
    let job_description = args.text("job_description", LONG_TEXT)?;

    let category_id = match args.text("category", 80)? {
        Some(name) => Some(Category::named(&name).await.map_err(internal)?.id),
        None => None,
    };

    let mut change = application.update();

    if let Some(company_name) = company_name {
        change = change.company_name(company_name);
    }

    if let Some(position) = position {
        change = change.position(position);
    }

    if let Some(starred) = args.flag("starred") {
        change = change.starred(starred);
    }

    if args.has("category") {
        change = change.category_id(category_id);
    }

    if args.has("applied_on") {
        change = change.applied_on(applied_on);
    }

    if args.has("follow_up_on") {
        change = change.follow_up_on(follow_up_on);
    }

    if args.has("location") {
        change = change.location(location);
    }

    if args.has("work_mode") {
        change = change.work_mode(work_mode);
    }

    if args.has("visa_sponsorship") {
        change = change.visa_sponsorship(visa_sponsorship);
    }

    if args.has("salary") {
        change = change.salary(salary);
    }

    if args.has("job_url") {
        change = change.job_url(job_url);
    }

    if args.has("company_website") {
        change = change.company_website(company_website);
    }

    if args.has("source") {
        change = change.source(source);
    }

    if args.has("notes") {
        change = change.notes(notes);
    }

    if args.has("cover_letter") {
        change = change.cover_letter(cover_letter);
    }

    if args.has("job_description") {
        change = change.job_description(job_description);
    }

    change.await.map_err(internal)?;

    if let Some(status) = status {
        application = actions::applications::change_status(application, status)
            .await
            .map_err(internal)?;
    }

    describe(application).await
}

async fn add_event(args: &Args<'_>) -> Outcome {
    let application = find(args, "application_id").await?;
    let kinds: Vec<&str> = EventKind::ALL
        .iter()
        .filter(|kind| **kind != EventKind::StatusChange)
        .map(|kind| kind.key())
        .collect();

    let kind = args
        .choice(
            "kind",
            |key| EventKind::from_key(key).filter(|kind| *kind != EventKind::StatusChange),
            &kinds,
        )?
        .ok_or("Say what kind of event this is with `kind`.")?;

    let id = application.id;
    let before = application.status;

    let event = actions::applications::record_event(
        application,
        NewEvent {
            kind,
            title: args.text("title", 255)?,
            body: args.text("details", LONG_TEXT)?,
            happened_on: Some(args.date("date")?.unwrap_or_else(laravel::time::today)),
        },
    )
    .await
    .map_err(internal)?;

    let application = JobApplication::find_or_fail(id).await.map_err(internal)?;

    Ok(json!({
        "event": entry(&event),
        "application": {
            "id": application.id,
            "company_name": application.company_name,
            "status": application.status,
            "status_changed": application.status != before,
            "url": url(application.id),
        },
    }))
}

async fn categories() -> Outcome {
    let categories: Vec<Value> = Category::ordered()
        .await
        .map_err(internal)?
        .iter()
        .map(|category| {
            json!({
                "name": category.name,
                "description": category.description,
                "applications": category.job_applications.count(),
            })
        })
        .collect();

    Ok(json!({ "categories": categories }))
}

async fn insights() -> Outcome {
    let insights = actions::insights::summarise().await.map_err(internal)?;

    Ok(json!(insights))
}

/// One application with its category and timeline, as the assistant sees it.
async fn describe(mut application: JobApplication) -> Outcome {
    application
        .load((JobApplication::category, JobApplication::timeline_events))
        .await
        .map_err(internal)?;

    let mut timeline: Vec<&TimelineEvent> = application.timeline_events.iter().collect();
    timeline.sort_by_key(|event| (event.happened_on, event.id));

    let timeline: Vec<Value> = timeline.into_iter().map(entry).collect();

    Ok(json!({
        "id": application.id,
        "url": url(application.id),
        "company_name": application.company_name,
        "position": application.position,
        "status": application.status,
        "category": application.category.as_ref().map(|category| &category.name),
        "starred": application.starred,
        "applied_on": application.applied_on,
        "follow_up_on": application.follow_up_on,
        "location": application.location,
        "work_mode": application.work_mode,
        "salary": application.salary,
        "visa_sponsorship": application.visa_sponsorship,
        "job_url": application.job_url,
        "company_website": application.company_website,
        "source": application.source,
        "notes": application.notes,
        "cover_letter": application.cover_letter,
        "job_description": application.job_description,
        "timeline": timeline,
    }))
}

/// A timeline entry, as the assistant sees it.
fn entry(event: &TimelineEvent) -> Value {
    json!({
        "id": event.id,
        "kind": event.kind,
        "title": event.title,
        "details": event.body,
        "date": event.happened_on,
    })
}

async fn find(args: &Args<'_>, key: &str) -> Result<JobApplication, String> {
    let id = args
        .integer(key)?
        .ok_or_else(|| format!("Give the application's id as `{key}`."))?;

    JobApplication::find(id)
        .await
        .map_err(internal)?
        .ok_or_else(|| format!("There is no application with the id {id}. Use search_applications to find it."))
}

async fn category_named(name: &str) -> Result<Category, String> {
    let categories = Category::ordered().await.map_err(internal)?;
    let names: Vec<String> = categories.iter().map(|category| category.name.clone()).collect();

    categories
        .into_iter()
        .find(|category| category.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| {
            format!(
                "There is no category called `{name}`. The categories are: {}.",
                names.join(", ")
            )
        })
}

/// Where the application can be opened in the tracker.
fn url(id: i64) -> String {
    format!("{}/applications/{id}", laravel::config().app.url.trim_end_matches('/'))
}

fn unknown(key: &str, value: &str, options: &[&str]) -> String {
    format!("`{value}` is not a valid {key}. Use one of: {}.", options.join(", "))
}

fn internal(error: laravel::Error) -> String {
    tracing::error!(%error, "an MCP tool failed");

    "The tracker could not complete this. Its log has the details.".to_owned()
}

/// The arguments of a tool call, read leniently: text is trimmed and an empty string means "nothing".
struct Args<'a>(&'a Map<String, Value>);

impl Args<'_> {
    fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    fn text(&self, key: &str, max: usize) -> Result<Option<String>, String> {
        let text = match self.0.get(key) {
            None | Some(Value::Null) => return Ok(None),
            Some(Value::String(text)) => text.trim().to_owned(),
            Some(Value::Number(number)) => number.to_string(),
            Some(_) => return Err(format!("`{key}` must be text.")),
        };

        if text.chars().count() > max {
            return Err(format!("`{key}` must not be longer than {max} characters."));
        }

        Ok((!text.is_empty()).then_some(text))
    }

    fn required(&self, key: &str, max: usize) -> Result<String, String> {
        self.text(key, max)?
            .ok_or_else(|| format!("`{key}` is required and cannot be empty."))
    }

    fn integer(&self, key: &str) -> Result<Option<i64>, String> {
        match self.0.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Number(number)) => number
                .as_i64()
                .map(Some)
                .ok_or_else(|| format!("`{key}` must be a whole number.")),
            Some(Value::String(text)) => text
                .trim()
                .parse()
                .map(Some)
                .map_err(|_| format!("`{key}` must be a whole number.")),
            Some(_) => Err(format!("`{key}` must be a whole number.")),
        }
    }

    fn date(&self, key: &str) -> Result<Option<Date>, String> {
        match self.text(key, 40)? {
            Some(text) => text
                .parse()
                .map(Some)
                .map_err(|_| format!("`{key}` must be a date written as YYYY-MM-DD, such as 2026-03-04.")),
            None => Ok(None),
        }
    }

    fn flag(&self, key: &str) -> Option<bool> {
        self.0.get(key).and_then(Value::as_bool)
    }

    fn choice<T>(&self, key: &str, parse: impl Fn(&str) -> Option<T>, options: &[&str]) -> Result<Option<T>, String> {
        match self.text(key, 40)? {
            Some(text) => parse(&text).map(Some).ok_or_else(|| unknown(key, &text, options)),
            None => Ok(None),
        }
    }
}
