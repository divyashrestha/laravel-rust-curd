use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("comments", |table| {
            table.id();
            table.uuid("uuid");
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("parent_comment_id").nullable().constrained().cascade_on_delete();
            table.long_text("body");
            table.string("status").default("pending");
            table.timestamps();
            table.soft_deletes();

            table.index(["post_id", "status"]);
            table.index("parent_comment_id");
        })
        .await
}
