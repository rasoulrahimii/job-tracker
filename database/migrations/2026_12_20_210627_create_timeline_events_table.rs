use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("timeline_events", |table| {
            table.id();
            table.foreign_id("job_application_id").constrained().cascade_on_delete();
            table.string("kind").default("note");
            table.string("title").nullable();
            table.long_text("body").nullable();
            table.date("happened_on").nullable();
            table.timestamps();

            table.index(["job_application_id", "happened_on"]);
            table.index(["kind", "happened_on"]);
        })
        .await
}
