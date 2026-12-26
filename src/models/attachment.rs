use laravel::model::{BelongsTo, Faker, HasOne, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{AttachmentKind, JobApplication};

/// A file kept with an application. Its contents are in the database too, so that one file holds everything.
#[model]
pub struct Attachment {
    pub id: i64,
    pub job_application_id: i64,
    #[default]
    pub kind: AttachmentKind,
    pub name: String,
    pub size: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub job_application: BelongsTo<JobApplication>,
    #[has_one]
    pub content: HasOne<AttachmentContent>,
}

#[model]
pub struct AttachmentContent {
    pub id: i64,
    pub attachment_id: i64,
    #[serde(skip)]
    pub bytes: Vec<u8>,
}

#[factory(Attachment)]
pub struct AttachmentFactory;

impl AttachmentFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Attachment> {
        create!(Attachment {
            job_application: JobApplication::factory(),
            name: "cv.pdf",
            size: 8,
            content: AttachmentContent {
                bytes: b"%PDF-1.7".to_vec()
            },
        })
    }
}
