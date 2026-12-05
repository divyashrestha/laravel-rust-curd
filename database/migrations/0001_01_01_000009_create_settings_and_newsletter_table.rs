use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.string("key").primary();
            table.text("value").nullable();
        })
        .await?;

    tx.schema()
        .create("newsletter_subscribers", |table| {
            table.id();
            table.uuid("uuid");
            table.string("email").unique();
            table.timestamp("verified_at").nullable();
            table.timestamps();
        })
        .await
}
