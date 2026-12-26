//! What an assistant can do with the tracker in the browser. These are the tools the server offers over MCP,
//! carried out through the same requests the pages make, so a tool can never do what the pages could not.

use job_tracker_core::tools::NAMES;
use job_tracker_core::{Day, EventKind, Status, WorkMode};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::app::{App, Outcome, Request};
use crate::store::Changes;

/// Shared page props that are not part of what a page is about.
const SHARED: [&str; 6] = ["name", "today", "auth", "storage", "status", "sidebar"];

/// The fields of the application form, which `update_application` sends back whole.
const FORM: [&str; 15] = [
    "company_name",
    "position",
    "status",
    "applied_on",
    "follow_up_on",
    "location",
    "work_mode",
    "salary",
    "visa_sponsorship",
    "job_url",
    "company_website",
    "source",
    "notes",
    "cover_letter",
    "job_description",
];

#[derive(Deserialize)]
pub struct ToolCall {
    pub name: String,
    #[serde(default)]
    pub arguments: Value,
    /// The address applications are opened at, such as `https://example.org/tracker/#`.
    #[serde(default)]
    pub base: String,
    pub today: Day,
    pub now: String,
}

#[derive(Serialize)]
pub struct ToolAnswer {
    pub ok: bool,
    /// What the tool found or did, or a message the assistant can act on.
    pub result: Value,
    /// What to write to the browser's storage, in order.
    pub changes: Vec<Changes>,
}

/// A message for the assistant about why a tool call could not be carried out.
type Answer = Result<Value, String>;

impl App {
    pub fn tool(&mut self, call: &ToolCall) -> ToolAnswer {
        let mut run = Run {
            app: self,
            call,
            changes: Vec::new(),
        };
        let answer = run.answer();
        let changes = run.changes;

        match answer {
            Ok(result) => ToolAnswer {
                ok: true,
                result,
                changes,
            },
            Err(message) => ToolAnswer {
                ok: false,
                result: json!(message),
                changes,
            },
        }
    }
}

struct Run<'a> {
    app: &'a mut App,
    call: &'a ToolCall,
    changes: Vec<Changes>,
}

impl Run<'_> {
    fn answer(&mut self) -> Answer {
        if !NAMES.contains(&self.call.name.as_str()) {
            return Err(format!("There is no tool called `{}`.", self.call.name));
        }

        let Some(arguments) = self.call.arguments.as_object() else {
            return Err("The arguments must be an object.".to_owned());
        };
        let args = Args(arguments);

        match self.call.name.as_str() {
            "search_applications" => self.search(&args),
            "get_application" => {
                let id = args.id("id")?;

                self.describe(id)
            }
            "add_application" => self.add(&args),
            "update_application" => self.update(&args),
            "add_timeline_event" => self.add_event(&args),
            "list_categories" => self.categories(),
            _ => self.insights(),
        }
    }

    fn search(&mut self, args: &Args<'_>) -> Answer {
        let limit = usize::try_from(args.integer("limit")?.unwrap_or(20).clamp(1, 100)).unwrap_or(20);
        let mut query: Vec<(&str, String)> = Vec::new();

        if let Some(words) = args.text("query") {
            query.push(("q", words));
        }

        if let Some(status) = args.text("status") {
            if status != "active" && status != "closed" && Status::from_key(&status).is_none() {
                let mut options = vec!["active", "closed"];
                options.extend(Status::ALL.map(Status::key));

                return Err(unknown("status", &status, &options));
            }

            query.push(("status", status));
        }

        if let Some(mode) = args.text("work_mode") {
            if WorkMode::from_key(&mode).is_none() {
                return Err(unknown("work_mode", &mode, &WorkMode::ALL.map(WorkMode::key)));
            }

            query.push(("work_mode", mode));
        }

        if let Some(name) = args.text("category") {
            query.push(("category", self.category_called(&name)?.to_string()));
        }

        if args.flag("starred") == Some(true) {
            query.push(("starred", "true".to_owned()));
        }

        let categories = self.category_names();
        let mut applications: Vec<Value> = Vec::new();
        let mut page = 1;

        let total = loop {
            let mut url = crate::input::Url::parse("/");

            url.query = query
                .iter()
                .map(|(key, value)| ((*key).to_owned(), value.clone()))
                .collect();

            let props = self.page(&url.with("page", (page > 1).then(|| page.to_string())))?;
            let list = &props["applications"];

            let total = list["total"].as_u64().unwrap_or(0);

            for summary in list["data"].as_array().into_iter().flatten() {
                if applications.len() == limit {
                    break;
                }

                let id = summary["id"].as_i64().unwrap_or_default();
                let category = summary["category_id"].as_i64().and_then(|id| categories.get(&id));

                applications.push(json!({
                    "id": id,
                    "company_name": summary["company_name"],
                    "position": summary["position"],
                    "status": summary["status"],
                    "category": category,
                    "applied_on": summary["applied_on"],
                    "follow_up_on": summary["follow_up_on"],
                    "location": summary["location"],
                    "work_mode": summary["work_mode"],
                    "salary": summary["salary"],
                    "starred": summary["starred"],
                    "interviews": summary["interviews"],
                    "url": self.url(id),
                }));
            }

            if applications.len() == limit || page >= list["last_page"].as_u64().unwrap_or(1) {
                break total;
            }

            page += 1;
        };

        Ok(json!({ "total": total, "returned": applications.len(), "applications": applications }))
    }

    fn add(&mut self, args: &Args<'_>) -> Answer {
        let status = args.text("status").unwrap_or_else(|| "applied".to_owned());
        let mut form = Map::new();

        for key in FORM {
            form.insert(key.to_owned(), json!(args.text(key).unwrap_or_default()));
        }

        form.insert("status".to_owned(), json!(status));

        if args.text("applied_on").is_none() && status != "saved" {
            form.insert("applied_on".to_owned(), json!(self.call.today));
        }

        if let Some(name) = args.text("category") {
            form.insert("category_id".to_owned(), json!(self.category_named(&name)));
        }

        let id = match self.send("POST", "/applications", Value::Object(form))? {
            Outcome::Redirect { to: Some(to) } => to.rsplit('/').next().and_then(|id| id.parse::<i64>().ok()),
            _ => None,
        }
        .ok_or("The application could not be added.")?;

        if args.flag("starred") == Some(true) {
            self.send(
                "PATCH",
                &format!("/applications/{id}/details"),
                json!({ "starred": true }),
            )?;
        }

        self.describe(id)
    }

    fn update(&mut self, args: &Args<'_>) -> Answer {
        let id = args.id("id")?;
        let current = self.application(id)?;
        let mut form = Map::new();

        for key in FORM {
            let value = if args.has(key) {
                json!(args.text(key).unwrap_or_default())
            } else {
                current[key].clone()
            };

            form.insert(key.to_owned(), value);
        }

        let category = if args.has("category") {
            args.text("category").map(|name| self.category_named(&name))
        } else {
            current["category_id"].as_i64()
        };

        form.insert("category_id".to_owned(), json!(category));

        self.send("PUT", &format!("/applications/{id}"), Value::Object(form))?;

        if let Some(starred) = args.flag("starred") {
            self.send(
                "PATCH",
                &format!("/applications/{id}/details"),
                json!({ "starred": starred }),
            )?;
        }

        self.describe(id)
    }

    fn add_event(&mut self, args: &Args<'_>) -> Answer {
        let id = args.id("application_id")?;
        let before = self.application(id)?;
        let kinds: Vec<&str> = EventKind::ALL
            .iter()
            .filter(|kind| **kind != EventKind::StatusChange)
            .map(|kind| kind.key())
            .collect();

        let kind = args.text("kind").ok_or("Say what kind of event this is with `kind`.")?;

        if !kinds.contains(&kind.as_str()) {
            return Err(unknown("kind", &kind, &kinds));
        }

        let known: Vec<i64> = events(&before)
            .iter()
            .filter_map(|event| event["id"].as_i64())
            .collect();
        let date = args.text("date").map_or_else(|| json!(self.call.today), Value::String);

        self.send(
            "POST",
            &format!("/applications/{id}/events"),
            json!({
                "kind": kind,
                "title": args.text("title").unwrap_or_default(),
                "body": args.text("details").unwrap_or_default(),
                "happened_on": date,
            }),
        )?;

        let after = self.application(id)?;
        let event = events(&after)
            .iter()
            .find(|event| event["kind"] == json!(kind) && !known.contains(&event["id"].as_i64().unwrap_or_default()))
            .map(entry);

        Ok(json!({
            "event": event,
            "application": {
                "id": id,
                "company_name": after["company_name"],
                "status": after["status"],
                "status_changed": after["status"] != before["status"],
                "url": self.url(id),
            },
        }))
    }

    fn categories(&mut self) -> Answer {
        let props = self.page("/")?;
        let categories: Vec<Value> = props["sidebar"]["categories"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|category| {
                json!({
                    "name": category["name"],
                    "description": category["description"],
                    "applications": category["job_applications_count"],
                })
            })
            .collect();

        Ok(json!({ "categories": categories }))
    }

    fn insights(&mut self) -> Answer {
        let Value::Object(mut props) = self.page("/insights")? else {
            return Err("The insights could not be read.".to_owned());
        };

        for key in SHARED {
            props.remove(key);
        }

        props.remove("recent");

        Ok(Value::Object(props))
    }

    /// One application with its category and timeline, as the assistant sees it.
    fn describe(&mut self, id: i64) -> Answer {
        let application = self.application(id)?;
        let mut timeline: Vec<&Value> = events(&application).iter().collect();

        timeline.sort_by_key(|event| (event["happened_on"].as_str().map(str::to_owned), event["id"].as_i64()));

        let timeline: Vec<Value> = timeline.into_iter().map(entry).collect();
        let mut described = Map::new();

        described.insert("id".to_owned(), json!(id));
        described.insert("url".to_owned(), json!(self.url(id)));
        described.insert("category".to_owned(), application["category"]["name"].clone());
        described.insert("starred".to_owned(), application["starred"].clone());

        for key in FORM {
            described.insert(key.to_owned(), application[key].clone());
        }

        described.insert("timeline".to_owned(), json!(timeline));
        described.insert("attachments".to_owned(), attachments(&application));

        Ok(Value::Object(described))
    }

    fn application(&mut self, id: i64) -> Answer {
        match self.send("GET", &format!("/applications/{id}"), Value::Null)? {
            Outcome::Page { props, .. } => Ok(props["application"].clone()),
            _ => Err(format!(
                "There is no application with the id {id}. Use search_applications to find it."
            )),
        }
    }

    fn page(&mut self, url: &str) -> Answer {
        match self.send("GET", url, Value::Null)? {
            Outcome::Page { props, .. } => Ok(props),
            _ => Err("The tracker could not complete this.".to_owned()),
        }
    }

    /// Make a request the way a page would. A form the tracker refuses becomes a message naming what is wrong.
    fn send(&mut self, method: &str, url: &str, data: Value) -> Result<Outcome, String> {
        let response = self.app.handle(&Request {
            method: method.to_owned(),
            url: url.to_owned(),
            data,
            today: self.call.today,
            now: self.call.now.clone(),
        });

        self.changes.push(response.changes);

        match response.outcome {
            Outcome::Invalid { errors } => Err(json!(errors)
                .as_object()
                .into_iter()
                .flatten()
                .filter_map(|(_, message)| message.as_str())
                .collect::<Vec<_>>()
                .join(" ")),
            outcome => Ok(outcome),
        }
    }

    fn category_names(&self) -> std::collections::HashMap<i64, String> {
        self.app
            .data()
            .categories
            .iter()
            .map(|category| (category.id, category.name.clone()))
            .collect()
    }

    /// The category with this name, which must exist.
    fn category_called(&self, name: &str) -> Result<i64, String> {
        let categories = &self.app.data().categories;

        categories
            .iter()
            .find(|category| category.name.eq_ignore_ascii_case(name))
            .map(|category| category.id)
            .ok_or_else(|| {
                let names: Vec<&str> = categories.iter().map(|category| category.name.as_str()).collect();

                format!(
                    "There is no category called `{name}`. The categories are: {}.",
                    names.join(", ")
                )
            })
    }

    /// The category with this name, created if there is none yet.
    fn category_named(&mut self, name: &str) -> i64 {
        self.app.category_named(name, &self.call.now)
    }

    fn url(&self, id: i64) -> String {
        format!("{}/applications/{id}", self.call.base)
    }
}

fn events(application: &Value) -> &[Value] {
    application["timeline_events"].as_array().map_or(&[], Vec::as_slice)
}

/// The files attached to an application, as the assistant sees them.
fn attachments(application: &Value) -> Value {
    application["attachments"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|attachment| json!({ "id": attachment["id"], "kind": attachment["kind"], "name": attachment["name"] }))
        .collect()
}

/// A timeline entry, as the assistant sees it.
fn entry(event: &Value) -> Value {
    json!({
        "id": event["id"],
        "kind": event["kind"],
        "title": event["title"],
        "details": event["body"],
        "date": event["happened_on"],
    })
}

fn unknown(key: &str, value: &str, options: &[&str]) -> String {
    format!("`{value}` is not a valid {key}. Use one of: {}.", options.join(", "))
}

/// The arguments of a tool call, read leniently: text is trimmed and an empty string means "nothing".
struct Args<'a>(&'a Map<String, Value>);

impl Args<'_> {
    fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    fn text(&self, key: &str) -> Option<String> {
        let text = match self.0.get(key)? {
            Value::String(text) => text.trim().to_owned(),
            Value::Number(number) => number.to_string(),
            _ => return None,
        };

        (!text.is_empty()).then_some(text)
    }

    fn integer(&self, key: &str) -> Result<Option<i64>, String> {
        match self.0.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Number(number)) => number
                .as_i64()
                .map(Some)
                .ok_or_else(|| format!("`{key}` must be a whole number.")),
            Some(Value::String(text)) if text.trim().is_empty() => Ok(None),
            Some(Value::String(text)) => text
                .trim()
                .parse()
                .map(Some)
                .map_err(|_| format!("`{key}` must be a whole number.")),
            Some(_) => Err(format!("`{key}` must be a whole number.")),
        }
    }

    fn id(&self, key: &str) -> Result<i64, String> {
        self.integer(key)?
            .ok_or_else(|| format!("Give the application's id as `{key}`."))
    }

    fn flag(&self, key: &str) -> Option<bool> {
        match self.0.get(key)? {
            Value::Bool(flag) => Some(*flag),
            Value::String(text) => match text.trim() {
                "true" | "yes" | "1" => Some(true),
                "false" | "no" | "0" => Some(false),
                _ => None,
            },
            _ => None,
        }
    }
}
