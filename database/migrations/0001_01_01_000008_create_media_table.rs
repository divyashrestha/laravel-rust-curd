use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("media", |table| {
            table.id();
            table.uuid("uuid");
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("disk");
            table.string("path");
            table.string("original_name");
            table.string("mime");
            table.big_integer("size");
            table.integer("width").nullable();
            table.integer("height").nullable();
            table.jsonb("variants").nullable();
            table.timestamps();
        })
        .await
}
