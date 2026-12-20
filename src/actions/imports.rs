use std::collections::HashMap;

use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::{self, Date};

use crate::models::{Category, EventKind, JobApplication, Status, TimelineEvent, WorkMode};
use crate::support::spreadsheet::{self, Day, Table};

/// What a spreadsheet column can be imported as: `(key, label)`.
pub const TARGETS: [(&str, &str); 26] = [
    ("skip", "Don't import"),
    ("company_name", "Company"),
    ("position", "Position"),
    ("status", "Status"),
    ("category", "Category"),
    ("applied_on", "Applied on (date)"),
    ("follow_up_on", "Follow up on (date)"),
    ("location", "Location"),
    ("work_mode", "Work mode (remote / hybrid / on-site)"),
    ("visa_sponsorship", "Visa sponsorship"),
    ("salary", "Salary"),
    ("job_url", "Job posting link"),
    ("company_website", "Company website"),
    ("source", "Where you found it"),
    ("notes", "Notes"),
    ("cover_letter", "Cover letter"),
    ("job_description", "Job posting text"),
    ("outcome", "Result / outcome"),
    ("event:contact", "Timeline date: recruiter contact"),
    ("event:screening", "Timeline date: HR / screening call"),
    ("event:assignment", "Timeline date: assignment"),
    ("event:technical_interview", "Timeline date: technical interview"),
    ("event:interview", "Timeline date: interview"),
    ("event:final_interview", "Timeline date: final interview"),
    ("event:offer", "Timeline date: offer"),
    ("event:rejection", "Timeline date: rejection"),
];

pub fn is_target(key: &str) -> bool {
    TARGETS.iter().any(|(target, _)| *target == key)
}

/// Guess what a column holds from its header.
pub fn guess_target(header: &str) -> &'static str {
    let header = header.to_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|needle| header.contains(needle));

    if has(&["location", "city", "country"]) {
        "location"
    } else if has(&["website", "homepage", "company url", "company link"]) {
        "company_website"
    } else if has(&["cover"]) {
        "cover_letter"
    } else if has(&["plain text", "posting text", "description text", "full text"]) {
        "job_description"
    } else if has(&["found", "source", "referr"]) {
        "source"
    } else if has(&["link", "url"]) {
        "job_url"
    } else if has(&["description", "posting"]) {
        "job_description"
    } else if has(&["visa", "sponsor"]) {
        "visa_sponsorship"
    } else if has(&["remote", "hybrid", "on-site", "onsite", "work mode", "workplace"]) {
        "work_mode"
    } else if has(&["salary", "compensation", "pay "]) {
        "salary"
    } else if has(&["approach", "recruiter contact", "first contact"]) {
        "event:contact"
    } else if has(&["hr interview", "screening", "phone screen", "recruiter call"]) {
        "event:screening"
    } else if has(&["technical"]) {
        "event:technical_interview"
    } else if has(&["final"]) {
        "event:final_interview"
    } else if has(&["assignment", "take-home", "take home", "challenge"]) {
        "event:assignment"
    } else if has(&["interview"]) {
        "event:interview"
    } else if has(&["offer"]) {
        "event:offer"
    } else if has(&["reject"]) {
        "event:rejection"
    } else if has(&["result", "outcome"]) {
        "outcome"
    } else if has(&["status", "stage"]) {
        "status"
    } else if has(&["category", "group"]) {
        "category"
    } else if has(&["follow"]) {
        "follow_up_on"
    } else if has(&["position", "title", "role"]) {
        "position"
    } else if has(&["company", "employer", "organisation", "organization"]) {
        "company_name"
    } else if has(&["date", "applied"]) {
        "applied_on"
    } else if has(&["note", "comment", "remark"]) {
        "notes"
    } else {
        "skip"
    }
}

pub fn guess_targets(headers: &[String]) -> Vec<&'static str> {
    headers.iter().map(|header| guess_target(header)).collect()
}

pub struct Options {
    /// The category for rows that don't name their own.
    pub category: Option<Category>,
    /// The status for rows whose status can't be told from the sheet.
    pub default_status: Status,
    /// Mark applications that are still waiting after this many days as "no response".
    pub stale_after_days: Option<u32>,
    /// Read `3/4/2025` as 3 April rather than March 4.
    pub day_first: bool,
    pub skip_duplicates: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub imported: usize,
    pub blank: usize,
    pub duplicates: usize,
}

impl Summary {
    pub fn describe(&self) -> String {
        let mut message = format!(
            "Imported {} application{}",
            self.imported,
            if self.imported == 1 { "" } else { "s" }
        );

        if self.duplicates > 0 {
            message.push_str(&format!(", skipped {} already in the tracker", self.duplicates));
        }

        if self.blank > 0 {
            message.push_str(&format!(", skipped {} without a company", self.blank));
        }

        message
    }
}

pub async fn run(table: &Table, mapping: &[String], options: &Options) -> laravel::Result<Summary> {
    db::transaction(async |_| {
        let mut summary = Summary::default();
        let mut categories: HashMap<String, Category> = HashMap::new();

        for row in &table.rows {
            let Some(draft) = Draft::read(row, mapping, options) else {
                summary.blank += 1;
                continue;
            };

            if options.skip_duplicates && draft.exists().await? {
                summary.duplicates += 1;
                continue;
            }

            let category_id = match &draft.category {
                Some(name) => {
                    if !categories.contains_key(name) {
                        categories.insert(name.clone(), Category::named(name).await?);
                    }

                    categories.get(name).map(|category| category.id)
                }
                None => options.category.as_ref().map(|category| category.id),
            };

            draft.save(category_id).await?;
            summary.imported += 1;
        }

        Ok(summary)
    })
    .await
}

struct Columns<'a> {
    row: &'a [String],
    mapping: &'a [String],
}

impl<'a> Columns<'a> {
    fn cells(&self, target: &str) -> Vec<&'a str> {
        self.mapping
            .iter()
            .zip(self.row)
            .filter(|(mapped, _)| mapped.as_str() == target)
            .filter_map(|(_, cell)| spreadsheet::clean(cell))
            .collect()
    }

    fn text(&self, target: &str, separator: &str) -> Option<String> {
        let joined = self.cells(target).join(separator);

        (!joined.is_empty()).then_some(joined)
    }
}

struct DraftEvent {
    kind: EventKind,
    title: Option<String>,
    body: Option<String>,
    on: Option<Day>,
}

struct Draft {
    company_name: String,
    position: String,
    status: Status,
    category: Option<String>,
    applied_on: Option<Day>,
    follow_up_on: Option<Day>,
    location: Option<String>,
    work_mode: Option<WorkMode>,
    visa_sponsorship: Option<String>,
    salary: Option<String>,
    job_url: Option<String>,
    company_website: Option<String>,
    source: Option<String>,
    notes: Option<String>,
    cover_letter: Option<String>,
    job_description: Option<String>,
    events: Vec<DraftEvent>,
}

impl Draft {
    fn read(row: &[String], mapping: &[String], options: &Options) -> Option<Self> {
        let columns = Columns { row, mapping };
        let cells = |target: &str| columns.cells(target).into_iter();
        let text = |target: &str, separator: &str| columns.text(target, separator);

        let company_name = text("company_name", " / ")?;
        let mut events = Vec::new();

        let mut applied = cells("applied_on").flat_map(|cell| spreadsheet::dates(cell, options.day_first));
        let applied_on = applied.next();

        for day in applied {
            if Some(day) != applied_on && !events.iter().any(|event: &DraftEvent| event.on == Some(day)) {
                events.push(DraftEvent {
                    kind: EventKind::Applied,
                    title: Some("Applied again".to_owned()),
                    body: None,
                    on: Some(day),
                });
            }
        }

        for (target, _) in TARGETS {
            let Some(kind) = target.strip_prefix("event:").and_then(EventKind::from_key) else {
                continue;
            };

            for cell in cells(target) {
                let days = spreadsheet::dates(cell, options.day_first);

                if days.is_empty() {
                    events.push(DraftEvent {
                        kind,
                        title: None,
                        body: Some(cell.to_owned()),
                        on: None,
                    });
                }

                events.extend(days.into_iter().map(|day| DraftEvent {
                    kind,
                    title: None,
                    body: None,
                    on: Some(day),
                }));
            }
        }

        let outcome = text("outcome", "\n\n");
        let outcome_status = outcome
            .as_deref()
            .and_then(spreadsheet::outcome_status)
            .and_then(Status::from_key);

        if let Some(outcome) = outcome {
            let on = spreadsheet::find_date(&outcome, options.day_first, applied_on)
                .filter(|day| applied_on.is_none_or(|applied| *day >= applied && day.year <= applied.year + 2));

            events.push(DraftEvent {
                kind: if outcome_status == Some(Status::Rejected) {
                    EventKind::Rejection
                } else {
                    EventKind::Outcome
                },
                title: None,
                body: Some(outcome),
                on,
            });
        }

        let mut notes: Vec<String> = cells("notes").map(str::to_owned).collect();

        let work_mode_text = text("work_mode", " / ");
        let mut work_mode = work_mode_text.as_deref().and_then(spreadsheet::work_mode);

        if let Some(text) = &work_mode_text
            && !spreadsheet::is_plain_work_mode(text)
        {
            notes.push(format!("Work mode: {}", text.replace('\n', " / ")));
        }

        let mut location = text("location", ", ");

        if let Some(place) = &location {
            work_mode = work_mode.or(spreadsheet::work_mode(place));

            if spreadsheet::is_plain_work_mode(place) {
                location = None;
            }
        }

        let explicit_status = text("status", " ")
            .as_deref()
            .and_then(spreadsheet::status)
            .and_then(Status::from_key);
        let implied_status = events
            .iter()
            .filter_map(|event| event.kind.implied_status())
            .max_by_key(|status| status.stage().unwrap_or(usize::MAX));

        let mut status = explicit_status
            .or(outcome_status)
            .or(implied_status)
            .unwrap_or(options.default_status);

        if explicit_status.is_none()
            && outcome_status.is_none()
            && status.is_active()
            && status != Status::Saved
            && let Some(days) = options.stale_after_days
            && let Some(latest) = events.iter().filter_map(|event| event.on).chain(applied_on).max()
            && date(latest) < laravel::time::today().minus(i64::from(days).days())
        {
            status = Status::NoResponse;
        }

        Some(Self {
            company_name,
            position: text("position", "\n").unwrap_or_else(|| "Not specified".to_owned()),
            status,
            category: text("category", " / "),
            applied_on,
            follow_up_on: cells("follow_up_on")
                .flat_map(|cell| spreadsheet::dates(cell, options.day_first))
                .next(),
            location,
            work_mode: work_mode.and_then(WorkMode::from_key),
            visa_sponsorship: text("visa_sponsorship", "\n"),
            salary: text("salary", "\n"),
            job_url: text("job_url", "\n"),
            company_website: text("company_website", "\n"),
            source: text("source", "\n"),
            notes: (!notes.is_empty()).then(|| notes.join("\n\n")),
            cover_letter: text("cover_letter", "\n\n"),
            job_description: text("job_description", "\n\n"),
            events,
        })
    }

    async fn exists(&self) -> laravel::Result<bool> {
        JobApplication::query()
            .filter(JobApplication::company_name.eq(&self.company_name))
            .filter(JobApplication::position.eq(&self.position))
            .filter(JobApplication::applied_on.eq(self.applied_on.map(date)))
            .exists()
            .await
    }

    async fn save(self, category_id: Option<i64>) -> laravel::Result<()> {
        let application = create!(JobApplication {
            category_id,
            company_name: self.company_name,
            position: self.position,
            status: self.status,
            applied_on: self.applied_on.map(date),
            follow_up_on: self.follow_up_on.map(date),
            location: self.location,
            work_mode: self.work_mode,
            visa_sponsorship: self.visa_sponsorship,
            salary: self.salary,
            job_url: self.job_url,
            company_website: self.company_website,
            source: self.source,
            notes: self.notes,
            cover_letter: self.cover_letter,
            job_description: self.job_description,
        })
        .await?;

        for event in self.events {
            create!(TimelineEvent {
                job_application_id: application.id,
                kind: event.kind,
                title: event.title,
                body: event.body,
                happened_on: event.on.map(date),
            })
            .await?;
        }

        Ok(())
    }
}

fn date(day: Day) -> Date {
    civil::date(
        i16::try_from(day.year).unwrap_or(i16::MAX),
        day.month.cast_signed(),
        day.day.cast_signed(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_spreadsheet_headers_are_recognised() {
        for (header, target) in [
            ("Company Name", "company_name"),
            ("Date I've applied", "applied_on"),
            ("Company Location", "location"),
            ("Visa Sponsorship", "visa_sponsorship"),
            ("Remote/Hybrid/On-site", "work_mode"),
            ("Job description link", "job_url"),
            ("Website", "company_website"),
            ("Where I found the job ad", "source"),
            ("Salary Range", "salary"),
            ("Position Name", "position"),
            ("Notes", "notes"),
            ("Cover letter", "cover_letter"),
            ("Job Posting Plain Text", "job_description"),
            ("Result", "outcome"),
            ("First approached", "event:contact"),
            ("HR interview", "event:screening"),
            ("Technical Interview", "event:technical_interview"),
            ("Final Interview", "event:final_interview"),
            ("Status", "status"),
            ("Job Title", "position"),
            ("Something else", "skip"),
        ] {
            assert_eq!(guess_target(header), target, "{header}");
        }
    }

    #[test]
    fn every_guess_is_a_known_target() {
        assert!(TARGETS.iter().all(|(key, _)| is_target(key)));
        assert!(is_target(guess_target("Interview")));
    }
}
