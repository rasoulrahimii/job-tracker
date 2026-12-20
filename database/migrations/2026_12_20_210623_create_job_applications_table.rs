use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("job_applications", |table| {
            table.id();
            table.foreign_id("category_id").nullable().constrained().null_on_delete();
            table.string("company_name");
            table.text("position");
            table.string("status").default("applied");
            table.boolean("starred").default(false);
            table.text("location").nullable();
            table.string("work_mode").nullable();
            table.text("visa_sponsorship").nullable();
            table.text("salary").nullable();
            table.text("job_url").nullable();
            table.text("company_website").nullable();
            table.text("source").nullable();
            table.date("applied_on").nullable();
            table.date("follow_up_on").nullable();
            table.long_text("notes").nullable();
            table.long_text("cover_letter").nullable();
            table.long_text("job_description").nullable();
            table.timestamps();

            table.index(["status", "applied_on"]);
            table.index(["category_id", "applied_on"]);
            table.index("applied_on");
            table.index("company_name");
        })
        .await
}
