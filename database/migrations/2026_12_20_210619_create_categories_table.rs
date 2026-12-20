use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name").unique();
            table.string("color").default("indigo");
            table.text("description").nullable();
            table.integer("position").default(0);
            table.timestamps();
        })
        .await
}
