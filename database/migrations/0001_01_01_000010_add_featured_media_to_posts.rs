use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("posts", |table| {
            table
                .foreign_id("featured_media_id")
                .nullable()
                .constrained()
                .null_on_delete();
        })
        .await
}