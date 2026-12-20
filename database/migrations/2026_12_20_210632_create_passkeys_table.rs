use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("passkeys", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("credential_id").length(1024).unique();
            table.text("public_key");
            table.integer("algorithm");
            table.big_integer("sign_count").default(0);
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await
}
