use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.uuid("uuid");
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("category_id").nullable().constrained().null_on_delete();
            table.string("title");
            table.string("slug").unique();
            table.text("excerpt").nullable();
            table.long_text("markdown_body");
            table.long_text("html_body");
            // table.foreign_id("featured_media_id").nullable().constrained().null_on_delete();
            table.string("status").default("draft");
            table.timestamp("published_at").nullable();
            table.timestamp("scheduled_at").nullable();
            table.integer("reading_time_minutes").default(0);
            table.integer("view_count").default(0);
            table.timestamps();
            table.soft_deletes();

            table.index(["status", "published_at"]);
        })
        .await
}
