//! The numbers behind the insights page.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Serialize;

use crate::{Day, EventKind, Status, WorkMode};

/// What the insights need to know about one application.
#[derive(Debug, Clone)]
pub struct Fact {
    pub id: i64,
    pub status: Status,
    pub category_id: Option<i64>,
    pub work_mode: Option<WorkMode>,
    pub source: Option<String>,
    pub applied_on: Option<Day>,
}

#[derive(Debug, Clone)]
pub struct CategoryName {
    pub id: i64,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Count {
    pub key: String,
    pub label: String,
    pub count: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Totals {
    pub total: usize,
    pub sent: usize,
    pub active: usize,
    pub heard_back: usize,
    pub interviewed: usize,
    pub offers: usize,
    pub rejected: usize,
    pub no_response: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CategoryStats {
    pub id: Option<i64>,
    pub name: String,
    pub color: String,
    pub total: usize,
    pub active: usize,
    pub interviewed: usize,
    pub offers: usize,
    pub rejected: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Insights {
    pub totals: Totals,
    pub funnel: Vec<Count>,
    pub statuses: Vec<Count>,
    pub months: Vec<Count>,
    pub categories: Vec<CategoryStats>,
    pub work_modes: Vec<Count>,
    pub sources: Vec<Count>,
}

/// Summarise a job search. `events` pairs an application's id with the kind of each of its timeline entries;
/// how far an application got is judged from its status and from what its timeline records.
pub fn compute(facts: &[Fact], events: &[(i64, EventKind)], categories: &[CategoryName]) -> Insights {
    let mut kinds: HashMap<i64, HashSet<EventKind>> = HashMap::new();

    for (application, kind) in events {
        kinds.entry(*application).or_default().insert(*kind);
    }

    let reached = |fact: &Fact, statuses: &[Status], events: &[EventKind]| {
        statuses.contains(&fact.status)
            || kinds
                .get(&fact.id)
                .is_some_and(|kinds| events.iter().any(|kind| kinds.contains(kind)))
    };

    let heard_back = |fact: &Fact| {
        reached(
            fact,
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
    let screened = |fact: &Fact| {
        reached(
            fact,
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
    let interviewed = |fact: &Fact| {
        reached(
            fact,
            &[Status::Interviewing, Status::Offer, Status::Accepted],
            &[
                EventKind::TechnicalInterview,
                EventKind::Interview,
                EventKind::FinalInterview,
                EventKind::Offer,
            ],
        )
    };
    let offered = |fact: &Fact| reached(fact, &[Status::Offer, Status::Accepted], &[EventKind::Offer]);

    let sent: Vec<&Fact> = facts.iter().filter(|fact| fact.status != Status::Saved).collect();
    let count = |test: &dyn Fn(&Fact) -> bool| sent.iter().filter(|fact| test(fact)).count();

    let totals = Totals {
        total: facts.len(),
        sent: sent.len(),
        active: facts.iter().filter(|fact| fact.status.is_active()).count(),
        heard_back: count(&heard_back),
        interviewed: count(&interviewed),
        offers: count(&offered),
        rejected: count(&|fact| fact.status == Status::Rejected),
        no_response: count(&|fact| fact.status == Status::NoResponse),
    };

    let step = |key: &str, label: &str, count: usize| Count {
        key: key.to_owned(),
        label: label.to_owned(),
        count,
    };

    let funnel = vec![
        step("sent", "Applications sent", totals.sent),
        step("heard_back", "Heard back", totals.heard_back),
        step("screened", "Screening or assessment", count(&screened)),
        step("interviewed", "Interviews", totals.interviewed),
        step("offers", "Offers", totals.offers),
    ];

    let statuses = Status::ALL
        .into_iter()
        .map(|status| {
            step(
                status.key(),
                status.label(),
                facts.iter().filter(|fact| fact.status == status).count(),
            )
        })
        .collect();

    let mut by_month: BTreeMap<(i32, u8), usize> = BTreeMap::new();

    for day in facts.iter().filter_map(|fact| fact.applied_on) {
        *by_month.entry((day.year, day.month)).or_default() += 1;
    }

    let months = with_quiet_months(&by_month)
        .into_iter()
        .enumerate()
        .map(|(index, (month, count))| match month {
            Some((year, month)) => {
                let key = format!("{year:04}-{month:02}");

                Count {
                    label: key.clone(),
                    key,
                    count,
                }
            }
            None => step(&format!("gap-{index}"), "gap", count),
        })
        .collect();

    let mut stats: Vec<CategoryStats> = categories
        .iter()
        .map(|category| CategoryStats {
            id: Some(category.id),
            name: category.name.clone(),
            color: category.color.clone(),
            ..Default::default()
        })
        .collect();

    stats.push(CategoryStats {
        name: "No category".into(),
        color: "zinc".into(),
        ..Default::default()
    });

    for fact in facts {
        if let Some(stats) = stats.iter_mut().find(|stats| stats.id == fact.category_id) {
            stats.total += 1;
            stats.active += usize::from(fact.status.is_active());
            stats.interviewed += usize::from(interviewed(fact));
            stats.offers += usize::from(offered(fact));
            stats.rejected += usize::from(fact.status == Status::Rejected);
        }
    }

    stats.retain(|stats| stats.total > 0 || stats.id.is_some());

    let mut work_modes: Vec<Count> = WorkMode::ALL
        .into_iter()
        .map(|mode| {
            step(
                mode.key(),
                mode.label(),
                facts.iter().filter(|fact| fact.work_mode == Some(mode)).count(),
            )
        })
        .collect();

    work_modes.push(step(
        "unknown",
        "Not specified",
        facts.iter().filter(|fact| fact.work_mode.is_none()).count(),
    ));

    let mut by_source: HashMap<String, usize> = HashMap::new();

    for source in facts.iter().filter_map(|fact| fact.source.as_deref()) {
        *by_source.entry(source_name(source)).or_default() += 1;
    }

    let mut sources: Vec<Count> = by_source
        .into_iter()
        .map(|(label, count)| step(&label, &label, count))
        .collect();

    sources.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.label.cmp(&b.label)));
    sources.truncate(8);

    Insights {
        totals,
        funnel,
        statuses,
        months,
        categories: stats,
        work_modes,
        sources,
    }
}

/// Every month with applications, in order. Short quiet stretches are filled with empty months so the chart
/// keeps its rhythm; a stretch longer than `LONGEST_FILLED_GAP` collapses into a single gap marker.
fn with_quiet_months(months: &BTreeMap<(i32, u8), usize>) -> Vec<(Option<(i32, u8)>, usize)> {
    const LONGEST_FILLED_GAP: usize = 2;

    let next = |month: (i32, u8)| {
        if month.1 == 12 {
            (month.0 + 1, 1)
        } else {
            (month.0, month.1 + 1)
        }
    };

    let mut all = Vec::new();
    let mut previous: Option<(i32, u8)> = None;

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

/// Group "where I found it" values: links collapse to their site, anything else is kept short.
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

    fn fact(id: i64, status: Status) -> Fact {
        Fact {
            id,
            status,
            category_id: None,
            work_mode: None,
            source: None,
            applied_on: None,
        }
    }

    #[test]
    fn progress_is_judged_from_status_and_timeline() {
        let facts = [
            fact(1, Status::Applied),
            fact(2, Status::Rejected),
            fact(3, Status::Offer),
            fact(4, Status::Saved),
            fact(5, Status::NoResponse),
        ];
        let events = [(5, EventKind::TechnicalInterview)];

        let insights = compute(&facts, &events, &[]);

        assert_eq!(
            insights.totals,
            Totals {
                total: 5,
                sent: 4,
                active: 3,
                heard_back: 3,
                interviewed: 2,
                offers: 1,
                rejected: 1,
                no_response: 1,
            }
        );
        assert_eq!(
            insights.funnel.iter().map(|step| step.count).collect::<Vec<_>>(),
            [4, 3, 2, 2, 1]
        );
    }

    #[test]
    fn categories_are_broken_down_and_empty_leftovers_dropped() {
        let categories = [CategoryName {
            id: 7,
            name: "Remote".into(),
            color: "sky".into(),
        }];
        let facts = [Fact {
            category_id: Some(7),
            ..fact(1, Status::Interviewing)
        }];

        let insights = compute(&facts, &[], &categories);

        assert_eq!(insights.categories.len(), 1);
        assert_eq!(insights.categories[0].name, "Remote");
        assert_eq!(
            (insights.categories[0].total, insights.categories[0].interviewed),
            (1, 1)
        );
    }

    #[test]
    fn sources_are_grouped_by_site() {
        assert_eq!(source_name("https://www.Example.com/jobs/123?ref=1"), "example.com");
        assert_eq!(source_name("A friend's referral"), "A friend's referral");
    }

    #[test]
    fn short_quiet_stretches_are_filled_and_long_ones_collapse() {
        let months = BTreeMap::from([((2024, 11), 2), ((2025, 2), 1), ((2026, 9), 3)]);

        assert_eq!(
            with_quiet_months(&months),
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
