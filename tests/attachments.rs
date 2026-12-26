use app::models::{Attachment, AttachmentKind, JobApplication};
use laravel::http::client::Attachment as Upload;
use laravel::testing::prelude::*;

const PDF: &[u8] = b"%PDF-1.7 made up";

#[laravel::test]
async fn a_file_can_be_attached_opened_and_removed(app: Application) -> laravel::Result<()> {
    let acme = JobApplication::factory().create().await?;

    app.post(format!("/applications/{}/attachments", acme.id))
        .attach("file", Upload::from_data(PDF, "Sam Doe CV.pdf"))
        .await
        .assert_redirect();

    let page = app.get(format!("/applications/{}", acme.id)).await.assert_inertia();

    page.has_count("application.attachments", 1)
        .equals("application.attachments.0.name", "Sam Doe CV.pdf")
        .equals("application.attachments.0.kind", "cv")
        .equals("application.attachments.0.size", PDF.len());

    let attachment = Attachment::query().first().await?.expect("attachment");
    let url = format!("/attachments/{}", attachment.id);

    let opened = app.get(&url).await;
    opened.assert_ok();
    opened.assert_header("content-type", "application/pdf");
    assert!(
        opened
            .header("content-disposition")
            .expect("disposition")
            .starts_with("inline")
    );
    assert_eq!(opened.bytes(), PDF);

    let downloaded = app.get(format!("{url}?download=true")).await;
    assert!(
        downloaded
            .header("content-disposition")
            .expect("disposition")
            .starts_with("attachment")
    );

    app.delete(&url).await.assert_redirect();
    app.assert_database_empty("attachments").await;
    app.assert_database_empty("attachment_contents").await;

    Ok(())
}

#[laravel::test]
async fn a_web_page_is_downloaded_rather_than_opened(app: Application) -> laravel::Result<()> {
    let acme = JobApplication::factory().create().await?;

    app.post(format!("/applications/{}/attachments", acme.id))
        .attach("file", Upload::from_data("<script>alert(1)</script>", "task.html"))
        .await
        .assert_redirect();

    let attachment = Attachment::query().first().await?.expect("attachment");
    let response = app.get(format!("/attachments/{}", attachment.id)).await;

    response.assert_header("content-type", "application/octet-stream");
    assert!(
        response
            .header("content-disposition")
            .expect("disposition")
            .starts_with("attachment")
    );

    Ok(())
}

#[laravel::test]
async fn what_a_file_is_can_be_corrected(app: Application) -> laravel::Result<()> {
    let attachment = Attachment::factory().create().await?;

    app.put(format!("/attachments/{}", attachment.id))
        .form([("kind", "assignment")])
        .await
        .assert_redirect();

    assert_eq!(
        Attachment::find_or_fail(attachment.id).await?.kind,
        AttachmentKind::Assignment
    );

    Ok(())
}

#[laravel::test]
async fn empty_and_oversized_files_are_refused(app: Application) -> laravel::Result<()> {
    let acme = JobApplication::factory().create().await?;
    let page = format!("/applications/{}", acme.id);

    for upload in [Upload::from_data("", "cv.pdf"), Upload::fake("cv.pdf", 20 * 1024 + 1)] {
        app.post(format!("{page}/attachments"))
            .from(&page)
            .attach("file", upload)
            .await
            .assert_redirect_back_with_errors(&["file"]);
    }

    app.assert_database_empty("attachments").await;

    Ok(())
}

#[laravel::test]
async fn deleting_applications_deletes_their_files(app: Application) -> laravel::Result<()> {
    let first = Attachment::factory().create().await?;
    let second = Attachment::factory().create().await?;

    app.delete(format!("/applications/{}", first.job_application_id))
        .await
        .assert_redirect();
    app.post("/applications/bulk")
        .json(serde_json::json!({ "ids": [second.job_application_id], "action": "delete" }))
        .await;

    app.assert_database_empty("attachments").await;
    app.assert_database_empty("attachment_contents").await;

    Ok(())
}
