use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("comment_reaction_counts", |table| {
            table.foreign_id("comment_id").constrained().cascade_on_delete();
            table.string("reaction").length(32);
            table.big_integer("count").default(0);
            table.primary(["comment_id", "reaction"]);
        })
        .await
}
