use std::collections::{BTreeMap, HashMap, HashSet};

use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{Category, EventKind, Status, TimelineEvent, WorkMode};

#[derive(db::FromRow)]
struct Row {
    id: i64,
    status: String,
    category_id: Option<i64>,
    work_mode: Option<String>,
    source: Option<String>,
    applied_on: Option<Date>,
}

#[derive(Serialize)]
struct Count {
    key: String,
    label: String,
    count: usize,
}

#[derive(Serialize, Default)]
struct CategoryStats {
    id: Option<i64>,
    name: String,
    color: String,
    total: usize,
    active: usize,
    interviewed: usize,
    offers: usize,
    rejected: usize,
}

#[derive(Serialize)]
struct Activity {
    id: i64,
    kind: &'static str,
    title: Option<String>,
    happened_on: Option<Date>,
    application_id: i64,
    company_name: String,
}

pub async fn show() -> laravel::Result<Page> {
    let rows: Vec<Row> = db::table("job_applications")
        .select(["id", "status", "category_id", "work_mode", "source", "applied_on"])
        .get()
        .await?;

    let events: Vec<(i64, String)> = db::table("timeline_events")
        .select(["job_application_id", "kind"])
        .get()
        .await?;

    let mut kinds: HashMap<i64, HashSet<EventKind>> = HashMap::new();

    for (application, kind) in events {
        if let Some(kind) = EventKind::from_key(&kind) {
            kinds.entry(application).or_default().insert(kind);
        }
    }

    let reached = |row: &Row, statuses: &[Status], events: &[EventKind]| {
        Status::from_key(&row.status).is_some_and(|status| statuses.contains(&status))
            || kinds
                .get(&row.id)
                .is_some_and(|kinds| events.iter().any(|kind| kinds.contains(kind)))
    };

    let heard_back = |row: &Row| {
        reached(
            row,
            &[
                Status::Screening,
                Status::Assessment,
                Status::Interviewing,
                Status::Offer,
                Status::Accepted,
                Status::Rejected,
            ],
            &[
                EventKind::Contact,
                EventKind::Screening,
                EventKind::Assignment,
                EventKind::TechnicalInterview,
                EventKind::Interview,
                EventKind::FinalInterview,
                EventKind::Offer,
                EventKind::Rejection,
            ],
        )
    };
    let screened = |row: &Row| {
        reached(
            row,
            &[
                Status::Screening,
                Status::Assessment,
                Status::Interviewing,
                Status::Offer,
                Status::Accepted,
            ],
            &[
                EventKind::Screening,
                EventKind::Assignment,
                EventKind::TechnicalInterview,
                EventKind::Interview,
                EventKind::FinalInterview,
                EventKind::Offer,
            ],
        )
    };
    let interviewed = |row: &Row| {
        reached(
            row,
            &[Status::Interviewing, Status::Offer, Status::Accepted],
            &[
                EventKind::TechnicalInterview,
                EventKind::Interview,
                EventKind::FinalInterview,
                EventKind::Offer,
            ],
        )
    };
    let offered = |row: &Row| reached(row, &[Status::Offer, Status::Accepted], &[EventKind::Offer]);
    let is = |row: &Row, status: Status| row.status == status.key();
    let active = |row: &Row| Status::from_key(&row.status).is_some_and(Status::is_active);

    let sent: Vec<&Row> = rows.iter().filter(|row| !is(row, Status::Saved)).collect();
    let count = |test: &dyn Fn(&Row) -> bool| sent.iter().filter(|row| test(row)).count();

    let totals = serde_json::json!({
        "total": rows.len(),
        "sent": sent.len(),
        "active": rows.iter().filter(|row| active(row)).count(),
        "heard_back": count(&heard_back),
        "interviewed": count(&interviewed),
        "offers": count(&offered),
        "rejected": count(&|row| is(row, Status::Rejected)),
        "no_response": count(&|row| is(row, Status::NoResponse)),
    });

    let funnel = vec![
        Count {
            key: "sent".into(),
            label: "Applications sent".into(),
            count: sent.len(),
        },
        Count {
            key: "heard_back".into(),
            label: "Heard back".into(),
            count: count(&heard_back),
        },
        Count {
            key: "screened".into(),
            label: "Screening or assessment".into(),
            count: count(&screened),
        },
        Count {
            key: "interviewed".into(),
            label: "Interviews".into(),
            count: count(&interviewed),
        },
        Count {
            key: "offers".into(),
            label: "Offers".into(),
            count: count(&offered),
        },
    ];

    let statuses: Vec<Count> = Status::ALL
        .into_iter()
        .map(|status| Count {
            key: status.key().into(),
            label: status.label().into(),
            count: rows.iter().filter(|row| is(row, status)).count(),
        })
        .collect();

    let mut months: BTreeMap<(i16, i8), usize> = BTreeMap::new();

    for date in rows.iter().filter_map(|row| row.applied_on) {
        *months.entry((date.year(), date.month())).or_default() += 1;
    }

    let months: Vec<Count> = filled(&months)
        .into_iter()
        .enumerate()
        .map(|(index, (month, count))| match month {
            Some((year, month)) => Count {
                key: format!("{year:04}-{month:02}"),
                label: format!("{year:04}-{month:02}"),
                count,
            },
            None => Count {
                key: format!("gap-{index}"),
                label: "gap".into(),
                count,
            },
        })
        .collect();

    let mut categories: Vec<CategoryStats> = Category::ordered()
        .await?
        .into_iter()
        .map(|category| CategoryStats {
            id: Some(category.id),
            name: category.name,
            color: category.color,
            ..Default::default()
        })
        .collect();

    categories.push(CategoryStats {
        id: None,
        name: "No category".into(),
        color: "zinc".into(),
        ..Default::default()
    });

    for row in &rows {
        if let Some(stats) = categories.iter_mut().find(|stats| stats.id == row.category_id) {
            stats.total += 1;
            stats.active += usize::from(active(row));
            stats.interviewed += usize::from(interviewed(row));
            stats.offers += usize::from(offered(row));
            stats.rejected += usize::from(is(row, Status::Rejected));
        }
    }

    categories.retain(|stats| stats.total > 0 || stats.id.is_some());

    let mut work_modes: Vec<Count> = [WorkMode::Remote, WorkMode::Hybrid, WorkMode::Onsite]
        .into_iter()
        .map(|mode| Count {
            key: mode.key().into(),
            label: mode.label().into(),
            count: rows
                .iter()
                .filter(|row| row.work_mode.as_deref() == Some(mode.key()))
                .count(),
        })
        .collect();

    work_modes.push(Count {
        key: "unknown".into(),
        label: "Not specified".into(),
        count: rows.iter().filter(|row| row.work_mode.is_none()).count(),
    });

    let mut by_source: HashMap<String, usize> = HashMap::new();

    for source in rows.iter().filter_map(|row| row.source.as_deref()) {
        *by_source.entry(source_name(source)).or_default() += 1;
    }

    let mut sources: Vec<Count> = by_source
        .into_iter()
        .map(|(label, count)| Count {
            key: label.clone(),
            label,
            count,
        })
        .collect();

    sources.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.label.cmp(&b.label)));
    sources.truncate(8);

    let recent: Vec<Activity> = TimelineEvent::query()
        .filter(TimelineEvent::happened_on.le(laravel::time::today()))
        .with(TimelineEvent::job_application)
        .order_by(TimelineEvent::happened_on.desc())
        .order_by(TimelineEvent::id.desc())
        .limit(10)
        .get()
        .await?
        .into_iter()
        .map(|event| Activity {
            id: event.id,
            kind: event.kind.key(),
            title: event.title.clone(),
            happened_on: event.happened_on,
            application_id: event.job_application_id,
            company_name: event.job_application.company_name.clone(),
        })
        .collect();

    head::merge(Head::new().title("Insights"));

    Ok(inertia::render(
        "Insights",
        props! { totals, funnel, statuses, months, categories, work_modes, sources, recent },
    ))
}

/// Every month with applications, in order. Short quiet stretches are filled with empty months so the chart
/// keeps its rhythm; a stretch longer than `LONGEST_FILLED_GAP` collapses into a single gap marker.
fn filled(months: &BTreeMap<(i16, i8), usize>) -> Vec<(Option<(i16, i8)>, usize)> {
    const LONGEST_FILLED_GAP: usize = 2;

    let next = |month: (i16, i8)| {
        if month.1 == 12 {
            (month.0 + 1, 1)
        } else {
            (month.0, month.1 + 1)
        }
    };

    let mut all = Vec::new();
    let mut previous: Option<(i16, i8)> = None;

    for (&month, &count) in months {
        if let Some(previous) = previous {
            let mut quiet = Vec::new();
            let mut cursor = next(previous);

            while cursor < month {
                quiet.push((Some(cursor), 0));
                cursor = next(cursor);
            }

            if quiet.len() > LONGEST_FILLED_GAP {
                all.push((None, 0));
            } else {
                all.extend(quiet);
            }
        }

        all.push((Some(month), count));
        previous = Some(month);
    }

    all
}

fn source_name(source: &str) -> String {
    let first = source.lines().next().unwrap_or(source).trim();

    let Some(rest) = first.strip_prefix("https://").or_else(|| first.strip_prefix("http://")) else {
        return first.chars().take(40).collect();
    };

    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);

    host.strip_prefix("www.").unwrap_or(host).to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_are_grouped_by_site() {
        assert_eq!(source_name("https://www.Example.com/jobs/123?ref=1"), "example.com");
        assert_eq!(source_name("A friend's referral"), "A friend's referral");
    }

    #[test]
    fn short_quiet_stretches_are_filled_and_long_ones_collapse() {
        let months = BTreeMap::from([((2024, 11), 2), ((2025, 2), 1), ((2026, 9), 3)]);

        assert_eq!(
            filled(&months),
            [
                (Some((2024, 11)), 2),
                (Some((2024, 12)), 0),
                (Some((2025, 1)), 0),
                (Some((2025, 2)), 1),
                (None, 0),
                (Some((2026, 9)), 3),
            ]
        );
    }
}
