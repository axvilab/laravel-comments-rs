mod support;

use laravel::config::database::ConnectionConfig;
use laravel::time::ToSpan;
use laravel_comments::{Author, CommentModel, Sort, ThreadNode, ThreadPage, Visibility};
use laravel_nestedset::NestedSet;

use crate::support::{Comment, QueryCounter, on_each_database, post, user};

fn bodies(nodes: &[ThreadNode<Comment>]) -> Vec<String> {
    nodes
        .iter()
        .map(|node| match &node.comment {
            Some(comment) => comment.body.clone(),
            None => format!("[{:?}]", node.visibility),
        })
        .collect()
}

fn tree(nodes: &[ThreadNode<Comment>]) -> Vec<(String, Vec<String>)> {
    nodes
        .iter()
        .map(|node| (bodies(std::slice::from_ref(node))[0].clone(), bodies(&node.replies)))
        .collect()
}

async fn pages_sort_and_nest(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    let ann = app.scope(async || user("Ann").await).await?;
    let bob = app.scope(async || user("Bob").await).await?;
    let hello = app.scope(async || post("Hello").await).await?;
    app.freeze_second();

    let mut first = app
        .scope(async || Comment::post(hello.clone(), Author::user(&ann), "First").await)
        .await?;
    app.travel(1.minute());
    let mut second = app
        .scope(async || Comment::post(hello.clone(), Author::user(&bob), "Second").await)
        .await?;
    app.travel(1.minute());
    let third = app
        .scope(async || Comment::post(hello.clone(), Author::user(&ann), "Third").await)
        .await?;
    app.travel(1.minute());
    app.scope(async || {
        first.reply(Author::user(&bob), "First / a").await?;
        first.reply(Author::user(&ann), "First / b").await?;
        let liked = second.reply(Author::user(&ann), "Second / liked").await?;
        liked.react(&bob, "like").await?;
        third.react(&bob, "like").await?;
        Ok::<(), laravel::Error>(())
    })
    .await?;

    let page = |sort, page, per_page| {
        let hello = hello.clone();
        app.scope(async move || {
            Comment::threads(hello)
                .sort(sort)
                .page(page)
                .per_page(per_page)
                .get()
                .await
        })
    };

    let oldest: ThreadPage<Comment> = page(Sort::Oldest, 1, 10).await?;
    assert_eq!(oldest.total, 3);
    assert!(!oldest.has_more);
    assert_eq!(
        tree(&oldest.threads),
        [
            ("First".into(), vec!["First / a".into(), "First / b".into()]),
            ("Second".into(), vec!["Second / liked".into()]),
            ("Third".into(), vec![]),
        ]
    );

    let newest = page(Sort::Newest, 1, 2).await?;
    assert_eq!(bodies(&newest.threads), ["Third", "Second"]);
    assert_eq!(bodies(&newest.threads[1].replies), ["Second / liked"]);
    assert!(newest.has_more);
    let next = page(Sort::Newest, 2, 2).await?;
    assert_eq!(bodies(&next.threads), ["First"]);
    assert_eq!(
        bodies(&next.threads[0].replies),
        ["First / b", "First / a"],
        "replies sort too"
    );
    assert!(!next.has_more);

    let best = page(Sort::Best, 1, 10).await?;
    assert_eq!(bodies(&best.threads), ["Third", "First", "Second"]);
    assert_eq!(best.threads[0].reactions["like"], 1);

    let author = oldest.threads[0]
        .comment
        .as_ref()
        .and_then(|comment| comment.author.as_ref());
    assert_eq!(
        author.map(|author| author.name.as_str()),
        Some("Ann"),
        "authors are loaded"
    );
    Ok(())
}

async fn placeholders_keep_replies_in_place(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let hello = post("Hello").await?;
        let mut top = Comment::post(hello.clone(), Author::user(&ann), "Top").await?;
        let mut removed = top.reply(Author::user(&ann), "Removed").await?;
        removed.reply(Author::user(&ann), "Under removed").await?;
        let mut spam = top.reply(Author::user(&ann), "Spam").await?;
        spam.reply(Author::user(&ann), "Under spam").await?;
        let mut lone_spam = top.reply(Author::user(&ann), "Lone spam").await?;
        top.reply(Author::guest("Bob", "bob@example.com"), "Pending").await?;

        removed.remove().await?;
        spam.mark_spam().await?;
        lone_spam.mark_spam().await?;

        // A top-level comment marked as spam stays as a placeholder above its approved reply;
        // one without approved replies leaves the page, and isn't counted.
        let mut spam_top = Comment::post(hello.clone(), Author::user(&ann), "Spam top").await?;
        spam_top.reply(Author::user(&ann), "Under spam top").await?;
        spam_top.mark_spam().await?;
        let mut lone_spam_top = Comment::post(hello.clone(), Author::user(&ann), "Lone spam top").await?;
        lone_spam_top.mark_spam().await?;

        let page = Comment::threads(hello).get().await?;
        assert_eq!(page.total, 2);
        assert_eq!(bodies(&page.threads), ["Top", "[Hidden]"]);
        assert_eq!(bodies(&page.threads[1].replies), ["Under spam top"]);
        let top = &page.threads[0];
        assert_eq!(
            bodies(&top.replies),
            ["[Deleted]", "[Hidden]"],
            "pending and lone spam replies are left out"
        );
        assert_eq!(top.replies[0].visibility, Visibility::Deleted);
        assert!(
            top.replies[0].comment.is_none(),
            "a placeholder carries nothing of the comment"
        );
        assert_eq!(bodies(&top.replies[0].replies), ["Under removed"]);
        assert_eq!(bodies(&top.replies[1].replies), ["Under spam"]);

        let json = serde_json::to_value(&page)?;
        assert!(
            json.to_string().find("Spam\"").is_none(),
            "hidden text never reaches JSON: {json}"
        );
        assert!(!json.to_string().contains("bob@example.com"));
        Ok(())
    })
    .await
}

async fn depth_limits_what_loads(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let hello = post("Hello").await?;
        let mut top = Comment::post(hello.clone(), Author::user(&ann), "0").await?;
        let mut one = top.reply(Author::user(&ann), "1").await?;
        let mut two = one.reply(Author::user(&ann), "2").await?;
        two.reply(Author::user(&ann), "3a").await?;
        two.reply(Author::user(&ann), "3b").await?;

        let page = Comment::threads(hello).depth(2).get().await?;
        let two = &page.threads[0].replies[0].replies[0];
        assert_eq!(bodies(std::slice::from_ref(two)), ["2"]);
        assert!(two.replies.is_empty());
        assert_eq!(two.more_replies, 2);
        assert_eq!(page.threads[0].more_replies, 0);

        let whole = one.thread_tree().get().await?;
        assert_eq!(whole.threads.len(), 1);
        assert_eq!(
            bodies(&whole.threads),
            ["0"],
            "a thread reads from its top-level comment"
        );
        assert_eq!(bodies(&whole.threads[0].replies[0].replies[0].replies), ["3a", "3b"]);
        Ok(())
    })
    .await
}

async fn viewer_reactions_come_with_the_page(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let (ann, bob) = (user("Ann").await?, user("Bob").await?);
        let hello = post("Hello").await?;
        let mut top = Comment::post(hello.clone(), Author::user(&ann), "Top").await?;
        let reply = top.reply(Author::user(&bob), "Reply").await?;
        reply.react(&ann, "like").await?;
        top.react(&bob, "like").await?;

        let page = Comment::threads(hello.clone()).viewer(&ann).get().await?;
        assert_eq!(page.threads[0].viewer_reactions, Vec::<String>::new());
        assert_eq!(page.threads[0].replies[0].viewer_reactions, ["like"]);
        assert_eq!(page.threads[0].reactions["like"], 1);

        let anonymous = Comment::threads(hello).get().await?;
        assert_eq!(anonymous.threads[0].replies[0].viewer_reactions, Vec::<String>::new());
        Ok(())
    })
    .await
}

/// A page takes the same number of queries for 2 threads as for 12 with replies, reactions, and
/// authors: no query per comment.
async fn a_page_runs_a_fixed_number_of_queries(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let counter = QueryCounter::install();
        let viewer = user("Viewer").await?;
        let hello = post("Hello").await?;
        let mut counts = Vec::new();
        for threads in [2, 12] {
            let on = post(&format!("Post {threads}")).await?;
            for index in 0..threads {
                let author = user(&format!("User {threads}-{index}")).await?;
                let mut top = Comment::post(on.clone(), Author::user(&author), "Top").await?;
                let mut reply = top.reply(Author::user(&viewer), "Reply").await?;
                reply
                    .reply(Author::guest("Guest", "guest@example.com"), "Guest")
                    .await?;
                reply.react(&viewer, "like").await?;
                top.react(&author, "like").await?;
            }
            counter.start();
            let page = Comment::threads(on).viewer(&viewer).per_page(50).get().await?;
            let (queries, sql) = counter.stop();
            assert_eq!(page.threads.len(), threads);
            counts.push((queries, sql));
        }
        let _ = hello;
        // Count, top-level comments, their authors, replies, their authors, reaction counts,
        // and the viewer's reactions.
        assert_eq!(counts[0].0, 7, "{:#?}", counts[0].1);
        assert_eq!(counts[1].0, 7, "{:#?}", counts[1].1);
        Ok(())
    })
    .await
}

async fn concurrent_replies_keep_the_tree_valid(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let hello = post("Hello").await?;
        let top = Comment::post(hello.clone(), Author::user(&ann), "Top").await?;
        let replies = (0..12).map(|index| {
            let mut parent = top.clone();
            let ann = ann.clone();
            async move { parent.reply(Author::user(&ann), &format!("Reply {index}")).await }
        });
        let bodies: Vec<String> = (0..6).map(|index| format!("Top {index}")).collect();
        let posts = bodies
            .iter()
            .map(|body| Comment::post(hello.clone(), Author::user(&ann), body));
        let (replies, posts) = futures::join!(
            futures::future::try_join_all(replies),
            futures::future::try_join_all(posts)
        );
        assert_eq!((replies?.len(), posts?.len()), (12, 6));

        let top = support::reload(&top).await?;
        assert_eq!((top.lft, top.rgt, top.replies_count), (1, 26, 12));
        let report = Comment::check_tree().await?;
        assert!(!report.is_broken(), "{report:?}");
        Ok(())
    })
    .await
}

on_each_database! {
    pages_sort_and_nest => "comments_pages",
    placeholders_keep_replies_in_place => "comments_placeholders",
    depth_limits_what_loads => "comments_read_depth",
    viewer_reactions_come_with_the_page => "comments_viewer",
    a_page_runs_a_fixed_number_of_queries => "comments_queries",
    concurrent_replies_keep_the_tree_valid => "comments_concurrent_replies",
}
