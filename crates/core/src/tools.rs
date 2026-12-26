//! The tools an assistant gets for working with the tracker. The server offers them over MCP and the
//! browser build offers them from the page, so both describe them with the same names and arguments.

use serde_json::{Value, json};

use crate::{EventKind, Status, WorkMode};

/// What the assistant is told about the tracker before it uses a tool.
pub const INSTRUCTIONS: &str = "Job Tracker holds the user's job applications: where they applied, each application's \
status, and a timeline of interviews, assignments, offers and rejections. Search before adding, so the same \
application isn't recorded twice. Record what happens to an application as timeline events: an interview or a \
rejection moves the status forward by itself. Dates are written as YYYY-MM-DD.";

pub const NAMES: [&str; 7] = [
    "search_applications",
    "get_application",
    "add_application",
    "update_application",
    "add_timeline_event",
    "list_categories",
    "get_insights",
];

pub fn exists(name: &str) -> bool {
    NAMES.contains(&name)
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
            "description": "Everything about one application: all its fields, its notes, cover letter and job posting, its timeline, and the names of the files attached to it.",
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
