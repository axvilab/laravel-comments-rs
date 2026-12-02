mod support;

use laravel::broadcast;
use laravel::config::database::ConnectionConfig;
use laravel_comments::events::{CommentApproved, CommentDeleted, CommentEdited, CommentPosted, ReactionAdded};
use laravel_comments::{Author, BroadcastChannel, CommentModel, CommentsConfig};

use crate::support::{Comment, on_each_database, post, user};

async fn events_broadcast_on_the_models_channel(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::configure(connection)
        .with_config(|config, _| config.section_mut::<CommentsConfig>().broadcast = BroadcastChannel::Private)
        .create();
    support::migrate(&app).await?;
    app.scope(async || {
        let broadcasts = broadcast::fake();
        let ann = user("Ann").await?;
        let hello = post("Hello").await?;
        let channel = format!("private-comments.post.{}", hello.id);

        let mut comment = Comment::post(hello.clone(), Author::user(&ann), "Visible").await?;
        let mut pending = comment
            .reply(Author::guest("Eve", "eve@example.com"), "Secret text")
            .await?;
        pending.edit("Still secret").await?;
        comment.react(&ann, "like").await?;

        broadcasts.assert_broadcasted_times::<CommentPosted>(1);
        broadcasts.assert_broadcasted_where::<CommentPosted>(|event| {
            event.channels == [channel.clone()] && event.payload["comment_id"] == comment.id
        });
        broadcasts.assert_not_broadcasted::<CommentEdited>();
        broadcasts.assert_broadcasted::<ReactionAdded>();

        let mut hidden = comment
            .reply(Author::guest("Eve", "eve@example.com"), "Never shown")
            .await?;
        hidden.mark_spam().await?;
        hidden.remove().await?;
        broadcasts.assert_not_broadcasted::<CommentDeleted>();

        pending.approve().await?;
        broadcasts.assert_broadcasted::<CommentApproved>();
        for record in broadcasts.broadcast_named("CommentPosted") {
            assert!(
                !record.payload.to_string().contains("secret"),
                "no text: {}",
                record.payload
            );
        }
        Ok(())
    })
    .await
}

async fn events_dont_broadcast_by_default(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let broadcasts = broadcast::fake();
        let ann = user("Ann").await?;
        Comment::post(post("Hello").await?, Author::user(&ann), "Hi").await?;
        broadcasts.assert_nothing_broadcasted();
        Ok(())
    })
    .await
}

on_each_database! {
    events_broadcast_on_the_models_channel => "comments_broadcasts",
    events_dont_broadcast_by_default => "comments_no_broadcasts",
}
