use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("comment_revisions", |table| {
            table.id();
            table.foreign_id("comment_id").constrained().cascade_on_delete();
            table.text("body");
            table.timestamp("created_at").nullable();

            table.index(["comment_id", "id"]);
        })
        .await
}
