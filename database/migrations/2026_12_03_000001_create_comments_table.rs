use laravel::db::Transaction;
use crate::CommentsBlueprint;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("comments", CommentsBlueprint::comments).await
}
