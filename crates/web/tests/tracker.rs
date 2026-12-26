use job_tracker_web::app::{App, Outcome, Request, Response};
use job_tracker_web::call;
use serde_json::{Value, json};

/// Drives the backend the way the page does: it remembers where it is and follows redirects.
struct Browser {
    app: App,
    url: String,
    today: &'static str,
    stored: Value,
}

struct Page {
    component: &'static str,
    props: Value,
    toast: Option<String>,
}

impl Browser {
    fn new() -> Self {
        Self {
            app: App::default(),
            url: "/".to_owned(),
            today: "2026-03-10",
            stored: json!({ "applications": {}, "events": {}, "categories": {}, "attachments": {} }),
        }
    }

    fn send(&mut self, method: &str, url: &str, data: Value) -> Response {
        let request: Request = serde_json::from_value(
            json!({ "method": method, "url": url, "data": data, "today": self.today, "now": "2026-03-10T09:00:00Z" }),
        )
        .expect("request");
        let response = self.app.handle(&request);

        self.persist(&response);

        response
    }

    /// Apply the reported changes the way the page writes them to IndexedDB.
    fn persist(&mut self, response: &Response) {
        let changes = json!(response.changes);

        if changes["reset"] == json!(true) {
            self.stored = json!({ "applications": {}, "events": {}, "categories": {}, "attachments": {} });
        }

        for store in ["applications", "events", "categories", "attachments"] {
            for record in changes["put"][store].as_array().into_iter().flatten() {
                self.stored[store][record["id"].to_string()] = record.clone();
            }

            for id in changes["delete"][store].as_array().into_iter().flatten() {
                self.stored[store]
                    .as_object_mut()
                    .expect("store")
                    .remove(&id.to_string());
            }
        }
    }

    fn get(&mut self, url: &str) -> Page {
        let response = self.send("GET", url, Value::Null);

        self.url = url.to_owned();

        match response.outcome {
            Outcome::Page { component, props, .. } => Page {
                component,
                props,
                toast: response.toast,
            },
            other => panic!("expected a page at {url}, got {other:?}"),
        }
    }

    /// Submit and follow the redirect, like a form that succeeds.
    fn submit(&mut self, method: &str, url: &str, data: Value) -> Page {
        let response = self.send(method, url, data);

        match response.outcome {
            Outcome::Redirect { to } => {
                let target = to.unwrap_or_else(|| self.url.clone());
                let mut page = self.get(&target);
                page.toast = response.toast;
                page
            }
            other => panic!("expected {method} {url} to redirect, got {other:?}"),
        }
    }

    fn errors(&mut self, method: &str, url: &str, data: Value) -> Value {
        match self.send(method, url, data).outcome {
            Outcome::Invalid { errors } => json!(errors),
            other => panic!("expected {method} {url} to be refused, got {other:?}"),
        }
    }

    fn add(&mut self, company: &str, status: &str) -> i64 {
        let page = self.submit(
            "POST",
            "/applications",
            json!({ "company_name": company, "position": "Backend Engineer", "status": status, "applied_on": "2026-03-01" }),
        );

        page.props["application"]["id"].as_i64().expect("id")
    }

    /// Start over from what was persisted, as after closing and reopening the tab.
    fn reopen(&mut self) {
        let records = |store: &str| -> Vec<Value> {
            self.stored[store]
                .as_object()
                .expect("store")
                .values()
                .cloned()
                .collect()
        };
        let data = json!({ "applications": records("applications"), "events": records("events"), "categories": records("categories"), "attachments": records("attachments") });

        self.app = App::load(serde_json::from_value(data).expect("data"), Default::default());
    }
}

const SHEET: &str = "Company Name,Date I've applied,Company Location,Position Name,HR interview,Result\n\
Acme,\"Apr 11, 2024\",Remote,Backend Engineer,\"Apr 20, 2024\",Rejected on May 2\n\
Globex,2024/05/01,\"Lisbon, Portugal\",PHP Developer,,\n";

#[test]
fn an_empty_tracker_shows_the_applications_page() {
    let page = Browser::new().get("/");

    assert_eq!(page.component, "Applications/Index");
    assert_eq!(page.props["storage"], "browser");
    assert_eq!(page.props["auth"]["enabled"], false);
    assert_eq!(page.props["sidebar"]["total"], 0);
    assert_eq!(page.props["applications"]["total"], 0);
    assert_eq!(page.props["today"], "2026-03-10");
}

#[test]
fn an_application_can_be_added_edited_and_deleted() {
    let mut browser = Browser::new();

    let errors = browser.errors(
        "POST",
        "/applications",
        json!({ "company_name": " ", "position": "", "status": "applied" }),
    );

    assert_eq!(errors["company_name"], "The company name field is required.");
    assert_eq!(errors["position"], "The position field is required.");

    let page = browser.submit(
        "POST",
        "/applications",
        json!({ "company_name": "  Acme ", "position": "Engineer", "status": "applied", "category_id": "", "applied_on": "2026-03-04", "work_mode": "remote", "salary": "" }),
    );

    assert_eq!(page.component, "Applications/Show");
    assert_eq!(page.toast.as_deref(), Some("Acme added"));
    assert_eq!(page.props["application"]["company_name"], "Acme");
    assert_eq!(page.props["application"]["applied_on"], "2026-03-04");
    assert_eq!(page.props["application"]["salary"], Value::Null);
    assert_eq!(page.props["application"]["category"], Value::Null);

    let id = page.props["application"]["id"].as_i64().unwrap();
    let page = browser.submit(
        "PUT",
        &format!("/applications/{id}"),
        json!({ "company_name": "Acme", "position": "Senior Engineer", "status": "screening" }),
    );

    assert_eq!(page.props["application"]["position"], "Senior Engineer");
    assert_eq!(
        page.props["application"]["timeline_events"][0]["title"],
        "Applied → Screening"
    );

    let page = browser.submit("DELETE", &format!("/applications/{id}"), Value::Null);

    assert_eq!(page.component, "Applications/Index");
    assert_eq!(page.props["applications"]["total"], 0);
    assert_eq!(browser.stored["applications"], json!({}));
    assert_eq!(browser.stored["events"], json!({}));
}

#[test]
fn timeline_events_move_an_application_forward_but_never_back() {
    let mut browser = Browser::new();
    let id = browser.add("Acme", "applied");
    let events = format!("/applications/{id}/events");
    let status =
        |browser: &mut Browser| browser.get(&format!("/applications/{id}")).props["application"]["status"].clone();

    browser.get(&format!("/applications/{id}"));
    browser.submit(
        "POST",
        &events,
        json!({ "kind": "technical_interview", "happened_on": "2026-03-10", "body": "System design" }),
    );

    assert_eq!(status(&mut browser), "interviewing");

    browser.submit(
        "POST",
        &events,
        json!({ "kind": "screening", "happened_on": "2026-03-02" }),
    );

    assert_eq!(status(&mut browser), "interviewing");

    let page = browser.submit(
        "POST",
        &events,
        json!({ "kind": "rejection", "happened_on": "2026-03-20" }),
    );

    assert_eq!(page.props["application"]["status"], "rejected");
    assert_eq!(
        page.props["application"]["timeline_events"].as_array().unwrap().len(),
        3
    );
    assert_eq!(page.toast.as_deref(), Some("Rejection added to the timeline"));

    let errors = browser.errors("POST", &events, json!({ "kind": "status_change" }));

    assert_eq!(errors["kind"], "The selected kind is invalid.");
}

#[test]
fn search_and_filters_narrow_the_list() {
    let mut browser = Browser::new();
    let acme = browser.add("Acme", "applied");
    let globex = browser.add("Globex", "rejected");

    browser.submit(
        "PATCH",
        &format!("/applications/{acme}/details"),
        json!({ "notes": "They use Rust and PostgreSQL" }),
    );
    browser.get(&format!("/applications/{globex}"));
    browser.submit(
        "POST",
        &format!("/applications/{globex}/events"),
        json!({ "kind": "note", "body": "Asked about a Rate Limiter" }),
    );

    let ids = |page: &Page| -> Vec<i64> {
        page.props["applications"]["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["id"].as_i64().unwrap())
            .collect()
    };

    assert_eq!(ids(&browser.get("/?q=rust+acme")), [acme]);
    assert_eq!(ids(&browser.get("/?q=rate%20limiter")), [globex]);
    assert_eq!(ids(&browser.get("/?q=cobol")), Vec::<i64>::new());

    let page = browser.get("/?status=active");

    assert_eq!(ids(&page), [acme]);
    assert_eq!(
        page.props["counts"],
        json!({ "active": 1, "all": 2, "applied": 1, "closed": 1, "rejected": 1 })
    );
    assert_eq!(page.props["filters"]["status"], "active");
}

#[test]
fn in_place_edits_only_change_what_is_sent() {
    let mut browser = Browser::new();
    let id = browser.add("Acme", "applied");
    let details = format!("/applications/{id}/details");

    browser.get(&format!("/applications/{id}"));
    browser.submit("PATCH", &details, json!({ "notes": "Keep me" }));

    let page = browser.submit("PATCH", &details, json!({ "starred": true }));

    assert_eq!(page.props["application"]["starred"], true);
    assert_eq!(page.props["application"]["notes"], "Keep me");

    let page = browser.submit(
        "PATCH",
        &details,
        json!({ "notes": null, "follow_up_on": "2026-03-09" }),
    );

    assert_eq!(page.props["application"]["notes"], Value::Null);
    assert_eq!(page.props["application"]["follow_up_on"], "2026-03-09");

    let home = browser.get("/");

    assert_eq!(home.props["follow_ups"][0]["company_name"], "Acme");
}

#[test]
fn categories_group_applications_and_can_be_removed() {
    let mut browser = Browser::new();

    browser.get("/settings");

    let page = browser.submit("POST", "/categories", json!({ "name": "Remote roles", "color": "sky" }));
    let category = page.props["categories"][0]["id"].as_i64().unwrap();

    assert_eq!(page.component, "Settings");
    assert_eq!(
        browser.errors("POST", "/categories", json!({ "name": "remote roles" }))["name"],
        "The name has already been taken."
    );

    let id = browser.add("Acme", "applied");

    browser.submit(
        "POST",
        "/applications/bulk",
        json!({ "ids": [id], "action": "category", "category_id": category }),
    );

    let page = browser.get(&format!("/?category={category}"));

    assert_eq!(page.props["applications"]["total"], 1);
    assert_eq!(page.props["sidebar"]["categories"][0]["job_applications_count"], 1);

    browser.get("/settings");
    browser.submit("DELETE", &format!("/categories/{category}"), Value::Null);

    assert_eq!(
        browser.get(&format!("/applications/{id}")).props["application"]["category_id"],
        Value::Null
    );
}

#[test]
fn several_applications_can_be_changed_at_once() {
    let mut browser = Browser::new();
    let acme = browser.add("Acme", "applied");
    let globex = browser.add("Globex", "applied");
    let initech = browser.add("Initech", "applied");

    browser.get("/");

    let page = browser.submit(
        "POST",
        "/applications/bulk",
        json!({ "ids": [acme, globex], "action": "status", "status": "no_response" }),
    );

    assert_eq!(page.toast.as_deref(), Some("2 marked as no response"));
    assert_eq!(page.props["counts"]["no_response"], 2);

    let page = browser.submit(
        "POST",
        "/applications/bulk",
        json!({ "ids": [acme, globex], "action": "delete" }),
    );

    assert_eq!(page.props["applications"]["total"], 1);
    assert_eq!(page.props["applications"]["data"][0]["id"], initech);
}

#[test]
fn the_board_and_insights_summarise_the_search() {
    let mut browser = Browser::new();

    browser.add("Acme", "applied");
    browser.add("Globex", "offer");
    browser.add("Initech", "saved");

    let board = browser.get("/board");

    assert_eq!(board.component, "Board");
    assert_eq!(board.props["columns"].as_array().unwrap().len(), 10);
    assert_eq!(board.props["columns"][5]["applications"][0]["company_name"], "Globex");

    let insights = browser.get("/insights");

    assert_eq!(insights.props["totals"]["total"], 3);
    assert_eq!(insights.props["totals"]["sent"], 2);
    assert_eq!(insights.props["totals"]["offers"], 1);
    assert_eq!(insights.props["months"][0]["key"], "2026-03");
}

#[test]
fn a_spreadsheet_can_be_imported() {
    let mut browser = Browser::new();

    let errors = browser.errors("POST", "/import/file", json!({ "file": { "name": "photo.png" } }));

    assert!(errors["file"].as_str().unwrap().contains("not text"));

    let page = browser.submit(
        "POST",
        "/import/file",
        json!({ "file": { "name": "search-2024.csv", "content": SHEET } }),
    );

    assert_eq!(page.component, "Import");
    assert_eq!(page.props["file"]["rows"], 2);
    assert_eq!(page.props["file"]["columns"][0]["guess"], "company_name");
    assert_eq!(page.props["file"]["columns"][4]["guess"], "event:screening");

    let mapping: Vec<Value> = page.props["file"]["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|column| column["guess"].clone())
        .collect();
    let page = browser.submit(
        "POST",
        "/import",
        json!({ "mapping": mapping, "new_category": "Search 2024", "default_status": "applied", "stale_after_days": "60", "skip_duplicates": true }),
    );

    assert_eq!(page.toast.as_deref(), Some("Imported 2 applications"));
    assert_eq!(page.props["applications"]["total"], 2);
    assert_eq!(page.props["sidebar"]["categories"][0]["name"], "Search 2024");
    assert_eq!(
        page.props["counts"],
        json!({ "all": 2, "closed": 2, "no_response": 1, "rejected": 1 })
    );

    let acme = page.props["applications"]["data"][1]["id"].as_i64().unwrap();
    let timeline = browser.get(&format!("/applications/{acme}")).props["application"]["timeline_events"].clone();

    assert_eq!(timeline.as_array().unwrap().len(), 2);

    browser.submit(
        "POST",
        "/import/file",
        json!({ "file": { "name": "again.csv", "content": SHEET } }),
    );

    let again = browser.submit(
        "POST",
        "/import",
        json!({ "mapping": mapping, "default_status": "applied", "skip_duplicates": true }),
    );

    assert_eq!(
        again.toast.as_deref(),
        Some("Imported 0 applications, skipped 2 already in the tracker")
    );
}

#[test]
fn everything_can_be_exported_backed_up_and_restored() {
    let mut browser = Browser::new();
    let id = browser.add("Acme, Inc.", "applied");

    browser.get(&format!("/applications/{id}"));
    browser.submit(
        "POST",
        &format!("/applications/{id}/events"),
        json!({ "kind": "offer", "title": "Verbal offer" }),
    );

    let Outcome::Download { filename, content, .. } = browser.send("GET", "/export", Value::Null).outcome else {
        panic!("expected a download");
    };

    assert_eq!(filename, "job-applications-2026-03-10.csv");
    assert!(content.contains("\"Acme, Inc.\",Backend Engineer,Offer"));
    assert!(content.contains("Offer: Verbal offer"));

    let Outcome::Download {
        content: backup, mime, ..
    } = browser.send("GET", "/backup", Value::Null).outcome
    else {
        panic!("expected a download");
    };

    assert_eq!(mime, "application/json");

    let page = browser.submit("DELETE", "/data", Value::Null);

    assert_eq!(page.props["applications"]["total"], 0);
    assert_eq!(browser.stored["applications"], json!({}));

    let errors = browser.errors(
        "POST",
        "/backup",
        json!({ "file": { "name": "notes.txt", "content": "hello" } }),
    );

    assert!(errors["file"].as_str().unwrap().contains("not a Job Tracker backup"));

    let page = browser.submit(
        "POST",
        "/backup",
        json!({ "file": { "name": "backup.json", "content": backup } }),
    );

    assert_eq!(page.toast.as_deref(), Some("Restored 1 application from the backup"));
    assert_eq!(page.props["applications"]["data"][0]["company_name"], "Acme, Inc.");
    assert_eq!(page.props["applications"]["data"][0]["status"], "offer");
}

#[test]
fn what_is_persisted_brings_the_tracker_back_after_a_reload() {
    let mut browser = Browser::new();
    let acme = browser.add("Acme", "applied");

    browser.get(&format!("/applications/{acme}"));
    browser.submit(
        "POST",
        &format!("/applications/{acme}/events"),
        json!({ "kind": "screening", "happened_on": "2026-03-12" }),
    );
    browser.add("Globex", "applied");
    browser.submit("DELETE", &format!("/applications/{}", acme + 1), Value::Null);

    browser.reopen();

    let page = browser.get("/");

    assert_eq!(page.props["applications"]["total"], 1);
    assert_eq!(page.props["applications"]["data"][0]["status"], "screening");
    assert_eq!(page.props["upcoming"][0]["company_name"], "Acme");
    assert_eq!(page.props["upcoming"][0]["kind"], "screening");
}

#[test]
fn sample_data_fills_an_empty_tracker_only() {
    let mut browser = Browser::new();
    let page = browser.submit("POST", "/demo", Value::Null);
    let total = page.props["applications"]["total"].as_i64().unwrap();

    assert!(total >= 10);
    assert_eq!(page.props["sidebar"]["categories"].as_array().unwrap().len(), 3);

    let again = browser.submit("POST", "/demo", Value::Null);

    assert_eq!(again.props["applications"]["total"], total);
}

#[test]
fn unknown_pages_and_records_are_not_found() {
    let mut browser = Browser::new();

    assert!(matches!(
        browser.send("GET", "/nowhere", Value::Null).outcome,
        Outcome::NotFound
    ));
    assert!(matches!(
        browser.send("GET", "/applications/999", Value::Null).outcome,
        Outcome::NotFound
    ));
    assert!(matches!(
        browser
            .send("PUT", "/applications/abc/status", json!({ "status": "offer" }))
            .outcome,
        Outcome::NotFound
    ));
}

#[test]
fn the_page_talks_to_the_backend_in_json() {
    let loaded: Value = serde_json::from_str(&call(
        r#"{"op":"load","data":{"applications":[],"events":[],"categories":[]}}"#,
    ))
    .unwrap();

    assert_eq!(loaded, json!({ "kind": "loaded", "applications": 0 }));

    let created: Value = serde_json::from_str(&call(
        &json!({
            "op": "request",
            "method": "POST",
            "url": "/applications",
            "data": { "company_name": "Acme", "position": "Engineer", "status": "applied" },
            "today": "2026-03-10",
            "now": "2026-03-10T09:00:00Z",
        })
        .to_string(),
    ))
    .unwrap();

    assert_eq!(created["kind"], "redirect");
    assert_eq!(created["to"], "/applications/1");
    assert_eq!(created["toast"], "Acme added");
    assert_eq!(created["changes"]["put"]["applications"][0]["company_name"], "Acme");
    assert_eq!(created["changes"]["counters"]["applications"], 2);

    let page: Value = serde_json::from_str(&call(
        &json!({ "op": "request", "method": "GET", "url": "/applications/1", "today": "2026-03-10", "now": "x" })
            .to_string(),
    ))
    .unwrap();

    assert_eq!(page["kind"], "page");
    assert_eq!(page["component"], "Applications/Show");
    assert_eq!(page["title"], "Acme");

    let broken: Value = serde_json::from_str(&call("not json")).unwrap();

    assert_eq!(broken["kind"], "error");
}

#[test]
fn the_new_application_form_knows_what_is_already_tracked() {
    let mut browser = Browser::new();
    let acme = browser.add("Acme", "rejected");

    let page = browser.get("/applications/create?company_name=Acme");

    assert_eq!(page.component, "Applications/Create");
    assert_eq!(page.props["known"][0]["id"], acme);
    assert_eq!(page.props["known"][0]["company_name"], "Acme");
    assert_eq!(page.props["known"][0]["status"], "rejected");
}

/// Call one of the assistant's tools, as the page does when an assistant asks.
fn tool(browser: &mut Browser, name: &str, arguments: Value) -> (bool, Value, Value) {
    let call = serde_json::from_value(json!({
        "name": name,
        "arguments": arguments,
        "base": "https://tracker.example/#",
        "today": browser.today,
        "now": "2026-03-10T09:00:00Z",
    }))
    .expect("call");
    let answer = json!(browser.app.tool(&call));

    (
        answer["ok"] == json!(true),
        answer["result"].clone(),
        answer["changes"].clone(),
    )
}

#[test]
fn an_assistant_can_add_find_and_update_applications() {
    let mut browser = Browser::new();

    let (ok, added, changes) = tool(
        &mut browser,
        "add_application",
        json!({ "company_name": "Acme", "position": "Engineer", "category": "Remote roles", "notes": "Hello", "starred": true }),
    );

    assert!(ok, "{added}");
    assert_eq!(added["status"], "applied");
    assert_eq!(added["applied_on"], "2026-03-10");
    assert_eq!(added["category"], "Remote roles");
    assert_eq!(added["starred"], true);
    assert_eq!(
        added["url"],
        format!("https://tracker.example/#/applications/{}", added["id"]),
    );
    assert!(
        changes
            .as_array()
            .expect("changes")
            .iter()
            .any(|change| change["put"]["applications"][0]["company_name"] == "Acme"),
        "the page is told what to save",
    );

    let (_, found, _) = tool(
        &mut browser,
        "search_applications",
        json!({ "query": "acme", "category": "remote roles", "status": "active" }),
    );

    assert_eq!(found["total"], 1);
    assert_eq!(found["applications"][0]["id"], added["id"]);
    assert_eq!(found["applications"][0]["category"], "Remote roles");

    let (_, updated, _) = tool(
        &mut browser,
        "update_application",
        json!({ "id": added["id"], "salary": "80k", "notes": "", "starred": false }),
    );

    assert_eq!(updated["company_name"], "Acme");
    assert_eq!(updated["salary"], "80k");
    assert_eq!(updated["notes"], Value::Null);
    assert_eq!(updated["category"], "Remote roles");
    assert_eq!(updated["starred"], false);

    let (_, saved, _) = tool(
        &mut browser,
        "add_application",
        json!({ "company_name": "Globex", "position": "Engineer", "status": "saved" }),
    );

    assert_eq!(saved["applied_on"], Value::Null);
}

#[test]
fn an_assistant_can_log_events_and_read_the_summary() {
    let mut browser = Browser::new();
    let id = browser.add("Acme", "applied");

    let (ok, logged, _) = tool(
        &mut browser,
        "add_timeline_event",
        json!({ "application_id": id, "kind": "technical_interview", "details": "Pairing on a parser" }),
    );

    assert!(ok, "{logged}");
    assert_eq!(logged["event"]["details"], "Pairing on a parser");
    assert_eq!(logged["event"]["date"], "2026-03-10");
    assert_eq!(logged["application"]["status"], "interviewing");
    assert_eq!(logged["application"]["status_changed"], true);

    let (_, described, _) = tool(&mut browser, "get_application", json!({ "id": id }));

    assert!(
        described["timeline"]
            .as_array()
            .expect("timeline")
            .iter()
            .any(|entry| entry["kind"] == "technical_interview")
    );

    let (_, insights, _) = tool(&mut browser, "get_insights", json!({}));

    assert_eq!(insights["totals"]["total"], 1);
    assert_eq!(insights["name"], Value::Null);

    let (_, categories, _) = tool(&mut browser, "list_categories", json!({}));

    assert_eq!(categories["categories"], json!([]));
}

#[test]
fn an_assistant_is_told_what_was_wrong_with_a_call() {
    let mut browser = Browser::new();

    let (ok, message, _) = tool(
        &mut browser,
        "add_application",
        json!({ "company_name": "", "position": "Engineer" }),
    );

    assert!(!ok);
    assert_eq!(message, "The company name field is required.");

    let (ok, message, _) = tool(&mut browser, "search_applications", json!({ "category": "Nowhere" }));

    assert!(!ok);
    assert!(
        message
            .as_str()
            .expect("message")
            .starts_with("There is no category called `Nowhere`.")
    );

    let (ok, message, _) = tool(&mut browser, "get_application", json!({ "id": 99 }));

    assert!(!ok);
    assert!(
        message
            .as_str()
            .expect("message")
            .starts_with("There is no application with the id 99.")
    );

    let (ok, message, _) = tool(&mut browser, "erase_everything", json!({}));

    assert!(!ok);
    assert_eq!(message, "There is no tool called `erase_everything`.");
}

#[test]
fn files_are_attached_by_name_and_kept_by_the_page() {
    let mut browser = Browser::new();
    let acme = browser.add("Acme", "applied");
    let page = format!("/applications/{acme}");
    let attachments = format!("{page}/attachments");

    browser.get(&page);

    let response = browser.send(
        "POST",
        &attachments,
        json!({ "file": { "name": "Sam Doe CV.pdf", "size": 1200 } }),
    );
    let cv = response.changes.attached.expect("an id to keep the file under");

    browser.submit(
        "POST",
        &attachments,
        json!({ "file": { "name": "task.html", "size": 300 }, "kind": "assignment" }),
    );
    browser.reopen();

    let shown = browser.get(&page).props["application"]["attachments"].clone();

    assert_eq!(shown[0]["id"], cv);
    assert_eq!(shown[0]["kind"], "cv");
    assert_eq!(shown[1]["kind"], "assignment");

    let mut opened = |url: String| match browser.send("GET", &url, Value::Null).outcome {
        Outcome::File { mime, open, .. } => (mime, open),
        other => panic!("expected a file, got {other:?}"),
    };

    assert_eq!(opened(format!("/attachments/{cv}")), ("application/pdf", true));
    assert_eq!(
        opened(format!("/attachments/{cv}?download=true")),
        ("application/pdf", false)
    );
    assert_eq!(
        opened(format!("/attachments/{}", cv + 1)),
        ("application/octet-stream", false)
    );

    let changed = browser.submit("PUT", &format!("/attachments/{cv}"), json!({ "kind": "other" }));

    assert_eq!(changed.props["application"]["attachments"][0]["kind"], "other");

    let (_, described, _) = tool(&mut browser, "get_application", json!({ "id": acme }));

    assert_eq!(described["attachments"][0]["name"], "Sam Doe CV.pdf");

    let removed = browser.send("DELETE", &format!("/attachments/{cv}"), Value::Null);

    assert_eq!(removed.changes.delete.attachments, [cv]);

    let deleted = browser.send("DELETE", &page, Value::Null);

    assert_eq!(deleted.changes.delete.attachments, [cv + 1]);
    assert_eq!(browser.stored["attachments"], json!({}));
}

#[test]
fn files_that_are_empty_or_too_large_are_refused() {
    const MEGABYTE: u64 = 1024 * 1024;

    let mut browser = Browser::new();
    let acme = browser.add("Acme", "applied");
    let attachments = format!("/applications/{acme}/attachments");

    for file in [
        Value::Null,
        json!({ "name": "cv.pdf", "size": 0 }),
        json!({ "name": "cv.pdf", "size": 20 * MEGABYTE + 1 }),
    ] {
        let errors = browser.errors("POST", &attachments, json!({ "file": file }));

        assert!(errors["file"].is_string());
    }

    browser.get(&format!("/applications/{acme}"));

    for _ in 0..10 {
        browser.submit(
            "POST",
            &attachments,
            json!({ "file": { "name": "portfolio.zip", "size": 20 * MEGABYTE } }),
        );
    }

    let errors = browser.errors("POST", &attachments, json!({ "file": { "name": "cv.pdf", "size": 1 } }));

    assert!(errors["file"].as_str().unwrap().contains("backup"));
}
