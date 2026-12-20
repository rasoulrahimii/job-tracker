//! Writing every application to one CSV file that spreadsheets, and the importer, can read back.

use crate::{Day, EventKind, Status, WorkMode};

pub const HEADERS: [&str; 17] = [
    "Company",
    "Position",
    "Status",
    "Category",
    "Applied on",
    "Follow up on",
    "Location",
    "Work mode",
    "Visa sponsorship",
    "Salary",
    "Job posting link",
    "Company website",
    "Where you found it",
    "Notes",
    "Cover letter",
    "Job posting text",
    "Timeline",
];

#[derive(Debug, Clone)]
pub struct Entry {
    pub id: i64,
    pub kind: EventKind,
    pub title: Option<String>,
    pub body: Option<String>,
    pub happened_on: Option<Day>,
}

#[derive(Debug, Clone)]
pub struct Row {
    pub company_name: String,
    pub position: String,
    pub status: Status,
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
    pub timeline: Vec<Entry>,
}

pub fn write(rows: impl IntoIterator<Item = Row>) -> Result<Vec<u8>, csv::Error> {
    let mut csv = csv::Writer::from_writer(Vec::new());

    csv.write_record(HEADERS)?;

    for row in rows {
        let date = |day: Option<Day>| day.map(|day| day.to_string()).unwrap_or_default();

        csv.write_record([
            row.company_name,
            row.position,
            row.status.label().to_owned(),
            row.category.unwrap_or_default(),
            date(row.applied_on),
            date(row.follow_up_on),
            row.location.unwrap_or_default(),
            row.work_mode.map(|mode| mode.label().to_owned()).unwrap_or_default(),
            row.visa_sponsorship.unwrap_or_default(),
            row.salary.unwrap_or_default(),
            row.job_url.unwrap_or_default(),
            row.company_website.unwrap_or_default(),
            row.source.unwrap_or_default(),
            row.notes.unwrap_or_default(),
            row.cover_letter.unwrap_or_default(),
            row.job_description.unwrap_or_default(),
            timeline(row.timeline),
        ])?;
    }

    csv.into_inner().map_err(|error| csv::Error::from(error.into_error()))
}

fn timeline(mut entries: Vec<Entry>) -> String {
    entries.sort_by_key(|entry| (entry.happened_on, entry.id));

    entries
        .iter()
        .map(|entry| {
            let date = entry
                .happened_on
                .map(|day| day.to_string())
                .unwrap_or_else(|| "No date".to_owned());
            let detail = [entry.title.as_deref(), entry.body.as_deref()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(": ");

            if detail.is_empty() {
                format!("{date} · {}", entry.kind.label())
            } else {
                format!("{date} · {}: {detail}", entry.kind.label())
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_quoted_and_the_timeline_is_in_date_order() {
        let entry = |id, kind, title: Option<&str>, on: Option<Day>| Entry {
            id,
            kind,
            title: title.map(str::to_owned),
            body: None,
            happened_on: on,
        };

        let csv = write([Row {
            company_name: "Acme, Inc.".into(),
            position: "Engineer".into(),
            status: Status::Offer,
            category: Some("Remote".into()),
            applied_on: Day::new(2026, 3, 1),
            follow_up_on: None,
            location: None,
            work_mode: Some(WorkMode::Onsite),
            visa_sponsorship: None,
            salary: None,
            job_url: None,
            company_website: None,
            source: None,
            notes: Some("Line one\nLine two".into()),
            cover_letter: None,
            job_description: None,
            timeline: vec![
                entry(2, EventKind::Offer, Some("Verbal offer"), Day::new(2026, 3, 20)),
                entry(1, EventKind::Screening, None, Day::new(2026, 3, 5)),
            ],
        }])
        .unwrap();
        let csv = String::from_utf8(csv).unwrap();

        assert!(csv.starts_with("Company,Position,Status,Category"));
        assert!(csv.contains("\"Acme, Inc.\",Engineer,Offer,Remote,2026-03-01,,,On-site"));
        assert!(csv.contains("2026-03-05 · HR / screening call\n2026-03-20 · Offer: Verbal offer"));
    }
}
