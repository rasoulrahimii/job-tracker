//! The tracker's backend, for the browser. It answers the same requests the server does, with the same pages
//! and props, from the in-memory store instead of a database.

use std::collections::{BTreeMap, HashMap};

use job_tracker_core::attachments::{self, MAX_BROWSER_BYTES, MAX_BYTES};
use job_tracker_core::import::{self, Draft, Reading, Summary};
use job_tracker_core::insights::{self, CategoryName, Fact};
use job_tracker_core::spreadsheet::{self, Table};
use job_tracker_core::{AttachmentKind, Day, EventKind, Status, WorkMode, demo, export};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::input::{Errors, Input, Url};
use crate::model::{Application, Attachment, COLORS, Category, TimelineEvent};
use crate::store::{Changes, Counters, Data, Store};

const PER_PAGE: usize = 50;
const CLOSED_COLUMN_LIMIT: usize = 15;
const LONG_TEXT: usize = 200_000;
const BACKUP_FORMAT: &str = "job-tracker";

#[derive(Debug, Deserialize)]
pub struct Request {
    pub method: String,
    pub url: String,
    #[serde(default)]
    pub data: Value,
    /// The visitor's local date; the backend has no clock of its own.
    pub today: Day,
    /// The current time as text, for `created_at` and `updated_at`.
    pub now: String,
}

#[derive(Debug, Serialize)]
pub struct Response {
    #[serde(flatten)]
    pub outcome: Outcome,
    /// A one-off message to show, such as "Changes saved".
    pub toast: Option<String>,
    pub changes: Changes,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Outcome {
    Page {
        component: &'static str,
        title: String,
        url: String,
        props: Value,
    },
    /// Go to `to`, or back to the page the request came from when there is none.
    Redirect {
        to: Option<String>,
    },
    Invalid {
        errors: Errors,
    },
    Download {
        filename: String,
        mime: &'static str,
        content: String,
    },
    /// Hand over the file the browser keeps for attachment `id`.
    File {
        id: i64,
        filename: String,
        mime: &'static str,
        /// Show the file in a tab rather than save it.
        open: bool,
    },
    NotFound,
}

struct Context<'a> {
    url: Url,
    data: &'a Value,
    today: Day,
    now: &'a str,
}

/// What a timeline entry form sends.
struct EventFields {
    kind: EventKind,
    title: Option<String>,
    body: Option<String>,
    happened_on: Option<Day>,
}

struct Pending {
    name: String,
    table: Table,
}

#[derive(Serialize, Deserialize)]
struct Backup {
    app: String,
    version: u32,
    #[serde(default)]
    exported_on: Option<Day>,
    #[serde(flatten)]
    data: Data,
}

#[derive(Default)]
pub struct App {
    store: Store,
    pending: Option<Pending>,
    toast: Option<String>,
}

impl App {
    pub fn load(data: Data, counters: Counters) -> Self {
        Self {
            store: Store::load(data, counters),
            pending: None,
            toast: None,
        }
    }

    pub fn data(&self) -> &Data {
        &self.store.data
    }

    /// The category with this name, created if there is none yet.
    pub fn category_named(&mut self, name: &str, now: &str) -> i64 {
        self.store.category_named(name, now)
    }

    pub fn handle(&mut self, request: &Request) -> Response {
        let context = Context {
            url: Url::parse(&request.url),
            data: &request.data,
            today: request.today,
            now: &request.now,
        };
        let segments = context.url.segments();
        let id = |segment: &str| segment.parse::<i64>().ok();

        let outcome = match (request.method.as_str(), segments.as_slice()) {
            ("GET", []) => Some(self.index(&context)),
            ("GET", ["applications", "create"]) => Some(self.create(&context)),
            ("POST", ["applications"]) => Some(self.store_application(&context)),
            ("POST", ["applications", "bulk"]) => Some(self.bulk(&context)),
            ("GET", ["applications", application]) => id(application).and_then(|id| self.show(&context, id)),
            ("GET", ["applications", application, "edit"]) => id(application).and_then(|id| self.edit(&context, id)),
            ("PUT", ["applications", application]) => id(application).and_then(|id| self.update(&context, id)),
            ("DELETE", ["applications", application]) => id(application).and_then(|id| self.destroy(id)),
            ("PUT", ["applications", application, "status"]) => {
                id(application).and_then(|id| self.status(&context, id))
            }
            ("PATCH", ["applications", application, "details"]) => {
                id(application).and_then(|id| self.details(&context, id))
            }
            ("POST", ["applications", application, "events"]) => {
                id(application).and_then(|id| self.store_event(&context, id))
            }
            ("PUT", ["events", event]) => id(event).and_then(|id| self.update_event(&context, id)),
            ("DELETE", ["events", event]) => id(event).and_then(|id| self.destroy_event(id)),
            ("POST", ["applications", application, "attachments"]) => {
                id(application).and_then(|id| self.attach(&context, id))
            }
            ("GET", ["attachments", attachment]) => id(attachment).and_then(|id| self.open_attachment(&context, id)),
            ("PUT", ["attachments", attachment]) => id(attachment).and_then(|id| self.update_attachment(&context, id)),
            ("DELETE", ["attachments", attachment]) => id(attachment).and_then(|id| self.destroy_attachment(id)),
            ("GET", ["board"]) => Some(self.board(&context)),
            ("GET", ["insights"]) => Some(self.insights(&context)),
            ("GET", ["import"]) => Some(self.import_page(&context)),
            ("POST", ["import"]) => Some(self.run_import(&context)),
            ("POST", ["import", "file"]) => Some(self.upload(&context)),
            ("DELETE", ["import", "file"]) => Some(self.discard_upload()),
            ("GET", ["export"]) => Some(self.export(&context)),
            ("GET", ["settings"]) => Some(self.settings(&context)),
            ("POST", ["categories"]) => Some(self.store_category(&context)),
            ("PUT", ["categories", category]) => id(category).and_then(|id| self.update_category(&context, id)),
            ("DELETE", ["categories", category]) => id(category).and_then(|id| self.destroy_category(id)),
            ("GET", ["backup"]) => Some(self.backup(&context)),
            ("POST", ["backup"]) => Some(self.restore(&context)),
            ("POST", ["demo"]) => Some(self.load_demo(&context)),
            ("DELETE", ["data"]) => Some(self.erase()),
            _ => None,
        };

        Response {
            outcome: outcome.unwrap_or(Outcome::NotFound),
            toast: self.toast.take(),
            changes: self.store.take_changes(),
        }
    }

    fn page(&self, context: &Context<'_>, component: &'static str, title: &str, props: Value) -> Outcome {
        let mut all = Map::new();

        all.insert("name".into(), json!("Job Tracker"));
        all.insert("today".into(), json!(context.today));
        all.insert("auth".into(), json!({ "enabled": false, "username": null }));
        all.insert("storage".into(), json!("browser"));
        all.insert("status".into(), Value::Null);
        all.insert(
            "sidebar".into(),
            json!({ "total": self.store.data.applications.len(), "categories": self.categories() }),
        );

        if let Value::Object(props) = props {
            all.extend(props);
        }

        Outcome::Page {
            component,
            title: title.to_owned(),
            url: context.url.with("_", None),
            props: Value::Object(all),
        }
    }

    fn back(&mut self, toast: impl Into<String>) -> Outcome {
        self.toast = Some(toast.into());

        Outcome::Redirect { to: None }
    }

    fn go(&mut self, to: impl Into<String>, toast: impl Into<String>) -> Outcome {
        self.toast = Some(toast.into());

        Outcome::Redirect { to: Some(to.into()) }
    }

    fn categories(&self) -> Vec<Value> {
        self.store
            .categories()
            .into_iter()
            .map(|category| {
                let count = self
                    .store
                    .data
                    .applications
                    .iter()
                    .filter(|a| a.category_id == Some(category.id))
                    .count();
                let mut value = json!(category);
                value["job_applications_count"] = json!(count);
                value
            })
            .collect()
    }

    /// How many interviews each application has had.
    fn interviews(&self) -> HashMap<i64, usize> {
        let mut interviews = HashMap::new();

        for event in &self.store.data.events {
            if EventKind::INTERVIEWS.contains(&event.kind) {
                *interviews.entry(event.job_application_id).or_default() += 1;
            }
        }

        interviews
    }

    /// The applications that pass every filter except the status.
    fn scope(&self, filters: &Filters) -> Vec<&Application> {
        let words: Vec<String> = filters
            .q
            .as_deref()
            .unwrap_or_default()
            .split_whitespace()
            .take(8)
            .map(str::to_lowercase)
            .collect();

        self.store
            .data
            .applications
            .iter()
            .filter(|application| {
                filters
                    .category
                    .is_none_or(|category| application.category_id == Some(category))
            })
            .filter(|application| filters.work_mode.is_none_or(|mode| application.work_mode == Some(mode)))
            .filter(|application| !filters.starred || application.starred)
            .filter(|application| words.is_empty() || self.mentions(application, &words))
            .collect()
    }

    /// Whether every word appears somewhere in the application: in a field or on its timeline.
    fn mentions(&self, application: &Application, words: &[String]) -> bool {
        let fields = [
            Some(&application.company_name),
            Some(&application.position),
            application.location.as_ref(),
            application.salary.as_ref(),
            application.source.as_ref(),
            application.job_url.as_ref(),
            application.visa_sponsorship.as_ref(),
            application.notes.as_ref(),
            application.cover_letter.as_ref(),
            application.job_description.as_ref(),
        ];

        let mut haystack = String::new();

        for text in fields.into_iter().flatten() {
            haystack.push_str(&text.to_lowercase());
            haystack.push('\n');
        }

        for event in self.store.events_of(application.id) {
            for text in [event.title.as_ref(), event.body.as_ref()].into_iter().flatten() {
                haystack.push_str(&text.to_lowercase());
                haystack.push('\n');
            }
        }

        words.iter().all(|word| haystack.contains(word.as_str()))
    }

    fn index(&self, context: &Context<'_>) -> Outcome {
        let filters = Filters::read(&context.url);
        let interviews = self.interviews();
        let scope = self.scope(&filters);

        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();

        for application in &scope {
            *counts.entry(application.status.key()).or_default() += 1;
            *counts
                .entry(if application.status.is_active() {
                    "active"
                } else {
                    "closed"
                })
                .or_default() += 1;
            *counts.entry("all").or_default() += 1;
        }

        let statuses = filters.statuses();
        let mut rows: Vec<&Application> = scope
            .into_iter()
            .filter(|application| {
                statuses
                    .as_ref()
                    .is_none_or(|statuses| statuses.contains(&application.status))
            })
            .collect();

        filters.sort(&mut rows);

        let total = rows.len();
        let last_page = total.div_ceil(PER_PAGE).max(1);
        let page = context
            .url
            .get("page")
            .and_then(|page| page.parse::<usize>().ok())
            .unwrap_or(1)
            .clamp(1, last_page);
        let start = (page - 1) * PER_PAGE;
        let data: Vec<Value> = rows
            .iter()
            .skip(start)
            .take(PER_PAGE)
            .map(|a| summary(a, &interviews))
            .collect();
        let link = |page: usize| context.url.with("page", (page > 1).then(|| page.to_string()));

        let applications = json!({
            "data": data,
            "current_page": page,
            "last_page": last_page,
            "per_page": PER_PAGE,
            "total": total,
            "from": (total > 0).then_some(start + 1),
            "to": (total > 0).then_some(start + data.len()),
            "prev_page_url": (page > 1).then(|| link(page - 1)),
            "next_page_url": (page < last_page).then(|| link(page + 1)),
        });

        let mut due: Vec<&Application> = self
            .store
            .data
            .applications
            .iter()
            .filter(|a| a.status.is_active() && a.follow_up_on.is_some_and(|day| day <= context.today))
            .collect();

        due.sort_by_key(|application| application.follow_up_on);

        let follow_ups: Vec<Value> = due.into_iter().take(6).map(|a| summary(a, &interviews)).collect();

        let mut scheduled: Vec<&TimelineEvent> = self
            .store
            .data
            .events
            .iter()
            .filter(|e| {
                EventKind::SCHEDULABLE.contains(&e.kind) && e.happened_on.is_some_and(|day| day >= context.today)
            })
            .collect();

        scheduled.sort_by_key(|event| (event.happened_on, event.id));

        let upcoming: Vec<Value> = scheduled
            .into_iter()
            .take(6)
            .filter_map(|event| self.activity(event))
            .collect();

        self.page(
            context,
            "Applications/Index",
            "Applications",
            json!({ "applications": applications, "filters": filters.json(), "counts": counts, "follow_ups": follow_ups, "upcoming": upcoming }),
        )
    }

    fn activity(&self, event: &TimelineEvent) -> Option<Value> {
        let application = self.store.application(event.job_application_id)?;

        Some(json!({
            "id": event.id,
            "kind": event.kind,
            "title": event.title,
            "happened_on": event.happened_on,
            "application_id": application.id,
            "company_name": application.company_name,
        }))
    }

    fn create(&self, context: &Context<'_>) -> Outcome {
        let status = context
            .url
            .get("status")
            .and_then(Status::from_key)
            .unwrap_or(Status::Applied);
        let category = context.url.get("category").and_then(|id| id.parse::<i64>().ok());

        self.page(
            context,
            "Applications/Create",
            "New application",
            json!({
                "categories": self.categories(),
                "defaults": { "category_id": category, "status": status, "applied_on": context.today },
                "known": self.known(),
            }),
        )
    }

    /// Enough of every application for the new-application form to say "you have applied here before".
    fn known(&self) -> Vec<Value> {
        let mut applications: Vec<&Application> = self.store.data.applications.iter().collect();

        applications.sort_by_key(|application| std::cmp::Reverse((application.applied_on, application.id)));

        applications
            .into_iter()
            .map(|application| {
                json!({
                    "id": application.id,
                    "company_name": application.company_name,
                    "position": application.position,
                    "status": application.status,
                    "applied_on": application.applied_on,
                })
            })
            .collect()
    }

    fn read_application(&self, input: &mut Input<'_>) -> Option<Application> {
        let company_name = input.required("company_name", "company name", 255);
        let position = input.required("position", "position", 2000);
        let status = input.choice("status", "status", Status::from_key);
        let category_id = input.id("category_id");

        if status.is_none() {
            input.reject("status", "The status field is required.");
        }

        if category_id.is_some_and(|id| self.store.category(id).is_none()) {
            input.reject("category_id", "The selected category is invalid.");
        }

        let application = Application {
            id: 0,
            category_id,
            company_name,
            position,
            status: status.unwrap_or(Status::Applied),
            starred: false,
            location: input.limited("location", "location", 1000),
            work_mode: input.choice("work_mode", "work mode", WorkMode::from_key),
            visa_sponsorship: input.limited("visa_sponsorship", "visa sponsorship", 1000),
            salary: input.limited("salary", "salary", 2000),
            job_url: input.limited("job_url", "job posting link", 4000),
            company_website: input.limited("company_website", "company website", 2000),
            source: input.limited("source", "source", 4000),
            applied_on: input.day("applied_on", "applied on"),
            follow_up_on: input.day("follow_up_on", "follow up on"),
            notes: input.limited("notes", "notes", LONG_TEXT),
            cover_letter: input.limited("cover_letter", "cover letter", LONG_TEXT),
            job_description: input.limited("job_description", "job posting", LONG_TEXT),
            created_at: String::new(),
            updated_at: String::new(),
        };

        input.is_valid().then_some(application)
    }

    fn store_application(&mut self, context: &Context<'_>) -> Outcome {
        let mut input = Input::new(context.data);

        let Some(mut application) = self.read_application(&mut input) else {
            return Outcome::Invalid { errors: input.errors };
        };

        application.created_at = context.now.to_owned();
        application.updated_at = context.now.to_owned();

        let toast = format!("{} added", application.company_name);
        let id = self.store.add_application(application);

        self.go(format!("/applications/{id}"), toast)
    }

    fn show(&self, context: &Context<'_>, id: i64) -> Option<Outcome> {
        let application = self.store.application(id)?;
        let mut value = json!(application);

        value["category"] = json!(
            application
                .category_id
                .and_then(|category| self.store.category(category))
        );
        value["timeline_events"] = json!(self.store.events_of(id).collect::<Vec<_>>());
        value["attachments"] = json!(self.store.attachments_of(id).collect::<Vec<_>>());

        Some(self.page(
            context,
            "Applications/Show",
            &application.company_name,
            json!({ "application": value, "categories": self.categories() }),
        ))
    }

    fn edit(&self, context: &Context<'_>, id: i64) -> Option<Outcome> {
        let application = self.store.application(id)?;

        Some(self.page(
            context,
            "Applications/Edit",
            &format!("Edit {}", application.company_name),
            json!({ "application": application, "categories": self.categories() }),
        ))
    }

    fn update(&mut self, context: &Context<'_>, id: i64) -> Option<Outcome> {
        let previous = self.store.application(id)?.clone();
        let mut input = Input::new(context.data);

        let Some(changed) = self.read_application(&mut input) else {
            return Some(Outcome::Invalid { errors: input.errors });
        };

        self.store.update_application(id, |application| {
            *application = Application {
                id,
                starred: previous.starred,
                created_at: previous.created_at.clone(),
                updated_at: context.now.to_owned(),
                ..changed
            };
        });

        self.log_status_change(context, id, previous.status);

        Some(self.go(format!("/applications/{id}"), "Changes saved"))
    }

    fn destroy(&mut self, id: i64) -> Option<Outcome> {
        let company = self.store.application(id)?.company_name.clone();

        self.store.delete_application(id);

        Some(self.go("/", format!("{company} deleted")))
    }

    fn set_status(&mut self, context: &Context<'_>, id: i64, status: Status) {
        let Some(previous) = self.store.application(id).map(|application| application.status) else {
            return;
        };

        self.store.update_application(id, |application| {
            application.status = status;
            application.updated_at = context.now.to_owned();
        });

        self.log_status_change(context, id, previous);
    }

    /// Note a status change on the timeline, if the status really changed.
    fn log_status_change(&mut self, context: &Context<'_>, id: i64, previous: Status) {
        let Some(current) = self.store.application(id).map(|application| application.status) else {
            return;
        };

        if current == previous {
            return;
        }

        self.store.add_event(TimelineEvent {
            id: 0,
            job_application_id: id,
            kind: EventKind::StatusChange,
            title: Some(format!("{} → {}", previous.label(), current.label())),
            body: None,
            happened_on: Some(context.today),
            created_at: context.now.to_owned(),
            updated_at: context.now.to_owned(),
        });
    }

    fn status(&mut self, context: &Context<'_>, id: i64) -> Option<Outcome> {
        let company = self.store.application(id)?.company_name.clone();
        let mut input = Input::new(context.data);

        let Some(status) = input.choice("status", "status", Status::from_key) else {
            input.reject("status", "The status field is required.");

            return Some(Outcome::Invalid { errors: input.errors });
        };

        self.set_status(context, id, status);

        Some(self.back(format!("{company} marked as {}", status.label().to_lowercase())))
    }

    fn details(&mut self, context: &Context<'_>, id: i64) -> Option<Outcome> {
        self.store.application(id)?;

        let mut input = Input::new(context.data);
        let category_id = input.id("category_id");
        let follow_up_on = input.day("follow_up_on", "follow up on");
        let notes = input.limited("notes", "notes", LONG_TEXT);
        let cover_letter = input.limited("cover_letter", "cover letter", LONG_TEXT);
        let job_description = input.limited("job_description", "job posting", LONG_TEXT);

        if category_id.is_some_and(|category| self.store.category(category).is_none()) {
            input.reject("category_id", "The selected category is invalid.");
        }

        if !input.is_valid() {
            return Some(Outcome::Invalid { errors: input.errors });
        }

        let starred = input.has("starred").then(|| input.flag("starred"));

        self.store.update_application(id, |application| {
            if let Some(starred) = starred {
                application.starred = starred;
            }

            if input.has("category_id") {
                application.category_id = category_id;
            }

            if input.has("follow_up_on") {
                application.follow_up_on = follow_up_on;
            }

            if input.has("notes") {
                application.notes = notes;
            }

            if input.has("cover_letter") {
                application.cover_letter = cover_letter;
            }

            if input.has("job_description") {
                application.job_description = job_description;
            }

            application.updated_at = context.now.to_owned();
        });

        Some(Outcome::Redirect { to: None })
    }

    fn read_event(input: &mut Input<'_>) -> Option<EventFields> {
        let kind = input.choice("kind", "kind", EventKind::from_key);

        match kind {
            None => input.reject("kind", "The kind field is required."),
            Some(EventKind::StatusChange) => input.reject("kind", "The selected kind is invalid."),
            Some(_) => {}
        }

        let title = input.limited("title", "title", 255);
        let body = input.limited("body", "details", LONG_TEXT);
        let happened_on = input.day("happened_on", "date");

        input.is_valid().then_some(EventFields {
            kind: kind?,
            title,
            body,
            happened_on,
        })
    }

    fn store_event(&mut self, context: &Context<'_>, id: i64) -> Option<Outcome> {
        let status = self.store.application(id)?.status;
        let mut input = Input::new(context.data);

        let Some(EventFields {
            kind,
            title,
            body,
            happened_on,
        }) = Self::read_event(&mut input)
        else {
            return Some(Outcome::Invalid { errors: input.errors });
        };

        self.store.add_event(TimelineEvent {
            id: 0,
            job_application_id: id,
            kind,
            title,
            body,
            happened_on,
            created_at: context.now.to_owned(),
            updated_at: context.now.to_owned(),
        });

        if let Some(next) = status.after(kind) {
            self.store.update_application(id, |application| {
                application.status = next;
                application.updated_at = context.now.to_owned();
            });
        }

        Some(self.back(format!("{} added to the timeline", kind.label())))
    }

    fn update_event(&mut self, context: &Context<'_>, id: i64) -> Option<Outcome> {
        self.store.event(id)?;

        let mut input = Input::new(context.data);

        let Some(EventFields {
            kind,
            title,
            body,
            happened_on,
        }) = Self::read_event(&mut input)
        else {
            return Some(Outcome::Invalid { errors: input.errors });
        };

        self.store.update_event(id, |event| {
            event.kind = kind;
            event.title = title;
            event.body = body;
            event.happened_on = happened_on;
            event.updated_at = context.now.to_owned();
        });

        Some(self.back("Timeline updated"))
    }

    fn destroy_event(&mut self, id: i64) -> Option<Outcome> {
        self.store
            .delete_event(id)
            .then(|| self.back("Removed from the timeline"))
    }

    /// Record a file. The page sends `{ name, size }` and keeps the file itself, under the id reported back.
    fn attach(&mut self, context: &Context<'_>, id: i64) -> Option<Outcome> {
        self.store.application(id)?;

        let refuse = |message: &str| {
            Some(Outcome::Invalid {
                errors: Errors::from([("file".into(), message.to_owned())]),
            })
        };

        let file = context.data.get("file").unwrap_or(&Value::Null);
        let (Some(name), Some(size)) = (file["name"].as_str(), file["size"].as_u64()) else {
            return refuse("Choose a file.");
        };

        if size == 0 {
            return refuse("The file is empty.");
        }

        if size > MAX_BYTES {
            return refuse("The file is larger than 20 MB.");
        }

        let held: u64 = self
            .store
            .data
            .attachments
            .iter()
            .map(|attachment| attachment.size)
            .sum();

        if held + size > MAX_BROWSER_BYTES {
            return refuse(
                "This browser already holds close to 200 MB of files, the most a backup can carry. Remove some first.",
            );
        }

        let mut input = Input::new(context.data);
        let kind = input.choice("kind", "kind", AttachmentKind::from_key);

        if !input.is_valid() {
            return Some(Outcome::Invalid { errors: input.errors });
        }

        let name = attachments::clean_name(name);
        let toast = format!("{name} attached");

        self.store.add_attachment(Attachment {
            id: 0,
            job_application_id: id,
            kind: kind.unwrap_or_else(|| AttachmentKind::guess(&name)),
            name,
            size,
            created_at: context.now.to_owned(),
            updated_at: context.now.to_owned(),
        });

        Some(self.back(toast))
    }

    fn open_attachment(&self, context: &Context<'_>, id: i64) -> Option<Outcome> {
        let attachment = self.store.attachment(id)?;

        Some(Outcome::File {
            id,
            filename: attachment.name.clone(),
            mime: attachments::content_type(&attachment.name),
            open: attachments::is_viewable(&attachment.name) && context.url.get("download") != Some("true"),
        })
    }

    fn update_attachment(&mut self, context: &Context<'_>, id: i64) -> Option<Outcome> {
        self.store.attachment(id)?;

        let mut input = Input::new(context.data);

        let Some(kind) = input.choice("kind", "kind", AttachmentKind::from_key) else {
            input.reject("kind", "The kind field is required.");

            return Some(Outcome::Invalid { errors: input.errors });
        };

        self.store.update_attachment(id, |attachment| {
            attachment.kind = kind;
            attachment.updated_at = context.now.to_owned();
        });

        Some(Outcome::Redirect { to: None })
    }

    fn destroy_attachment(&mut self, id: i64) -> Option<Outcome> {
        let name = self.store.attachment(id)?.name.clone();

        self.store.delete_attachment(id);

        Some(self.back(format!("{name} removed")))
    }

    fn bulk(&mut self, context: &Context<'_>) -> Outcome {
        let input = Input::new(context.data);
        let ids: Vec<i64> = input
            .value("ids")
            .and_then(Value::as_array)
            .map(|ids| ids.iter().filter_map(Value::as_i64).collect())
            .unwrap_or_default();
        let ids: Vec<i64> = ids
            .into_iter()
            .filter(|id| self.store.application(*id).is_some())
            .collect();
        let count = ids.len();

        match input.text("action").as_deref() {
            Some("status") => {
                let Some(status) = input.text("status").as_deref().and_then(Status::from_key) else {
                    return Outcome::Invalid {
                        errors: Errors::from([("status".into(), "The status field is required.".into())]),
                    };
                };

                for id in ids {
                    self.set_status(context, id, status);
                }

                self.back(format!("{count} marked as {}", status.label().to_lowercase()))
            }
            Some("category") => {
                let category = input.id("category_id").filter(|id| self.store.category(*id).is_some());

                for id in ids {
                    self.store.update_application(id, |application| {
                        application.category_id = category;
                        application.updated_at = context.now.to_owned();
                    });
                }

                self.back(format!("{count} moved"))
            }
            Some("delete") => {
                for id in ids {
                    self.store.delete_application(id);
                }

                self.back(format!("{count} deleted"))
            }
            _ => Outcome::Invalid {
                errors: Errors::from([("action".into(), "The selected action is invalid.".into())]),
            },
        }
    }

    fn board(&self, context: &Context<'_>) -> Outcome {
        let filters = Filters::read(&context.url);
        let interviews = self.interviews();
        let scope = self.scope(&filters);

        let columns: Vec<Value> = Status::ALL
            .into_iter()
            .map(|status| {
                let mut rows: Vec<&Application> = scope.iter().copied().filter(|a| a.status == status).collect();
                let total = rows.len();

                rows.sort_by(|a, b| b.applied_on.cmp(&a.applied_on).then(b.id.cmp(&a.id)));

                if !status.is_active() {
                    rows.truncate(CLOSED_COLUMN_LIMIT);
                }

                json!({
                    "status": status,
                    "total": total,
                    "applications": rows.into_iter().map(|a| summary(a, &interviews)).collect::<Vec<_>>(),
                })
            })
            .collect();

        self.page(
            context,
            "Board",
            "Board",
            json!({ "columns": columns, "filters": filters.json() }),
        )
    }

    fn insights(&self, context: &Context<'_>) -> Outcome {
        let facts: Vec<Fact> = self
            .store
            .data
            .applications
            .iter()
            .map(|application| Fact {
                id: application.id,
                status: application.status,
                category_id: application.category_id,
                work_mode: application.work_mode,
                source: application.source.clone(),
                applied_on: application.applied_on,
            })
            .collect();
        let events: Vec<(i64, EventKind)> = self
            .store
            .data
            .events
            .iter()
            .map(|event| (event.job_application_id, event.kind))
            .collect();
        let categories: Vec<CategoryName> = self
            .store
            .categories()
            .into_iter()
            .map(|category| CategoryName {
                id: category.id,
                name: category.name.clone(),
                color: category.color.clone(),
            })
            .collect();

        let insights = insights::compute(&facts, &events, &categories);

        let mut past: Vec<&TimelineEvent> = self
            .store
            .data
            .events
            .iter()
            .filter(|e| e.happened_on.is_some_and(|day| day <= context.today))
            .collect();

        past.sort_by(|a, b| b.happened_on.cmp(&a.happened_on).then(b.id.cmp(&a.id)));

        let recent: Vec<Value> = past
            .into_iter()
            .take(10)
            .filter_map(|event| self.activity(event))
            .collect();

        let mut props = json!(insights);
        props["recent"] = json!(recent);

        self.page(context, "Insights", "Insights", props)
    }

    fn import_page(&self, context: &Context<'_>) -> Outcome {
        let targets: Vec<Value> = import::TARGETS
            .iter()
            .map(|(key, label)| json!({ "key": key, "label": label }))
            .collect();

        let file = self.pending.as_ref().map(|pending| {
            let guesses = import::guess_targets(&pending.table.headers);
            let columns: Vec<Value> = pending
                .table
                .headers
                .iter()
                .enumerate()
                .map(|(index, header)| {
                    let samples: Vec<String> = pending
                        .table
                        .rows
                        .iter()
                        .filter_map(|row| row.get(index))
                        .filter_map(|cell| spreadsheet::clean(cell))
                        .take(3)
                        .map(excerpt)
                        .collect();

                    json!({ "header": header, "guess": guesses[index], "samples": samples })
                })
                .collect();

            json!({ "name": pending.name, "rows": pending.table.rows.len(), "columns": columns })
        });

        self.page(
            context,
            "Import",
            "Import",
            json!({ "file": file, "targets": targets, "categories": self.categories() }),
        )
    }

    /// Read the text of an uploaded file. The page sends `{ name, content }`, or `{ name, unreadable: true }`
    /// when the file is not text.
    fn uploaded<'a>(context: &Context<'a>) -> Result<(String, &'a str), String> {
        let file = context
            .data
            .get("file")
            .filter(|file| file.is_object())
            .ok_or("Choose a file.")?;
        let name: String = file
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("upload")
            .chars()
            .take(120)
            .collect();

        match file.get("content").and_then(Value::as_str) {
            Some(content) => Ok((name, content)),
            None => Err("The file is not text. Export the sheet as CSV (UTF-8).".to_owned()),
        }
    }

    fn upload(&mut self, context: &Context<'_>) -> Outcome {
        let read = Self::uploaded(context).and_then(|(name, content)| {
            Table::read(content.as_bytes())
                .map(|table| Pending { name, table })
                .map_err(|error| error.to_string())
        });

        match read {
            Ok(pending) => {
                self.pending = Some(pending);

                Outcome::Redirect {
                    to: Some("/import".into()),
                }
            }
            Err(message) => Outcome::Invalid {
                errors: Errors::from([("file".into(), message)]),
            },
        }
    }

    fn discard_upload(&mut self) -> Outcome {
        self.pending = None;

        self.go("/import", "Import cancelled")
    }

    fn run_import(&mut self, context: &Context<'_>) -> Outcome {
        let invalid = |message: &str| Outcome::Invalid {
            errors: Errors::from([("mapping".into(), message.to_owned())]),
        };

        let Some(pending) = self.pending.take() else {
            return invalid("The uploaded file is no longer available. Upload it again.");
        };

        let mut input = Input::new(context.data);
        let mapping: Vec<String> = input
            .value("mapping")
            .and_then(Value::as_array)
            .map(|targets| targets.iter().filter_map(Value::as_str).map(str::to_owned).collect())
            .unwrap_or_default();

        let problem = if mapping.len() != pending.table.headers.len()
            || !mapping.iter().all(|target| import::is_target(target))
        {
            Some("The column mapping doesn't match the uploaded file.")
        } else if !mapping.iter().any(|target| target == "company_name") {
            Some("Choose which column holds the company name.")
        } else {
            None
        };

        if let Some(problem) = problem {
            self.pending = Some(pending);

            return invalid(problem);
        }

        let default_category = match (input.limited("new_category", "category", 80), input.id("category_id")) {
            (Some(name), _) => Some(self.store.category_named(&name, context.now)),
            (None, Some(id)) => self.store.category(id).map(|category| category.id),
            (None, None) => None,
        };

        let reading = Reading {
            default_status: input
                .choice("default_status", "status", Status::from_key)
                .unwrap_or(Status::Applied),
            stale_after_days: input
                .text("stale_after_days")
                .and_then(|days| days.parse().ok())
                .filter(|days| *days > 0),
            day_first: input.flag("day_first"),
            today: context.today,
        };
        let skip_duplicates = input.flag("skip_duplicates");
        let mut summary = Summary::default();

        for row in &pending.table.rows {
            let Some(draft) = Draft::read(row, &mapping, &reading) else {
                summary.blank += 1;
                continue;
            };

            if skip_duplicates && self.holds(&draft) {
                summary.duplicates += 1;
                continue;
            }

            let category_id = match &draft.category {
                Some(name) => Some(self.store.category_named(name, context.now)),
                None => default_category,
            };

            self.save(draft, category_id, context.now);
            summary.imported += 1;
        }

        self.go("/", summary.describe())
    }

    fn holds(&self, draft: &Draft) -> bool {
        self.store.data.applications.iter().any(|application| {
            application.company_name == draft.company_name
                && application.position == draft.position
                && application.applied_on == draft.applied_on
        })
    }

    fn save(&mut self, draft: Draft, category_id: Option<i64>, now: &str) {
        let id = self.store.add_application(Application {
            id: 0,
            category_id,
            company_name: draft.company_name,
            position: draft.position,
            status: draft.status,
            starred: false,
            location: draft.location,
            work_mode: draft.work_mode,
            visa_sponsorship: draft.visa_sponsorship,
            salary: draft.salary,
            job_url: draft.job_url,
            company_website: draft.company_website,
            source: draft.source,
            applied_on: draft.applied_on,
            follow_up_on: draft.follow_up_on,
            notes: draft.notes,
            cover_letter: draft.cover_letter,
            job_description: draft.job_description,
            created_at: now.to_owned(),
            updated_at: now.to_owned(),
        });

        for event in draft.events {
            self.store.add_event(TimelineEvent {
                id: 0,
                job_application_id: id,
                kind: event.kind,
                title: event.title,
                body: event.body,
                happened_on: event.on,
                created_at: now.to_owned(),
                updated_at: now.to_owned(),
            });
        }
    }

    fn export(&self, context: &Context<'_>) -> Outcome {
        let mut applications: Vec<&Application> = self.store.data.applications.iter().collect();

        applications.sort_by(|a, b| b.applied_on.cmp(&a.applied_on).then(b.id.cmp(&a.id)));

        let rows = applications.into_iter().map(|application| export::Row {
            company_name: application.company_name.clone(),
            position: application.position.clone(),
            status: application.status,
            category: application
                .category_id
                .and_then(|id| self.store.category(id))
                .map(|category| category.name.clone()),
            applied_on: application.applied_on,
            follow_up_on: application.follow_up_on,
            location: application.location.clone(),
            work_mode: application.work_mode,
            visa_sponsorship: application.visa_sponsorship.clone(),
            salary: application.salary.clone(),
            job_url: application.job_url.clone(),
            company_website: application.company_website.clone(),
            source: application.source.clone(),
            notes: application.notes.clone(),
            cover_letter: application.cover_letter.clone(),
            job_description: application.job_description.clone(),
            timeline: self
                .store
                .events_of(application.id)
                .map(|event| export::Entry {
                    id: event.id,
                    kind: event.kind,
                    title: event.title.clone(),
                    body: event.body.clone(),
                    happened_on: event.happened_on,
                })
                .collect(),
        });

        let content = export::write(rows)
            .ok()
            .and_then(|csv| String::from_utf8(csv).ok())
            .unwrap_or_default();

        Outcome::Download {
            filename: format!("job-applications-{}.csv", context.today),
            mime: "text/csv",
            content,
        }
    }

    fn settings(&self, context: &Context<'_>) -> Outcome {
        self.page(
            context,
            "Settings",
            "Settings",
            json!({
                "categories": self.categories(),
                "account": { "username": null, "passkey_origin": null },
                "passkeys": [],
                "stored": {
                    "applications": self.store.data.applications.len(),
                    "events": self.store.data.events.len(),
                    "categories": self.store.data.categories.len(),
                    "attachments": self.store.data.attachments.len(),
                },
            }),
        )
    }

    fn read_category(&self, input: &mut Input<'_>, editing: Option<i64>) -> (String, Option<String>, Option<String>) {
        let name = input.required("name", "name", 80);
        let taken = self
            .store
            .data
            .categories
            .iter()
            .any(|category| Some(category.id) != editing && category.name.eq_ignore_ascii_case(&name));

        if taken {
            input.reject("name", "The name has already been taken.");
        }

        let color = input.choice("color", "color", |color| {
            COLORS.contains(&color).then(|| color.to_owned())
        });

        (name, color, input.limited("description", "description", 500))
    }

    fn store_category(&mut self, context: &Context<'_>) -> Outcome {
        let mut input = Input::new(context.data);
        let (name, color, description) = self.read_category(&mut input, None);

        if !input.is_valid() {
            return Outcome::Invalid { errors: input.errors };
        }

        let count = self.store.data.categories.len();
        let toast = format!("Category “{name}” created");

        self.store.add_category(Category {
            id: 0,
            name,
            color: color.unwrap_or_else(|| COLORS[count % COLORS.len()].to_owned()),
            description,
            position: i64::try_from(count).unwrap_or(0),
            created_at: context.now.to_owned(),
            updated_at: context.now.to_owned(),
        });

        self.back(toast)
    }

    fn update_category(&mut self, context: &Context<'_>, id: i64) -> Option<Outcome> {
        self.store.category(id)?;

        let mut input = Input::new(context.data);
        let (name, color, description) = self.read_category(&mut input, Some(id));

        if color.is_none() {
            input.reject("color", "The color field is required.");
        }

        if !input.is_valid() {
            return Some(Outcome::Invalid { errors: input.errors });
        }

        self.store.update_category(id, |category| {
            category.name = name;
            category.color = color.unwrap_or_else(|| category.color.clone());
            category.description = description;
            category.updated_at = context.now.to_owned();
        });

        Some(self.back("Category saved"))
    }

    fn destroy_category(&mut self, id: i64) -> Option<Outcome> {
        let name = self.store.category(id)?.name.clone();

        self.store.delete_category(id);

        Some(self.back(format!("Category “{name}” deleted. Its applications were kept.")))
    }

    /// Every record as JSON. The page adds the attached files, which only it can read.
    fn backup(&self, context: &Context<'_>) -> Outcome {
        let backup = Backup {
            app: BACKUP_FORMAT.to_owned(),
            version: 1,
            exported_on: Some(context.today),
            data: self.store.data.clone(),
        };

        Outcome::Download {
            filename: format!("job-tracker-backup-{}.json", context.today),
            mime: "application/json",
            content: serde_json::to_string_pretty(&backup).unwrap_or_default(),
        }
    }

    fn restore(&mut self, context: &Context<'_>) -> Outcome {
        let invalid = |message: String| Outcome::Invalid {
            errors: Errors::from([("file".into(), message)]),
        };

        let content = match Self::uploaded(context) {
            Ok((_, content)) => content,
            Err(message) => return invalid(message),
        };

        let backup: Backup = match serde_json::from_str(content) {
            Ok(backup) => backup,
            Err(error) => return invalid(format!("This is not a Job Tracker backup file ({error}).")),
        };

        if backup.app != BACKUP_FORMAT {
            return invalid("This is not a Job Tracker backup file.".to_owned());
        }

        let mut data = backup.data;
        let categories: Vec<i64> = data.categories.iter().map(|category| category.id).collect();
        let applications: Vec<i64> = data.applications.iter().map(|application| application.id).collect();

        for application in &mut data.applications {
            application.category_id = application.category_id.filter(|id| categories.contains(id));
        }

        data.events
            .retain(|event| applications.contains(&event.job_application_id));
        data.attachments
            .retain(|attachment| applications.contains(&attachment.job_application_id));

        let count = data.applications.len();

        self.pending = None;
        self.store.replace(data);

        self.go(
            "/",
            format!(
                "Restored {count} application{} from the backup",
                if count == 1 { "" } else { "s" }
            ),
        )
    }

    fn load_demo(&mut self, context: &Context<'_>) -> Outcome {
        if !self.store.data.applications.is_empty() {
            return self.go("/", "Sample data is only for an empty tracker");
        }

        for sample in demo::samples(context.today) {
            let category_id = self.store.category_named(sample.category, context.now);
            let own = |text: Option<&str>| text.map(str::to_owned);

            let id = self.store.add_application(Application {
                id: 0,
                category_id: Some(category_id),
                company_name: sample.company_name.to_owned(),
                position: sample.position.to_owned(),
                status: sample.status,
                starred: sample.starred,
                location: own(sample.location),
                work_mode: sample.work_mode,
                visa_sponsorship: own(sample.visa_sponsorship),
                salary: own(sample.salary),
                job_url: own(sample.job_url),
                company_website: own(sample.company_website),
                source: own(sample.source),
                applied_on: sample.applied_on,
                follow_up_on: sample.follow_up_on,
                notes: own(sample.notes),
                cover_letter: own(sample.cover_letter),
                job_description: own(sample.job_description),
                created_at: context.now.to_owned(),
                updated_at: context.now.to_owned(),
            });

            for entry in sample.timeline {
                self.store.add_event(TimelineEvent {
                    id: 0,
                    job_application_id: id,
                    kind: entry.kind,
                    title: own(entry.title),
                    body: own(entry.body),
                    happened_on: Some(entry.happened_on),
                    created_at: context.now.to_owned(),
                    updated_at: context.now.to_owned(),
                });
            }
        }

        self.go("/", "Sample applications added. Erase them any time under Settings.")
    }

    fn erase(&mut self) -> Outcome {
        self.pending = None;
        self.store.replace(Data::default());

        self.go("/", "Everything was erased from this browser")
    }
}

struct Filters {
    q: Option<String>,
    category: Option<i64>,
    status: Option<String>,
    work_mode: Option<WorkMode>,
    starred: bool,
    sort: Option<String>,
}

impl Filters {
    fn read(url: &Url) -> Self {
        Self {
            q: url.get("q").map(|q| q.chars().take(200).collect()),
            category: url.get("category").and_then(|id| id.parse().ok()),
            status: url.get("status").map(str::to_owned),
            work_mode: url.get("work_mode").and_then(WorkMode::from_key),
            starred: url.get("starred") == Some("true"),
            sort: url
                .get("sort")
                .filter(|sort| ["newest", "oldest", "company", "updated"].contains(sort))
                .map(str::to_owned),
        }
    }

    fn json(&self) -> Value {
        json!({
            "q": self.q,
            "category": self.category,
            "status": self.status,
            "work_mode": self.work_mode,
            "starred": self.starred.then_some(true),
            "sort": self.sort,
        })
    }

    fn statuses(&self) -> Option<Vec<Status>> {
        match self.status.as_deref()? {
            "active" => Some(Status::ACTIVE.to_vec()),
            "closed" => Some(Status::CLOSED.to_vec()),
            key => Status::from_key(key).map(|status| vec![status]),
        }
    }

    /// Order the list. Applications without an applied date go last, whichever way the dates run.
    fn sort(&self, rows: &mut [&Application]) {
        match self.sort.as_deref() {
            Some("oldest") => rows.sort_by(|a, b| {
                a.applied_on
                    .is_none()
                    .cmp(&b.applied_on.is_none())
                    .then(a.applied_on.cmp(&b.applied_on))
                    .then(b.id.cmp(&a.id))
            }),
            Some("company") => {
                rows.sort_by(|a, b| {
                    a.company_name
                        .to_lowercase()
                        .cmp(&b.company_name.to_lowercase())
                        .then(b.id.cmp(&a.id))
                });
            }
            Some("updated") => rows.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then(b.id.cmp(&a.id))),
            _ => rows.sort_by(|a, b| b.applied_on.cmp(&a.applied_on).then(b.id.cmp(&a.id))),
        }
    }
}

/// The columns a list or board needs, without the long texts.
fn summary(application: &Application, interviews: &HashMap<i64, usize>) -> Value {
    json!({
        "id": application.id,
        "category_id": application.category_id,
        "company_name": application.company_name,
        "position": application.position,
        "status": application.status,
        "starred": application.starred,
        "location": application.location,
        "work_mode": application.work_mode,
        "salary": application.salary,
        "job_url": application.job_url,
        "applied_on": application.applied_on,
        "follow_up_on": application.follow_up_on,
        "interviews": interviews.get(&application.id).copied().unwrap_or(0),
    })
}

fn excerpt(cell: &str) -> String {
    const LENGTH: usize = 90;

    let flat = cell.split_whitespace().collect::<Vec<_>>().join(" ");

    if flat.chars().count() <= LENGTH {
        return flat;
    }

    let mut short: String = flat.chars().take(LENGTH).collect();
    short.push('…');
    short
}
