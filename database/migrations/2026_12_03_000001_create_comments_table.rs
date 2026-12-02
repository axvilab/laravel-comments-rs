use laravel::db::AnyTransaction;
use crate::CommentsBlueprint;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("comments", CommentsBlueprint::comments).await
}
