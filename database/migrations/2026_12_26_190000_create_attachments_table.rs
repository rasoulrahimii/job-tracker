use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("attachments", |table| {
            table.id();
            table.foreign_id("job_application_id").constrained().cascade_on_delete();
            table.string("kind").default("other");
            table.string("name");
            table.big_integer("size");
            table.timestamps();

            table.index(["job_application_id"]);
        })
        .await?;

    // The files themselves are kept apart, so listing attachments never reads them...
    tx.schema()
        .create("attachment_contents", |table| {
            table.id();
            table.foreign_id("attachment_id").unique().constrained().cascade_on_delete();
            table.binary("bytes");
        })
        .await
}
