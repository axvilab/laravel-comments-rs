use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("comment_mentions", |table| {
            table.id();
            table.foreign_id("comment_id").constrained().cascade_on_delete();
            table.big_integer("user_id");
            table.timestamp("notified_at").nullable();

            table.unique(["comment_id", "user_id"]);
            table.index("user_id");
        })
        .await
}
