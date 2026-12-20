use serde::{Deserialize, Serialize};

/// Where an application stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "server", derive(laravel::Enum))]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Saved,
    Applied,
    Screening,
    Assessment,
    Interviewing,
    Offer,
    Accepted,
    Rejected,
    Withdrawn,
    NoResponse,
}

impl Status {
    pub const ALL: [Status; 10] = [
        Status::Saved,
        Status::Applied,
        Status::Screening,
        Status::Assessment,
        Status::Interviewing,
        Status::Offer,
        Status::Accepted,
        Status::Rejected,
        Status::Withdrawn,
        Status::NoResponse,
    ];

    /// The pipeline, in order. An application moves forward through these.
    pub const ACTIVE: [Status; 6] = [
        Status::Saved,
        Status::Applied,
        Status::Screening,
        Status::Assessment,
        Status::Interviewing,
        Status::Offer,
    ];

    pub const CLOSED: [Status; 4] = [
        Status::Accepted,
        Status::Rejected,
        Status::Withdrawn,
        Status::NoResponse,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Status::Saved => "saved",
            Status::Applied => "applied",
            Status::Screening => "screening",
            Status::Assessment => "assessment",
            Status::Interviewing => "interviewing",
            Status::Offer => "offer",
            Status::Accepted => "accepted",
            Status::Rejected => "rejected",
            Status::Withdrawn => "withdrawn",
            Status::NoResponse => "no_response",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Status::Saved => "Saved",
            Status::Applied => "Applied",
            Status::Screening => "Screening",
            Status::Assessment => "Assessment",
            Status::Interviewing => "Interviewing",
            Status::Offer => "Offer",
            Status::Accepted => "Accepted",
            Status::Rejected => "Rejected",
            Status::Withdrawn => "Withdrawn",
            Status::NoResponse => "No response",
        }
    }

    pub fn from_key(key: &str) -> Option<Status> {
        Status::ALL.into_iter().find(|status| status.key() == key)
    }

    pub fn is_active(self) -> bool {
        Status::ACTIVE.contains(&self)
    }

    /// How far along the pipeline a status is. Closed statuses have no stage.
    pub fn stage(self) -> Option<usize> {
        Status::ACTIVE.iter().position(|status| *status == self)
    }

    /// The status an application moves to when `event` happens, if the event moves it at all. An interview
    /// makes it "interviewing" and a rejection closes it, but an event never moves an application backwards
    /// or reopens a closed one.
    pub fn after(self, event: EventKind) -> Option<Status> {
        let implied = event.implied_status()?;

        let advances = match (self.stage(), implied.stage()) {
            (Some(current), Some(next)) => next > current,
            (Some(_), None) => true,
            (None, _) => false,
        };

        advances.then_some(implied)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "server", derive(laravel::Enum))]
#[serde(rename_all = "snake_case")]
pub enum WorkMode {
    Remote,
    Hybrid,
    Onsite,
}

impl WorkMode {
    pub const ALL: [WorkMode; 3] = [WorkMode::Remote, WorkMode::Hybrid, WorkMode::Onsite];

    pub fn key(self) -> &'static str {
        match self {
            WorkMode::Remote => "remote",
            WorkMode::Hybrid => "hybrid",
            WorkMode::Onsite => "onsite",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WorkMode::Remote => "Remote",
            WorkMode::Hybrid => "Hybrid",
            WorkMode::Onsite => "On-site",
        }
    }

    pub fn from_key(key: &str) -> Option<WorkMode> {
        WorkMode::ALL.into_iter().find(|mode| mode.key() == key)
    }
}

/// What a timeline entry records.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "server", derive(laravel::Enum))]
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
    pub const ALL: [EventKind; 13] = [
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
    ];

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
        EventKind::ALL.into_iter().find(|kind| kind.key() == key)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_only_move_an_application_forward() {
        assert_eq!(
            Status::Applied.after(EventKind::TechnicalInterview),
            Some(Status::Interviewing)
        );
        assert_eq!(Status::Interviewing.after(EventKind::Rejection), Some(Status::Rejected));
        assert_eq!(Status::Interviewing.after(EventKind::Screening), None);
        assert_eq!(Status::Offer.after(EventKind::Offer), None);
        assert_eq!(Status::Rejected.after(EventKind::Interview), None);
        assert_eq!(Status::Applied.after(EventKind::Note), None);
    }

    #[test]
    fn keys_match_what_is_stored_and_sent() {
        for status in Status::ALL {
            assert_eq!(serde_json::to_string(&status).unwrap(), format!("\"{}\"", status.key()));
            assert_eq!(Status::from_key(status.key()), Some(status));
        }

        for kind in EventKind::ALL {
            assert_eq!(serde_json::to_string(&kind).unwrap(), format!("\"{}\"", kind.key()));
            assert_eq!(EventKind::from_key(kind.key()), Some(kind));
        }

        for mode in WorkMode::ALL {
            assert_eq!(serde_json::to_string(&mode).unwrap(), format!("\"{}\"", mode.key()));
        }
    }
}
