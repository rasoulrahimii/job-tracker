//! Turning spreadsheet rows into applications and timeline entries.

use crate::spreadsheet;
use crate::{Day, EventKind, Status, WorkMode};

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

/// How to read the rows of a sheet.
#[derive(Debug, Clone, Copy)]
pub struct Reading {
    /// The status for rows whose status can't be told from the sheet.
    pub default_status: Status,
    /// Mark applications that are still waiting after this many days as "no response".
    pub stale_after_days: Option<u32>,
    /// Read `3/4/2025` as 3 April rather than March 4.
    pub day_first: bool,
    pub today: Day,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftEvent {
    pub kind: EventKind,
    pub title: Option<String>,
    pub body: Option<String>,
    pub on: Option<Day>,
}

/// One spreadsheet row, read and normalized, ready to be stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    pub company_name: String,
    pub position: String,
    pub status: Status,
    /// The category this row names for itself, if the sheet has a category column.
    pub category: Option<String>,
    pub applied_on: Option<Day>,
    pub follow_up_on: Option<Day>,
    pub location: Option<String>,
    pub work_mode: Option<WorkMode>,
    pub visa_sponsorship: Option<String>,
    pub salary: Option<String>,
    pub job_url: Option<String>,
    pub company_website: Option<String>,
    pub source: Option<String>,
    pub notes: Option<String>,
    pub cover_letter: Option<String>,
    pub job_description: Option<String>,
    pub events: Vec<DraftEvent>,
}

impl Draft {
    /// Read one row. `mapping` holds a target key for each column. Rows without a company are skipped.
    pub fn read(row: &[String], mapping: &[String], reading: &Reading) -> Option<Self> {
        let columns = Columns { row, mapping };
        let cells = |target: &str| columns.cells(target).into_iter();
        let text = |target: &str, separator: &str| columns.text(target, separator);

        let company_name = text("company_name", " / ")?;
        let mut events = Vec::new();

        let mut applied = cells("applied_on").flat_map(|cell| spreadsheet::dates(cell, reading.day_first));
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
                let days = spreadsheet::dates(cell, reading.day_first);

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
            let on = spreadsheet::find_date(&outcome, reading.day_first, applied_on)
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
            .unwrap_or(reading.default_status);

        if explicit_status.is_none()
            && outcome_status.is_none()
            && status.is_active()
            && status != Status::Saved
            && let Some(days) = reading.stale_after_days
            && let Some(latest) = events.iter().filter_map(|event| event.on).chain(applied_on).max()
            && latest < reading.today.minus_days(i64::from(days))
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
                .flat_map(|cell| spreadsheet::dates(cell, reading.day_first))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spreadsheet::Table;

    fn reading(today: (i32, u8, u8), stale_after_days: Option<u32>) -> Reading {
        Reading {
            default_status: Status::Applied,
            stale_after_days,
            day_first: false,
            today: Day::new(today.0, today.1, today.2).unwrap(),
        }
    }

    fn drafts(sheet: &str, reading: &Reading) -> Vec<Draft> {
        let table = Table::read(sheet.as_bytes()).unwrap();
        let mapping: Vec<String> = guess_targets(&table.headers).into_iter().map(str::to_owned).collect();

        table
            .rows
            .iter()
            .filter_map(|row| Draft::read(row, &mapping, reading))
            .collect()
    }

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

    #[test]
    fn a_row_becomes_an_application_with_its_timeline() {
        let sheet = "Company,Applied,Location,Position,HR interview,Result\n\
                     Acme,\"Apr 11, 2024\nJul 13, 2024\",Remote,Engineer,\"Apr 20, 2024\",Rejected on May 2\n\
                     ,,,Nobody,,\n";
        let drafts = drafts(sheet, &reading((2024, 6, 1), None));

        assert_eq!(drafts.len(), 1);

        let acme = &drafts[0];

        assert_eq!(acme.status, Status::Rejected);
        assert_eq!(acme.work_mode, Some(WorkMode::Remote));
        assert_eq!(acme.location, None);
        assert_eq!(acme.applied_on, Day::new(2024, 4, 11));
        assert_eq!(
            acme.events
                .iter()
                .map(|event| (event.kind, event.on))
                .collect::<Vec<_>>(),
            [
                (EventKind::Applied, Day::new(2024, 7, 13)),
                (EventKind::Screening, Day::new(2024, 4, 20)),
                (EventKind::Rejection, Day::new(2024, 5, 2)),
            ]
        );
    }

    #[test]
    fn applications_left_waiting_too_long_become_no_response() {
        let sheet = "Company,Applied\nAcme,2024-05-01\nGlobex,2024-11-20\n";
        let drafts = drafts(sheet, &reading((2024, 12, 1), Some(60)));

        assert_eq!(drafts[0].status, Status::NoResponse);
        assert_eq!(drafts[1].status, Status::Applied);
    }
}
