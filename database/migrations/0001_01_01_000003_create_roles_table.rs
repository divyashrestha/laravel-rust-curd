use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            table
                .foreign_id("role_id")
                .nullable()
                .constrained()
                .cascade_on_delete();
        })
        .await
}
