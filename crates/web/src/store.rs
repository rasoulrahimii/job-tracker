//! Everything the tracker knows, held in memory. The browser keeps a copy in IndexedDB: after each request the
//! store reports which records changed, and the page writes exactly those.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::model::{Application, Attachment, COLORS, Category, TimelineEvent};

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Data {
    #[serde(default)]
    pub applications: Vec<Application>,
    #[serde(default)]
    pub events: Vec<TimelineEvent>,
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
}

/// The next id to hand out for each kind of record. Persisted so that ids are never reused.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counters {
    #[serde(default)]
    pub applications: i64,
    #[serde(default)]
    pub events: i64,
    #[serde(default)]
    pub categories: i64,
    #[serde(default)]
    pub attachments: i64,
}

/// What the browser must write to its own storage to match the store.
#[derive(Debug, Default, Serialize)]
pub struct Changes {
    /// Clear every stored record before applying `put`.
    pub reset: bool,
    pub put: Data,
    pub delete: Deleted,
    /// The attachment to keep the file sent with this request under.
    pub attached: Option<i64>,
    pub counters: Option<Counters>,
}

#[derive(Debug, Default, Serialize)]
pub struct Deleted {
    pub applications: Vec<i64>,
    pub events: Vec<i64>,
    pub categories: Vec<i64>,
    pub attachments: Vec<i64>,
}

#[derive(Debug, Default)]
struct Touched {
    reset: bool,
    counters: bool,
    applications: BTreeSet<i64>,
    events: BTreeSet<i64>,
    categories: BTreeSet<i64>,
    attachments: BTreeSet<i64>,
    deleted_applications: BTreeSet<i64>,
    deleted_events: BTreeSet<i64>,
    deleted_categories: BTreeSet<i64>,
    deleted_attachments: BTreeSet<i64>,
    attached: Option<i64>,
}

#[derive(Debug, Default)]
pub struct Store {
    pub data: Data,
    counters: Counters,
    touched: Touched,
}

impl Store {
    pub fn load(data: Data, counters: Counters) -> Self {
        let next = |stored: i64, highest: Option<i64>| stored.max(highest.unwrap_or(0) + 1).max(1);

        Self {
            counters: Counters {
                applications: next(
                    counters.applications,
                    data.applications.iter().map(|record| record.id).max(),
                ),
                events: next(counters.events, data.events.iter().map(|record| record.id).max()),
                categories: next(
                    counters.categories,
                    data.categories.iter().map(|record| record.id).max(),
                ),
                attachments: next(
                    counters.attachments,
                    data.attachments.iter().map(|record| record.id).max(),
                ),
            },
            data,
            touched: Touched::default(),
        }
    }

    /// Replace everything, as when restoring a backup or erasing the tracker.
    pub fn replace(&mut self, data: Data) {
        *self = Self::load(data, self.counters);
        self.touched.reset = true;
        self.touched.counters = true;
    }

    pub fn application(&self, id: i64) -> Option<&Application> {
        self.data.applications.iter().find(|application| application.id == id)
    }

    pub fn event(&self, id: i64) -> Option<&TimelineEvent> {
        self.data.events.iter().find(|event| event.id == id)
    }

    pub fn category(&self, id: i64) -> Option<&Category> {
        self.data.categories.iter().find(|category| category.id == id)
    }

    pub fn attachment(&self, id: i64) -> Option<&Attachment> {
        self.data.attachments.iter().find(|attachment| attachment.id == id)
    }

    pub fn attachments_of(&self, application: i64) -> impl Iterator<Item = &Attachment> {
        self.data
            .attachments
            .iter()
            .filter(move |attachment| attachment.job_application_id == application)
    }

    pub fn events_of(&self, application: i64) -> impl Iterator<Item = &TimelineEvent> {
        self.data
            .events
            .iter()
            .filter(move |event| event.job_application_id == application)
    }

    pub fn categories(&self) -> Vec<&Category> {
        let mut categories: Vec<&Category> = self.data.categories.iter().collect();
        categories.sort_by_key(|category| (category.position, category.id));
        categories
    }

    pub fn add_application(&mut self, mut application: Application) -> i64 {
        application.id = self.counters.applications;
        self.counters.applications += 1;
        self.touched.counters = true;
        self.touched.applications.insert(application.id);
        self.data.applications.push(application);

        self.counters.applications - 1
    }

    pub fn add_event(&mut self, mut event: TimelineEvent) -> i64 {
        event.id = self.counters.events;
        self.counters.events += 1;
        self.touched.counters = true;
        self.touched.events.insert(event.id);
        self.data.events.push(event);

        self.counters.events - 1
    }

    pub fn add_category(&mut self, mut category: Category) -> i64 {
        category.id = self.counters.categories;
        self.counters.categories += 1;
        self.touched.counters = true;
        self.touched.categories.insert(category.id);
        self.data.categories.push(category);

        self.counters.categories - 1
    }

    /// Add the record of a file that came with the current request.
    pub fn add_attachment(&mut self, mut attachment: Attachment) -> i64 {
        attachment.id = self.counters.attachments;
        self.counters.attachments += 1;
        self.touched.counters = true;
        self.touched.attachments.insert(attachment.id);
        self.touched.attached = Some(attachment.id);
        self.data.attachments.push(attachment);

        self.counters.attachments - 1
    }

    /// Change an application in place. Returns false if it doesn't exist.
    pub fn update_application(&mut self, id: i64, change: impl FnOnce(&mut Application)) -> bool {
        let Some(application) = self
            .data
            .applications
            .iter_mut()
            .find(|application| application.id == id)
        else {
            return false;
        };

        change(application);
        self.touched.applications.insert(id);

        true
    }

    pub fn update_event(&mut self, id: i64, change: impl FnOnce(&mut TimelineEvent)) -> bool {
        let Some(event) = self.data.events.iter_mut().find(|event| event.id == id) else {
            return false;
        };

        change(event);
        self.touched.events.insert(id);

        true
    }

    pub fn update_category(&mut self, id: i64, change: impl FnOnce(&mut Category)) -> bool {
        let Some(category) = self.data.categories.iter_mut().find(|category| category.id == id) else {
            return false;
        };

        change(category);
        self.touched.categories.insert(id);

        true
    }

    pub fn update_attachment(&mut self, id: i64, change: impl FnOnce(&mut Attachment)) -> bool {
        let Some(attachment) = self.data.attachments.iter_mut().find(|attachment| attachment.id == id) else {
            return false;
        };

        change(attachment);
        self.touched.attachments.insert(id);

        true
    }

    /// Delete an application, its timeline and its files.
    pub fn delete_application(&mut self, id: i64) -> bool {
        let before = self.data.applications.len();
        self.data.applications.retain(|application| application.id != id);

        if self.data.applications.len() == before {
            return false;
        }

        self.touched.applications.remove(&id);
        self.touched.deleted_applications.insert(id);

        let events: Vec<i64> = self.events_of(id).map(|event| event.id).collect();

        for event in events {
            self.delete_event(event);
        }

        let attachments: Vec<i64> = self.attachments_of(id).map(|attachment| attachment.id).collect();

        for attachment in attachments {
            self.delete_attachment(attachment);
        }

        true
    }

    pub fn delete_attachment(&mut self, id: i64) -> bool {
        let before = self.data.attachments.len();
        self.data.attachments.retain(|attachment| attachment.id != id);

        if self.data.attachments.len() == before {
            return false;
        }

        self.touched.attachments.remove(&id);
        self.touched.deleted_attachments.insert(id);

        true
    }

    pub fn delete_event(&mut self, id: i64) -> bool {
        let before = self.data.events.len();
        self.data.events.retain(|event| event.id != id);

        if self.data.events.len() == before {
            return false;
        }

        self.touched.events.remove(&id);
        self.touched.deleted_events.insert(id);

        true
    }

    /// Delete a category. Its applications are kept, without a category.
    pub fn delete_category(&mut self, id: i64) -> bool {
        let before = self.data.categories.len();
        self.data.categories.retain(|category| category.id != id);

        if self.data.categories.len() == before {
            return false;
        }

        self.touched.categories.remove(&id);
        self.touched.deleted_categories.insert(id);

        let orphans: Vec<i64> = self
            .data
            .applications
            .iter()
            .filter(|application| application.category_id == Some(id))
            .map(|application| application.id)
            .collect();

        for application in orphans {
            self.update_application(application, |application| application.category_id = None);
        }

        true
    }

    /// Find a category by name, or create it with the next free color.
    pub fn category_named(&mut self, name: &str, now: &str) -> i64 {
        if let Some(category) = self
            .data
            .categories
            .iter()
            .find(|category| category.name.eq_ignore_ascii_case(name))
        {
            return category.id;
        }

        let count = self.data.categories.len();

        self.add_category(Category {
            id: 0,
            name: name.to_owned(),
            color: COLORS[count % COLORS.len()].to_owned(),
            description: None,
            position: i64::try_from(count).unwrap_or(0),
            created_at: now.to_owned(),
            updated_at: now.to_owned(),
        })
    }

    /// Report what changed since the last call, for the browser to persist.
    pub fn take_changes(&mut self) -> Changes {
        let touched = std::mem::take(&mut self.touched);

        if touched.reset {
            return Changes {
                reset: true,
                put: self.data.clone(),
                delete: Deleted::default(),
                attached: None,
                counters: Some(self.counters),
            };
        }

        let pick = |ids: &BTreeSet<i64>, id: i64| ids.contains(&id);

        Changes {
            reset: false,
            put: Data {
                applications: self
                    .data
                    .applications
                    .iter()
                    .filter(|record| pick(&touched.applications, record.id))
                    .cloned()
                    .collect(),
                events: self
                    .data
                    .events
                    .iter()
                    .filter(|record| pick(&touched.events, record.id))
                    .cloned()
                    .collect(),
                categories: self
                    .data
                    .categories
                    .iter()
                    .filter(|record| pick(&touched.categories, record.id))
                    .cloned()
                    .collect(),
                attachments: self
                    .data
                    .attachments
                    .iter()
                    .filter(|record| pick(&touched.attachments, record.id))
                    .cloned()
                    .collect(),
            },
            delete: Deleted {
                applications: touched.deleted_applications.into_iter().collect(),
                events: touched.deleted_events.into_iter().collect(),
                categories: touched.deleted_categories.into_iter().collect(),
                attachments: touched.deleted_attachments.into_iter().collect(),
            },
            attached: touched.attached,
            counters: touched.counters.then_some(self.counters),
        }
    }
}
