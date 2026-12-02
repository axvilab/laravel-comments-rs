mod support;

use std::sync::{Arc, Mutex};

use laravel::config::database::ConnectionConfig;
use laravel::event::Event;
use laravel_comments::events::UserMentioned;
use laravel_comments::{Author, CommentMention, CommentModel, mentions};

use crate::support::{Comment, on_each_database, post, user};

#[test]
fn finds_names_but_not_addresses_or_code() {
    assert_eq!(
        mentions("@ann hi @Bob, @bob again"),
        ["ann", "bob"],
        "lowercased, each once"
    );
    assert_eq!(
        mentions("Thanks @ann. And @bob-smith!"),
        ["ann", "bob-smith"],
        "punctuation ends a name"
    );
    assert_eq!(
        mentions("Write to ann@example.com"),
        Vec::<String>::new(),
        "not inside a word"
    );
    assert_eq!(mentions("`@ann` and\n```\n@bob\n```\n@carol"), ["carol"], "not in code");
    assert_eq!(mentions("@ @. @-x @_ok"), ["_ok"]);
    assert_eq!(
        mentions(&format!("@{}", "a".repeat(65))),
        Vec::<String>::new(),
        "64 characters at most"
    );
    assert_eq!(mentions("Привіт @олена"), ["олена"]);
    assert_eq!(mentions("(@ann)"), ["ann"]);
}

async fn mentions_are_announced_once(connection: ConnectionConfig) -> laravel::Result<()> {
    let seen: Arc<Mutex<Vec<(i64, i64)>>> = Arc::default();
    let log = seen.clone();
    let app = support::configure_with(connection, support::with_mentions())
        .with_events(move |events, _| {
            events.listen(move |event: Event<UserMentioned>| {
                log.lock().unwrap().push((event.comment_id, event.user_id));
                async {}
            });
        })
        .create();
    support::migrate(&app).await?;
    let ids = app
        .scope(async || {
            let (ann, bob, carol) = (user("Ann").await?, user("Bob").await?, user("Carol").await?);
            let hello = post("Hello").await?;

            // Ann mentions Bob, and herself, which doesn't count.
            let mut comment = Comment::post(hello.clone(), Author::user(&ann), "@bob @ann see this").await?;
            // An edit that adds Carol announces only Carol; the same text again announces nobody.
            comment.edit("@bob @carol see this").await?;
            comment.edit("@bob @carol see this!").await?;
            // An edit that drops Bob forgets the mention, without an event.
            comment.edit("@carol only").await?;

            // A guest's pending comment announces at approval, once.
            let mut pending = Comment::post(hello, Author::guest("Eve", "eve@example.com"), "Hi @bob").await?;
            let before_approval = seen.lock().unwrap().len();
            pending.approve().await?;
            pending.mark_spam().await?;
            pending.approve().await?;

            let mentioned: Vec<i64> = CommentMention::query()
                .filter(CommentMention::comment_id.eq(comment.id))
                .pluck(CommentMention::user_id)
                .await?;
            assert_eq!(mentioned, [carol.id]);
            Ok::<_, laravel::Error>((comment.id, pending.id, bob.id, carol.id, before_approval))
        })
        .await?;
    let (comment, pending, bob, carol, before_approval) = ids;
    assert_eq!(before_approval, 2, "nothing for the pending comment before approval");
    assert_eq!(
        *seen.lock().unwrap(),
        [(comment, bob), (comment, carol), (pending, bob)]
    );
    Ok(())
}

async fn mentions_are_off_without_a_rule(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let (ann, _bob) = (user("Ann").await?, user("Bob").await?);
        let comment = Comment::post(post("Hello").await?, Author::user(&ann), "@bob hi").await?;
        let count = CommentMention::query()
            .filter(CommentMention::comment_id.eq(comment.id))
            .count()
            .await?;
        assert_eq!(count, 0);
        Ok(())
    })
    .await
}

on_each_database! {
    mentions_are_announced_once => "comments_mentions",
    mentions_are_off_without_a_rule => "comments_no_mentions",
}
