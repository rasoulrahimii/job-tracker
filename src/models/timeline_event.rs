use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::{JobApplication, Status};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Note,
    Applied,
    Contact,
    Screening,
    Assignment,
    TechnicalInterview,
    Interview,
    FinalInterview,
    Offer,
    Rejection,
    FollowUp,
    StatusChange,
    Outcome,
}

impl EventKind {
    pub const INTERVIEWS: [EventKind; 4] = [
        EventKind::Screening,
        EventKind::TechnicalInterview,
        EventKind::Interview,
        EventKind::FinalInterview,
    ];

    /// Things people put in the calendar ahead of time, and so want to be reminded of.
    pub const SCHEDULABLE: [EventKind; 6] = [
        EventKind::Screening,
        EventKind::Assignment,
        EventKind::TechnicalInterview,
        EventKind::Interview,
        EventKind::FinalInterview,
        EventKind::FollowUp,
    ];

    pub fn key(self) -> &'static str {
        match self {
            EventKind::Note => "note",
            EventKind::Applied => "applied",
            EventKind::Contact => "contact",
            EventKind::Screening => "screening",
            EventKind::Assignment => "assignment",
            EventKind::TechnicalInterview => "technical_interview",
            EventKind::Interview => "interview",
            EventKind::FinalInterview => "final_interview",
            EventKind::Offer => "offer",
            EventKind::Rejection => "rejection",
            EventKind::FollowUp => "follow_up",
            EventKind::StatusChange => "status_change",
            EventKind::Outcome => "outcome",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            EventKind::Note => "Note",
            EventKind::Applied => "Applied",
            EventKind::Contact => "Recruiter contact",
            EventKind::Screening => "HR / screening call",
            EventKind::Assignment => "Assignment",
            EventKind::TechnicalInterview => "Technical interview",
            EventKind::Interview => "Interview",
            EventKind::FinalInterview => "Final interview",
            EventKind::Offer => "Offer",
            EventKind::Rejection => "Rejection",
            EventKind::FollowUp => "Follow-up",
            EventKind::StatusChange => "Status changed",
            EventKind::Outcome => "Outcome",
        }
    }

    pub fn from_key(key: &str) -> Option<EventKind> {
        [
            EventKind::Note,
            EventKind::Applied,
            EventKind::Contact,
            EventKind::Screening,
            EventKind::Assignment,
            EventKind::TechnicalInterview,
            EventKind::Interview,
            EventKind::FinalInterview,
            EventKind::Offer,
            EventKind::Rejection,
            EventKind::FollowUp,
            EventKind::StatusChange,
            EventKind::Outcome,
        ]
        .into_iter()
        .find(|kind| kind.key() == key)
    }

    /// The status an application reaches when this happens, if it implies one.
    pub fn implied_status(self) -> Option<Status> {
        match self {
            EventKind::Applied => Some(Status::Applied),
            EventKind::Contact | EventKind::Screening => Some(Status::Screening),
            EventKind::Assignment => Some(Status::Assessment),
            EventKind::TechnicalInterview | EventKind::Interview | EventKind::FinalInterview => {
                Some(Status::Interviewing)
            }
            EventKind::Offer => Some(Status::Offer),
            EventKind::Rejection => Some(Status::Rejected),
            EventKind::Note | EventKind::FollowUp | EventKind::StatusChange | EventKind::Outcome => None,
        }
    }
}

/// Something that happened to an application: an interview, an assignment, a note, a rejection.
#[model]
pub struct TimelineEvent {
    pub id: i64,
    pub job_application_id: i64,
    #[default]
    pub kind: EventKind,
    pub title: Option<String>,
    pub body: Option<String>,
    pub happened_on: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub job_application: BelongsTo<JobApplication>,
}
