mod support;

use laravel::config::database::ConnectionConfig;
use laravel_comments::{Author, CommentError, CommentModel, CommentsConfig, CommentsServiceProvider, Status};

use crate::support::{Comment, Post, User, on_each_database, post, user, video};

fn error_is(error: &laravel::Error, expected: &CommentError) -> bool {
    error.downcast_ref::<CommentError>() == Some(expected)
}

async fn posts_on_any_listed_model(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let hello = post("Hello").await?;
        let clip = video("Clip").await?;

        let on_post = Comment::post(hello.clone(), Author::user(&ann), "Nice post").await?;
        let on_video = Comment::post(clip.clone(), Author::user(&ann), "Nice clip").await?;

        assert!(on_post.commentable_type.is::<Post>());
        assert_eq!(on_post.commentable_id, hello.id);
        assert!(on_video.commentable_type.is::<support::Video>());
        assert_eq!((on_post.lft, on_post.rgt, on_post.depth), (1, 2, 0));
        assert_ne!(
            on_post.thread, on_video.thread,
            "each top-level comment starts a thread"
        );
        assert_eq!(on_post.author_id, Some(ann.id));
        assert_eq!(on_post.status, Status::Approved, "users are approved by default");

        let loaded = Comment::on(hello.clone())
            .with((Comment::commentable, Comment::author))
            .get()
            .await?;
        assert_eq!(loaded.len(), 1, "a video's comment never shows under a post");
        assert_eq!(
            loaded[0].author.as_ref().map(|author| author.name.as_str()),
            Some("Ann")
        );
        assert!(matches!(&*loaded[0].commentable, support::Commentable::Post(p) if p.id == hello.id));
        Ok(())
    })
    .await
}

async fn guests_wait_for_a_moderator(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let hello = post("Hello").await?;
        let comment = Comment::post(hello, Author::guest(" Bob ", "bob@example.com"), "Hi").await?;
        assert_eq!(comment.status, Status::Pending);
        assert_eq!(comment.guest_name.as_deref(), Some("Bob"), "trimmed");
        assert_eq!(comment.author_id, None);

        let json = serde_json::to_value(&comment)?;
        assert!(
            json.get("guest_email").is_none(),
            "the email address is never serialized: {json}"
        );
        assert!(json.get("lft").is_none() && json.get("rgt").is_none(), "{json}");
        assert_eq!(json["guest_name"], "Bob");
        assert_eq!(json["status"], "pending");

        assert_eq!(Comment::pending().count().await?, 1);
        Ok(())
    })
    .await
}

async fn rejects_invalid_comments(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::configure(connection)
        .with_config(|config, _| config.section_mut::<CommentsConfig>().max_length = 10)
        .create();
    support::migrate(&app).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let hello = post("Hello").await?;

        let empty = Comment::post(hello.clone(), Author::user(&ann), "  \n ")
            .await
            .unwrap_err();
        assert!(error_is(&empty, &CommentError::EmptyBody), "{empty}");
        let long = Comment::post(hello.clone(), Author::user(&ann), "ééééééééééé")
            .await
            .unwrap_err();
        assert!(error_is(&long, &CommentError::BodyTooLong { max: 10 }), "{long}");
        assert!(
            Comment::post(hello.clone(), Author::user(&ann), "éééééééééé")
                .await
                .is_ok(),
            "10 characters fit"
        );
        let guest = Comment::post(hello.clone(), Author::guest("", "a@b.c"), "Hi")
            .await
            .unwrap_err();
        assert!(error_is(&guest, &CommentError::InvalidGuest), "{guest}");
        let guest = Comment::post(hello, Author::guest("Bob", "nope"), "Hi")
            .await
            .unwrap_err();
        assert!(error_is(&guest, &CommentError::InvalidGuest), "{guest}");
        assert_eq!(Comment::new_query().count().await?, 1, "nothing invalid was written");
        Ok(())
    })
    .await
}

async fn a_moderation_rule_decides(connection: ConnectionConfig) -> laravel::Result<()> {
    let provider = CommentsServiceProvider::new().moderate_with(async |comment| {
        Ok(if comment.body.contains("casino") {
            Status::Spam
        } else {
            Status::Approved
        })
    });
    let app = support::configure_with(connection, provider).create();
    support::migrate(&app).await?;
    app.scope(async || {
        let hello = post("Hello").await?;
        let guest = Author::guest("Bob", "bob@example.com");
        assert_eq!(
            Comment::post(hello.clone(), guest, "Hi").await?.status,
            Status::Approved
        );
        assert_eq!(Comment::post(hello, guest, "Best casino").await?.status, Status::Spam);
        Ok(())
    })
    .await
}

async fn replies_build_a_tree(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let (ann, bob) = (user("Ann").await?, user("Bob").await?);
        let hello = post("Hello").await?;
        let mut top = Comment::post(hello.clone(), Author::user(&ann), "Top").await?;
        let mut first = top.reply(Author::user(&bob), "First").await?;
        let second = top.reply(Author::user(&ann), "Second").await?;
        let deep = first.reply(Author::user(&ann), "Deep").await?;

        assert_eq!((top.lft, top.rgt), (1, 6), "the parent is reloaded by its own replies");
        assert_eq!(top.replies_count, 2);
        assert_eq!((first.lft, first.rgt), (2, 5), "and so is `first`");
        let top = support::reload(&top).await?;
        assert_eq!((top.lft, top.rgt), (1, 8));
        assert_eq!(first.replies_count, 1);
        assert_eq!((first.depth, deep.depth), (1, 2));
        assert_eq!(deep.thread, top.thread);
        assert_eq!(deep.commentable_id, hello.id);
        assert_eq!(second.parent_id, Some(top.id));

        let mut top = top;
        let pending = top.reply(Author::guest("Eve", "eve@example.com"), "Pending").await?;
        assert_eq!(pending.status, Status::Pending);
        let top = support::reload(&top).await?;
        assert_eq!(top.replies_count, 2, "only approved replies count");

        let mut pending = pending;
        let error = pending.reply(Author::user(&ann), "No").await.unwrap_err();
        assert!(
            error_is(&error, &CommentError::NotApproved { id: pending.id }),
            "{error}"
        );
        Ok(())
    })
    .await
}

async fn deep_replies_join_the_last_level(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::configure(connection)
        .with_config(|config, _| config.section_mut::<CommentsConfig>().max_depth = 2)
        .create();
    support::migrate(&app).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let mut top = Comment::post(post("Hello").await?, Author::user(&ann), "0").await?;
        let mut one = top.reply(Author::user(&ann), "1").await?;
        let mut two = one.reply(Author::user(&ann), "2").await?;
        let three = two.reply(Author::user(&ann), "3").await?;

        assert_eq!(three.depth, 2, "no deeper than the limit");
        assert_eq!(
            three.parent_id,
            Some(one.id),
            "it joins the replies of its parent's parent"
        );
        assert_eq!(support::reload(&one).await?.replies_count, 2);
        assert_eq!(support::reload(&two).await?.replies_count, 0);
        Ok(())
    })
    .await
}

async fn replies_can_be_turned_off(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::configure(connection)
        .with_config(|config, _| config.section_mut::<CommentsConfig>().max_depth = 0)
        .create();
    support::migrate(&app).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let mut top = Comment::post(post("Hello").await?, Author::user(&ann), "Top").await?;
        let error = top.reply(Author::user(&ann), "No").await.unwrap_err();
        assert!(error_is(&error, &CommentError::RepliesDisabled), "{error}");
        Ok(())
    })
    .await
}

async fn moderation_keeps_reply_counts(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let mut top = Comment::post(post("Hello").await?, Author::user(&ann), "Top").await?;
        let mut reply = top.reply(Author::guest("Bob", "bob@example.com"), "Hi").await?;
        assert_eq!(support::reload(&top).await?.replies_count, 0);

        reply.approve().await?;
        assert_eq!(reply.status, Status::Approved);
        assert!(reply.moderated_at.is_some());
        assert_eq!(support::reload(&top).await?.replies_count, 1);

        reply.approve().await?;
        assert_eq!(
            support::reload(&top).await?.replies_count,
            1,
            "approving twice counts once"
        );

        reply.mark_spam().await?;
        assert_eq!(reply.status, Status::Spam);
        assert_eq!(support::reload(&top).await?.replies_count, 0);

        reply.reject().await?;
        assert_eq!(support::reload(&top).await?.replies_count, 0);
        reply.set_status(Status::Approved).await?;
        assert_eq!(support::reload(&top).await?.replies_count, 1);
        Ok(())
    })
    .await
}

async fn edits_mark_the_comment(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let mut comment = Comment::post(post("Hello").await?, Author::user(&ann), "Typo").await?;
        assert!(comment.edited_at.is_none());

        comment.edit("Fixed").await?;
        assert_eq!(comment.body, "Fixed");
        assert!(comment.edited_at.is_some());
        assert_eq!(support::reload(&comment).await?.body, "Fixed");

        let error = comment.edit(" ").await.unwrap_err();
        assert!(error_is(&error, &CommentError::EmptyBody), "{error}");
        Ok(())
    })
    .await
}

async fn counts_visible_comments_without_n_plus_one(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let (hello, other) = (post("Hello").await?, post("Other").await?);
        let mut top = Comment::post(hello.clone(), Author::user(&ann), "A").await?;
        top.reply(Author::user(&ann), "B").await?;
        Comment::post(hello.clone(), Author::guest("Bob", "bob@example.com"), "Pending").await?;
        Comment::post(other.clone(), Author::user(&ann), "C").await?;

        let posts = Post::query()
            .with_count(Post::comments)
            .order_by(Post::id.asc())
            .get()
            .await?;
        assert_eq!(posts[0].comments.count(), 2, "replies count, pending comments don't");
        assert_eq!(posts[1].comments.count(), 1);
        Ok(())
    })
    .await
}

on_each_database! {
    posts_on_any_listed_model => "comments_post",
    guests_wait_for_a_moderator => "comments_guests",
    rejects_invalid_comments => "comments_invalid",
    a_moderation_rule_decides => "comments_rule",
    replies_build_a_tree => "comments_replies",
    deep_replies_join_the_last_level => "comments_depth",
    replies_can_be_turned_off => "comments_no_replies",
    moderation_keeps_reply_counts => "comments_moderation",
    edits_mark_the_comment => "comments_edit",
    counts_visible_comments_without_n_plus_one => "comments_count",
}

#[allow(dead_code)]
fn _users_are_commenters(user: &User) -> i64 {
    laravel_comments::Commenter::commenter_id(user)
}
