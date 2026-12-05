use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.uuid("uuid");
            table.string("name");
            table.string("slug").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("tags", |table| {
            table.id();
            table.uuid("uuid");
            table.string("name");
            table.string("slug").unique();
            table.timestamps();
        })
        .await
}
