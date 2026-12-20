//! Made-up applications, so a new tracker has something to click around in.

use crate::{Day, EventKind, Status, WorkMode};

#[derive(Debug, Clone)]
pub struct Entry {
    pub kind: EventKind,
    pub title: Option<&'static str>,
    pub body: Option<&'static str>,
    pub happened_on: Day,
}

#[derive(Debug, Clone)]
pub struct Sample {
    pub category: &'static str,
    pub company_name: &'static str,
    pub position: &'static str,
    pub status: Status,
    pub starred: bool,
    pub location: Option<&'static str>,
    pub work_mode: Option<WorkMode>,
    pub salary: Option<&'static str>,
    pub job_url: Option<&'static str>,
    pub company_website: Option<&'static str>,
    pub source: Option<&'static str>,
    pub applied_on: Option<Day>,
    pub follow_up_on: Option<Day>,
    pub notes: Option<&'static str>,
    pub cover_letter: Option<&'static str>,
    pub job_description: Option<&'static str>,
    pub timeline: Vec<Entry>,
}

pub const CATEGORIES: [&str; 2] = ["Remote roles", "Lisbon and Porto"];

/// A believable job search, dated relative to `today` so it always looks current.
pub fn samples(today: Day) -> Vec<Sample> {
    let [remote, local] = CATEGORIES;
    let ago = |days: i64| today.minus_days(days);
    let entry = |kind, days: i64, title, body| Entry {
        kind,
        title,
        body,
        happened_on: ago(days),
    };

    let plain = |category, company_name, position, status, work_mode, applied: i64| Sample {
        category,
        company_name,
        position,
        status,
        starred: false,
        location: None,
        work_mode: Some(work_mode),
        salary: None,
        job_url: None,
        company_website: None,
        source: None,
        applied_on: Some(ago(applied)),
        follow_up_on: None,
        notes: None,
        cover_letter: None,
        job_description: None,
        timeline: Vec::new(),
    };

    vec![
        Sample {
            starred: true,
            location: Some("Berlin, Germany"),
            salary: Some("€85k–100k · I asked for 95k"),
            job_url: Some("https://example.com/careers/senior-backend-engineer"),
            company_website: Some("https://example.com"),
            source: Some("https://www.linkedin.com/jobs/"),
            follow_up_on: Some(ago(-2)),
            notes: Some("Referred by a former colleague. The team owns the fleet-scheduling API."),
            cover_letter: Some("Hi Acme team,\n\nScheduling problems are my favourite kind of problem…"),
            job_description: Some("We are looking for a senior backend engineer to own our scheduling services."),
            timeline: vec![
                entry(
                    EventKind::Screening,
                    17,
                    Some("Intro call with the recruiter"),
                    Some("Talked about the team and the salary range. They move fast."),
                ),
                entry(
                    EventKind::Assignment,
                    12,
                    Some("Take-home: rate limiter"),
                    Some("Four hours, in any language. Sent it back the next day."),
                ),
                entry(
                    EventKind::TechnicalInterview,
                    5,
                    None,
                    Some("Walked through the take-home, then a system design question about retries."),
                ),
                entry(EventKind::FinalInterview, -3, Some("Final round with the CTO"), None),
            ],
            ..plain(
                remote,
                "Acme Robotics",
                "Senior Backend Engineer",
                Status::Interviewing,
                WorkMode::Remote,
                24,
            )
        },
        Sample {
            location: Some("London, UK"),
            salary: Some("£95k + equity"),
            source: Some("Company careers page"),
            timeline: vec![
                entry(EventKind::Screening, 35, None, None),
                entry(
                    EventKind::TechnicalInterview,
                    27,
                    None,
                    Some("Live coding: idempotent payment retries."),
                ),
                entry(EventKind::FinalInterview, 15, None, None),
                entry(
                    EventKind::Offer,
                    4,
                    Some("Verbal offer"),
                    Some("Written offer promised this week. Answer needed within ten days."),
                ),
            ],
            ..plain(
                remote,
                "Globex",
                "Staff Engineer, Payments",
                Status::Offer,
                WorkMode::Remote,
                41,
            )
        },
        Sample {
            location: Some("Porto, Portugal"),
            timeline: vec![
                entry(EventKind::Screening, 52, None, None),
                entry(
                    EventKind::Rejection,
                    45,
                    None,
                    Some("They wanted someone with more front-end experience."),
                ),
            ],
            ..plain(
                local,
                "Initech",
                "PHP Developer",
                Status::Rejected,
                WorkMode::Hybrid,
                60,
            )
        },
        plain(
            remote,
            "Hooli",
            "Software Engineer, Infrastructure",
            Status::Applied,
            WorkMode::Remote,
            3,
        ),
        plain(
            remote,
            "Umbrella Health",
            "Backend Engineer",
            Status::Applied,
            WorkMode::Remote,
            6,
        ),
        plain(
            local,
            "Stark Logistics",
            "Senior Software Engineer",
            Status::Screening,
            WorkMode::Hybrid,
            9,
        ),
        plain(
            remote,
            "Wayne Analytics",
            "Data Platform Engineer",
            Status::Assessment,
            WorkMode::Remote,
            13,
        ),
        plain(
            local,
            "Soylent Foods",
            "Full-Stack Developer",
            Status::NoResponse,
            WorkMode::Onsite,
            75,
        ),
        plain(
            remote,
            "Wonka Labs",
            "Laravel Developer",
            Status::NoResponse,
            WorkMode::Remote,
            90,
        ),
        plain(
            local,
            "Tyrell Systems",
            "Senior PHP Engineer",
            Status::Withdrawn,
            WorkMode::Hybrid,
            50,
        ),
        plain(
            remote,
            "Cyberdyne",
            "Platform Engineer",
            Status::Rejected,
            WorkMode::Remote,
            33,
        ),
        Sample {
            location: Some("Lisbon, Portugal"),
            applied_on: None,
            notes: Some("Closes at the end of the month. Tailor the CV first."),
            ..plain(
                local,
                "Oscorp",
                "Engineering Manager",
                Status::Saved,
                WorkMode::Hybrid,
                0,
            )
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_cover_the_pipeline_and_use_known_categories() {
        let samples = samples(Day::new(2026, 3, 10).unwrap());

        assert!(samples.len() >= 10);
        assert!(samples.iter().all(|sample| CATEGORIES.contains(&sample.category)));
        assert!(samples.iter().any(|sample| sample.status == Status::Offer));
        assert!(samples.iter().any(|sample| !sample.timeline.is_empty()));
    }
}
