use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("comment_reactions", |table| {
            table.id();
            table.foreign_id("comment_id").constrained().cascade_on_delete();
            table.big_integer("user_id");
            table.string("reaction").length(32);
            table.timestamp("created_at").nullable();

            // One reaction of each kind per user and comment, even under concurrent requests.
            table.unique(["comment_id", "user_id", "reaction"]);
            table.index(["user_id", "comment_id"]);
        })
        .await
}
