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
    pub visa_sponsorship: Option<&'static str>,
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

pub const CATEGORIES: [&str; 3] = ["Remote roles", "Relocation", "Dream companies"];

/// A believable job search, dated relative to `today` so it always looks current.
pub fn samples(today: Day) -> Vec<Sample> {
    let [remote, relocation, dream] = CATEGORIES;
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
        visa_sponsorship: None,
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
            visa_sponsorship: Some("EU Blue Card supported"),
            job_url: Some("https://example.com/careers/senior-backend-engineer"),
            company_website: Some("https://example.com"),
            source: Some("https://www.linkedin.com/jobs/"),
            notes: Some("Referred by a former colleague. The team owns the fleet-scheduling API."),
            cover_letter: Some("Hi Acme team,\n\nScheduling problems are my favourite kind of problem…"),
            job_description: Some(
                "We are looking for a senior backend engineer to own our scheduling services.\n\n- Design APIs used by 4,000 robots\n- Rust, PostgreSQL and a little Python\n- One week of on-call in six",
            ),
            follow_up_on: Some(ago(-2)),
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
                dream,
                "Acme Robotics",
                "Senior Backend Engineer",
                Status::Interviewing,
                WorkMode::Remote,
                24,
            )
        },
        Sample {
            starred: true,
            location: Some("London, UK"),
            salary: Some("£95k + equity"),
            source: Some("Company careers page"),
            notes: Some("Ask about the equity cliff and the learning budget before answering."),
            follow_up_on: Some(ago(-4)),
            timeline: vec![
                entry(EventKind::Screening, 35, None, None),
                entry(
                    EventKind::TechnicalInterview,
                    27,
                    None,
                    Some("Live coding: idempotent payment retries."),
                ),
                entry(
                    EventKind::FinalInterview,
                    15,
                    None,
                    Some("Met the two people I would work with most. Good questions both ways."),
                ),
                entry(
                    EventKind::Offer,
                    4,
                    Some("Written offer"),
                    Some("£95k, equity over four years. Answer due within ten days."),
                ),
            ],
            ..plain(
                dream,
                "Globex",
                "Staff Engineer, Payments",
                Status::Offer,
                WorkMode::Remote,
                41,
            )
        },
        Sample {
            location: Some("Amsterdam, Netherlands"),
            salary: Some("€105k"),
            visa_sponsorship: Some("Relocation package"),
            source: Some("Referral"),
            timeline: vec![
                entry(EventKind::Screening, 141, None, None),
                entry(EventKind::Interview, 130, None, None),
                entry(EventKind::Offer, 118, None, None),
                entry(
                    EventKind::Outcome,
                    112,
                    Some("Accepted a six-month contract"),
                    Some("Finished in the autumn. Looking again."),
                ),
            ],
            ..plain(
                relocation,
                "Vandelay Industries",
                "Platform Team Lead",
                Status::Accepted,
                WorkMode::Hybrid,
                150,
            )
        },
        Sample {
            location: Some("Dublin, Ireland"),
            salary: Some("€90k–110k"),
            visa_sponsorship: Some("Critical Skills permit"),
            source: Some("https://news.ycombinator.com/jobs"),
            follow_up_on: Some(ago(0)),
            timeline: vec![
                entry(EventKind::Contact, 16, Some("A founder replied to my message"), None),
                entry(
                    EventKind::Screening,
                    11,
                    None,
                    Some("Compression service rewrite. Small team, lots of ownership."),
                ),
                entry(
                    EventKind::TechnicalInterview,
                    -1,
                    Some("Pairing session"),
                    Some("Bring a laptop with a Rust toolchain."),
                ),
            ],
            ..plain(
                relocation,
                "Pied Piper",
                "Senior Rust Engineer",
                Status::Interviewing,
                WorkMode::Hybrid,
                19,
            )
        },
        Sample {
            location: Some("Europe"),
            salary: Some("€80k–90k"),
            source: Some("https://weworkremotely.com/"),
            timeline: vec![
                entry(EventKind::Screening, 8, None, None),
                entry(
                    EventKind::Assignment,
                    2,
                    Some("Take-home: event pipeline"),
                    Some("Due in five days."),
                ),
            ],
            ..plain(
                remote,
                "Wayne Analytics",
                "Data Platform Engineer",
                Status::Assessment,
                WorkMode::Remote,
                13,
            )
        },
        Sample {
            location: Some("Copenhagen, Denmark"),
            visa_sponsorship: Some("Pay Limit scheme"),
            source: Some("https://www.linkedin.com/jobs/"),
            timeline: vec![entry(
                EventKind::Screening,
                -6,
                Some("Call with the hiring manager"),
                Some("Video link is in the invitation."),
            )],
            ..plain(
                relocation,
                "Stark Logistics",
                "Senior Software Engineer",
                Status::Screening,
                WorkMode::Hybrid,
                9,
            )
        },
        Sample {
            location: Some("Zurich, Switzerland"),
            salary: Some("CHF 120k"),
            source: Some("Recruiter"),
            follow_up_on: Some(ago(2)),
            timeline: vec![entry(
                EventKind::Contact,
                7,
                Some("Recruiter asked for availability"),
                Some("Sent three slots. No reply yet."),
            )],
            ..plain(
                remote,
                "Nakatomi Trading",
                "API Engineer",
                Status::Screening,
                WorkMode::Remote,
                15,
            )
        },
        Sample {
            location: Some("Europe"),
            source: Some("https://www.linkedin.com/jobs/"),
            ..plain(
                remote,
                "Hooli",
                "Software Engineer, Infrastructure",
                Status::Applied,
                WorkMode::Remote,
                3,
            )
        },
        Sample {
            starred: true,
            location: Some("Stockholm, Sweden"),
            salary: Some("SEK 720k"),
            source: Some("Company careers page"),
            cover_letter: Some("Hello,\n\nI have spent years making slow builds fast…"),
            follow_up_on: Some(ago(-6)),
            ..plain(
                dream,
                "Aperture Labs",
                "Backend Engineer, Developer Tools",
                Status::Applied,
                WorkMode::Remote,
                5,
            )
        },
        Sample {
            location: Some("Toronto, Canada"),
            source: Some("https://weworkremotely.com/"),
            ..plain(
                remote,
                "Umbrella Health",
                "Backend Engineer",
                Status::Applied,
                WorkMode::Remote,
                6,
            )
        },
        Sample {
            location: Some("Munich, Germany"),
            visa_sponsorship: Some("EU Blue Card supported"),
            source: Some("https://www.linkedin.com/jobs/"),
            follow_up_on: Some(ago(1)),
            ..plain(
                relocation,
                "Massive Dynamic",
                "Site Reliability Engineer",
                Status::Applied,
                WorkMode::Onsite,
                11,
            )
        },
        Sample {
            location: Some("Madrid, Spain"),
            source: Some("https://www.linkedin.com/jobs/"),
            ..plain(
                remote,
                "Soylent Foods",
                "Full-Stack Developer",
                Status::NoResponse,
                WorkMode::Onsite,
                75,
            )
        },
        Sample {
            location: Some("Europe"),
            source: Some("https://weworkremotely.com/"),
            ..plain(
                remote,
                "Wonka Labs",
                "Laravel Developer",
                Status::NoResponse,
                WorkMode::Remote,
                90,
            )
        },
        Sample {
            location: Some("London, UK"),
            source: Some("Company careers page"),
            ..plain(
                relocation,
                "Gringotts",
                "Ledger Engineer",
                Status::NoResponse,
                WorkMode::Hybrid,
                128,
            )
        },
        Sample {
            location: Some("Austin, USA"),
            source: Some("https://www.linkedin.com/jobs/"),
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
                remote,
                "Initech",
                "PHP Developer",
                Status::Rejected,
                WorkMode::Hybrid,
                60,
            )
        },
        Sample {
            location: Some("Europe"),
            source: Some("https://news.ycombinator.com/jobs"),
            timeline: vec![entry(
                EventKind::Rejection,
                20,
                None,
                Some("Position filled internally."),
            )],
            ..plain(
                remote,
                "Cyberdyne",
                "Platform Engineer",
                Status::Rejected,
                WorkMode::Remote,
                33,
            )
        },
        Sample {
            location: Some("Europe"),
            source: Some("https://news.ycombinator.com/jobs"),
            timeline: vec![
                entry(EventKind::Screening, 97, None, None),
                entry(EventKind::Assignment, 90, None, None),
                entry(
                    EventKind::TechnicalInterview,
                    80,
                    None,
                    Some("Consensus questions I want to read up on."),
                ),
                entry(
                    EventKind::Rejection,
                    73,
                    None,
                    Some("Asked me to apply again in six months."),
                ),
            ],
            ..plain(
                dream,
                "Weyland Systems",
                "Distributed Systems Engineer",
                Status::Rejected,
                WorkMode::Remote,
                104,
            )
        },
        Sample {
            location: Some("Paris, France"),
            source: Some("Recruiter"),
            timeline: vec![
                entry(EventKind::Screening, 44, None, None),
                entry(
                    EventKind::Note,
                    40,
                    Some("Withdrew"),
                    Some("Five days a week in the office after all."),
                ),
            ],
            ..plain(
                relocation,
                "Tyrell Systems",
                "Senior PHP Engineer",
                Status::Withdrawn,
                WorkMode::Hybrid,
                50,
            )
        },
        Sample {
            location: Some("Vienna, Austria"),
            notes: Some("Closes at the end of the month. Tailor the CV first."),
            follow_up_on: Some(ago(-5)),
            applied_on: None,
            ..plain(
                relocation,
                "Oscorp",
                "Engineering Manager",
                Status::Saved,
                WorkMode::Hybrid,
                0,
            )
        },
        Sample {
            starred: true,
            location: Some("Worldwide"),
            salary: Some("$160k–190k"),
            source: Some("https://news.ycombinator.com/jobs"),
            notes: Some("Ask Sam whether they know anyone on the team."),
            applied_on: None,
            ..plain(
                dream,
                "Blue Sun",
                "Principal Engineer",
                Status::Saved,
                WorkMode::Remote,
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
        for status in Status::ALL {
            assert!(samples.iter().any(|sample| sample.status == status));
        }
        assert!(samples.iter().all(|sample| CATEGORIES.contains(&sample.category)));
        assert!(samples.iter().any(|sample| !sample.timeline.is_empty()));
    }
}
