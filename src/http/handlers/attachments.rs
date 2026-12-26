use job_tracker_core::attachments::{clean_name, content_type, is_viewable};
use laravel::http::header::CONTENT_DISPOSITION;
use laravel::http::{Download, HeaderValue, UploadedFile};
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Attachment, AttachmentContent, AttachmentKind, JobApplication};

#[laravel::input]
#[validate(anyone)]
pub struct Upload {
    // The rule takes only a literal; this is `attachments::MAX_BYTES`...
    #[validate(required, max_kilobytes(20480))]
    pub file: UploadedFile,
    pub kind: Option<AttachmentKind>,
}

#[laravel::input(fills = Attachment)]
#[validate(anyone)]
pub struct EditAttachment {
    pub kind: AttachmentKind,
}

#[laravel::query]
pub struct Viewing {
    pub download: Option<bool>,
}

pub async fn store(job_application: JobApplication, Valid(input): Valid<Upload>) -> laravel::Result<Redirect> {
    let bytes = input.file.bytes().await?.to_vec();

    if bytes.is_empty() {
        laravel::validation::invalid!(file => "The file is empty.");
    }

    let name = clean_name(input.file.client_name());

    let attachment = create!(Attachment {
        job_application_id: job_application.id,
        kind: input.kind.unwrap_or_else(|| AttachmentKind::guess(&name)),
        name,
        size: i64::try_from(bytes.len())?,
        content: AttachmentContent { bytes },
    })
    .await?;

    inertia::flash("toast", format!("{} attached", attachment.name))?;

    Ok(Redirect::back())
}

/// Open the file in the browser when that is safe, and download it otherwise or when asked to.
pub async fn show(mut attachment: Attachment, Query(viewing): Query<Viewing>) -> laravel::Result<Response> {
    attachment.load(Attachment::content).await?;

    let name = attachment.name.clone();
    let mut response = Download::new(&name, attachment.content.bytes.clone())
        .content_type(content_type(&name))
        .into_response();

    if is_viewable(&name) && viewing.download != Some(true) {
        let headers = response.headers_mut();
        let inline = headers
            .get(CONTENT_DISPOSITION)
            .and_then(|value| value.to_str().ok())
            .map(|value| value.replacen("attachment", "inline", 1));

        if let Some(inline) = inline {
            headers.insert(CONTENT_DISPOSITION, HeaderValue::try_from(inline)?);
        }
    }

    Ok(response)
}

pub async fn update(mut attachment: Attachment, Valid(input): Valid<EditAttachment>) -> laravel::Result<Redirect> {
    update!(attachment { ..input }).await?;

    Ok(Redirect::back())
}

pub async fn destroy(attachment: Attachment) -> laravel::Result<Redirect> {
    let name = attachment.name.clone();

    attachment.delete().await?;

    inertia::flash("toast", format!("{name} removed"))?;

    Ok(Redirect::back())
}
