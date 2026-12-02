mod support;

use std::net::{IpAddr, Ipv4Addr};

use laravel::config::database::ConnectionConfig;
use laravel::rate_limit::TooManyAttempts;
use laravel::time::ToSpan;
use laravel_comments::{Author, CommentModel, CommentRevision, CommentsConfig, throttle};

use crate::support::{Comment, CommentPolicy, on_each_database, post, user};

async fn edits_keep_revisions(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let mut comment = Comment::post(post("Hello").await?, Author::user(&ann), "First").await?;
        comment.edit("Second").await?;
        comment.edit("Second").await?;
        comment.edit("Third").await?;

        let texts: Vec<String> = comment.revisions().pluck(CommentRevision::body).await?;
        assert_eq!(
            texts,
            ["Second", "First"],
            "newest first, nothing for an unchanged text"
        );

        // A comment that becomes a placeholder loses its earlier texts with its text.
        let mut top = comment;
        top.reply(Author::user(&ann), "Reply").await?;
        let top = support::reload(&top).await?;
        top.clone().remove().await?;
        assert_eq!(top.revisions().count().await?, 0);
        Ok(())
    })
    .await
}

async fn revisions_can_be_turned_off(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::configure(connection)
        .with_config(|config, _| config.section_mut::<CommentsConfig>().revisions = false)
        .create();
    support::migrate(&app).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let mut comment = Comment::post(post("Hello").await?, Author::user(&ann), "First").await?;
        comment.edit("Second").await?;
        assert_eq!(comment.revisions().count().await?, 0);
        assert_eq!(comment.body, "Second");
        Ok(())
    })
    .await
}

async fn the_default_policy(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::configure(connection)
        .with_config(|config, _| config.section_mut::<CommentsConfig>().edit_window = 10)
        .create();
    support::migrate(&app).await?;
    let (ann, bob, moderator) = app
        .scope(async || Ok::<_, laravel::Error>((user("Ann").await?, user("Bob").await?, user("Moderator").await?)))
        .await?;
    let (comment, pending) = app
        .scope(async || {
            let hello = post("Hello").await?;
            let comment = Comment::post(hello.clone(), Author::user(&ann), "Mine").await?;
            let pending = Comment::post(hello, Author::guest("Eve", "eve@example.com"), "Wait").await?;
            Ok::<_, laravel::Error>((comment, pending))
        })
        .await?;

    app.scope(async || {
        assert!(CommentPolicy::update(&ann, &comment), "authors edit their own");
        assert!(!CommentPolicy::update(&bob, &comment), "not others'");
        assert!(CommentPolicy::update(&moderator, &comment), "moderators edit any");
        assert!(CommentPolicy::delete(&ann, &comment) && !CommentPolicy::delete(&bob, &comment));
        assert!(CommentPolicy::delete(&moderator, &comment));
        assert!(CommentPolicy::reply(&bob, &comment) && !CommentPolicy::reply(&bob, &pending));
        assert!(CommentPolicy::moderate(&moderator) && !CommentPolicy::moderate(&ann));
        Ok::<_, laravel::Error>(())
    })
    .await?;

    app.travel(11.minutes());
    app.scope(async || {
        assert!(!CommentPolicy::update(&ann, &comment), "the edit window closed");
        assert!(CommentPolicy::update(&moderator, &comment));
        let mut top = comment.clone();
        top.reply(Author::user(&bob), "Reply").await?;
        top.clone().remove().await?;
        let placeholder = support::reload(&top).await?;
        assert!(
            !CommentPolicy::update(&moderator, &placeholder),
            "nobody edits a placeholder"
        );
        Ok(())
    })
    .await
}

async fn posting_is_throttled(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::configure(connection)
        .with_config(|config, _| config.section_mut::<CommentsConfig>().rate_limit = 2)
        .create();
    support::migrate(&app).await?;
    app.scope(async || {
        let (ann, bob) = (user("Ann").await?, user("Bob").await?);
        let ip = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 7));
        throttle(Author::user(&ann), ip).await?;
        throttle(Author::user(&ann), ip).await?;
        let error = throttle(Author::user(&ann), ip).await.unwrap_err();
        assert!(error.downcast_ref::<TooManyAttempts>().is_some(), "{error}");
        throttle(Author::user(&bob), ip).await?;

        let guest = Author::<support::User>::guest("Eve", "eve@example.com");
        throttle(guest, ip).await?;
        throttle(guest, ip).await?;
        assert!(throttle(guest, ip).await.is_err(), "guests by their address");
        throttle(guest, IpAddr::V4(Ipv4Addr::new(203, 0, 113, 8))).await?;
        Ok(())
    })
    .await
}

on_each_database! {
    edits_keep_revisions => "comments_revisions",
    revisions_can_be_turned_off => "comments_no_revisions",
    the_default_policy => "comments_policy",
    posting_is_throttled => "comments_throttle",
}
