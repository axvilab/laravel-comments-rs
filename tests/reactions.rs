mod support;

use laravel::config::database::ConnectionConfig;
use laravel::db::{self, col};
use laravel_comments::{Author, CommentError, CommentModel, CommentsConfig, reaction_counts, reactions_of};
use laravel_nestedset::NestedSet;

use crate::support::{Comment, on_each_database, post, user};

fn error_is(error: &laravel::Error, expected: &CommentError) -> bool {
    error.downcast_ref::<CommentError>() == Some(expected)
}

async fn reactions_are_counted_once_per_user(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::configure(connection)
        .with_config(|config, _| {
            config.section_mut::<CommentsConfig>().reactions = vec!["like".into(), "heart".into()];
        })
        .create();
    support::migrate(&app).await?;
    app.scope(async || {
        let (ann, bob) = (user("Ann").await?, user("Bob").await?);
        let comment = Comment::post(post("Hello").await?, Author::user(&ann), "Hi").await?;

        assert!(comment.react(&ann, "like").await?);
        assert!(!comment.react(&ann, "like").await?, "one like per user");
        assert!(comment.react(&bob, "like").await?);
        assert!(comment.react(&bob, "heart").await?);

        let error = comment.react(&ann, "angry").await.unwrap_err();
        assert!(
            error_is(
                &error,
                &CommentError::UnknownReaction {
                    reaction: "angry".into()
                }
            ),
            "{error}"
        );

        let counts = reaction_counts(&[comment.id]).await?;
        assert_eq!(counts[&comment.id]["like"], 2);
        assert_eq!(counts[&comment.id]["heart"], 1);
        assert_eq!(support::reload(&comment).await?.reactions_count, 3);
        assert_eq!(
            reactions_of(bob.id, &[comment.id]).await?[&comment.id],
            ["heart", "like"]
        );

        assert!(comment.unreact(&bob, "like").await?);
        assert!(!comment.unreact(&bob, "like").await?, "nothing left to take back");
        assert!(!comment.toggle_reaction(&bob, "heart").await?, "toggled off");
        assert!(comment.toggle_reaction(&bob, "heart").await?, "toggled on");

        let counts = reaction_counts(&[comment.id]).await?;
        assert_eq!(counts[&comment.id].get("like"), Some(&1));
        assert_eq!(counts[&comment.id].get("heart"), Some(&1));
        assert_eq!(support::reload(&comment).await?.reactions_count, 2);
        Ok(())
    })
    .await
}

/// Many requests like the same comment as the same user at once, while others like it as
/// different users: the unique index lets each user's like in once, so the counters add up.
async fn concurrent_likes_count_once(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let mut others = Vec::new();
        for index in 0..8 {
            others.push(user(&format!("User {index}")).await?);
        }
        let comment = Comment::post(post("Hello").await?, Author::user(&ann), "Hi").await?;

        let same = (0..16).map(|_| comment.react(&ann, "like"));
        let different = others.iter().map(|other| comment.react(other, "like"));
        let (same, different) = futures::join!(
            futures::future::try_join_all(same),
            futures::future::try_join_all(different)
        );
        assert_eq!(
            same?.iter().filter(|added| **added).count(),
            1,
            "one of the same user's likes wins"
        );
        assert!(different?.iter().all(|added| *added));

        let rows: u64 = db::table("comment_reactions")
            .filter(col("comment_id").eq(comment.id))
            .count()
            .await?;
        assert_eq!(rows, 9);
        assert_eq!(reaction_counts(&[comment.id]).await?[&comment.id]["like"], 9);
        assert_eq!(support::reload(&comment).await?.reactions_count, 9);
        Ok(())
    })
    .await
}

async fn only_visible_comments_take_reactions(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let pending = Comment::post(post("Hello").await?, Author::guest("Bob", "bob@example.com"), "Hi").await?;
        let error = pending.react(&ann, "like").await.unwrap_err();
        assert!(
            error_is(&error, &CommentError::NotApproved { id: pending.id }),
            "{error}"
        );
        Ok(())
    })
    .await
}

async fn removing_keeps_threads_whole(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let mut top = Comment::post(post("Hello").await?, Author::user(&ann), "Top").await?;
        let mut middle = top.reply(Author::user(&ann), "Middle").await?;
        let leaf = middle.reply(Author::user(&ann), "Leaf").await?;
        leaf.react(&ann, "like").await?;

        // A comment with replies becomes a placeholder.
        assert!(middle.clone().remove().await?);
        let middle = support::reload(&middle).await?;
        assert!(middle.deleted_at.is_some());
        assert_eq!((middle.body.as_str(), middle.author_id), ("", None));
        let error = middle.react(&ann, "like").await.unwrap_err();
        assert!(error_is(&error, &CommentError::Deleted { id: middle.id }), "{error}");
        let mut placeholder = middle.clone();
        let error = placeholder.edit("Back").await.unwrap_err();
        assert!(error_is(&error, &CommentError::Deleted { id: middle.id }), "{error}");
        assert_eq!(
            support::reload(&top).await?.replies_count,
            1,
            "a placeholder keeps its place"
        );

        // Removing the last reply under a placeholder takes the placeholder with it.
        assert!(!leaf.clone().remove().await?);
        assert!(Comment::find(leaf.id).await?.is_none());
        assert!(
            Comment::find(middle.id).await?.is_none(),
            "the empty placeholder is gone"
        );
        let top = support::reload(&top).await?;
        assert_eq!((top.lft, top.rgt, top.replies_count), (1, 2, 0), "the bounds close up");

        let reactions: u64 = db::table("comment_reactions").count().await?;
        assert_eq!(reactions, 0, "reactions go with their comment");
        Ok(())
    })
    .await
}

/// Removing the last reply under a chain of placeholders takes the whole chain, and only it.
async fn removing_prunes_a_chain_of_placeholders(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let mut top = Comment::post(post("Hello").await?, Author::user(&ann), "Top").await?;
        let mut a = top.reply(Author::user(&ann), "A").await?;
        let mut b = a.reply(Author::user(&ann), "B").await?;
        let leaf = b.reply(Author::user(&ann), "Leaf").await?;
        let sibling = top.reply(Author::user(&ann), "Sibling").await?;
        assert!(a.clone().remove().await?);
        assert!(b.clone().remove().await?);

        assert!(!leaf.clone().remove().await?);
        for gone in [&leaf, &b, &a] {
            assert!(Comment::find(gone.id).await?.is_none(), "{} is gone", gone.body);
        }
        let top = support::reload(&top).await?;
        assert_eq!((top.lft, top.rgt, top.replies_count), (1, 4, 1));
        assert!(Comment::find(sibling.id).await?.is_some());
        let report = Comment::check_tree().await?;
        assert!(!report.is_broken(), "{report:?}");
        Ok(())
    })
    .await
}

/// Several writes to one thread inside a transaction of the application's.
async fn writes_inside_an_application_transaction(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let hello = post("Hello").await?;
        let top = db::transaction(async |_| {
            let mut top = Comment::post(hello.clone(), Author::user(&ann), "Top").await?;
            top.reply(Author::user(&ann), "One").await?;
            top.reply(Author::user(&ann), "Two").await?;
            Ok(top)
        })
        .await?;
        assert_eq!((top.lft, top.rgt, top.replies_count), (1, 6, 2));
        Ok(())
    })
    .await
}

on_each_database! {
    removing_prunes_a_chain_of_placeholders => "comments_prune_chain",
    writes_inside_an_application_transaction => "comments_app_transaction",
    reactions_are_counted_once_per_user => "comments_reactions",
    concurrent_likes_count_once => "comments_concurrent_likes",
    only_visible_comments_take_reactions => "comments_reaction_visible",
    removing_keeps_threads_whole => "comments_remove",
}
