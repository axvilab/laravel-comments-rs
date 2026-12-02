mod support;

use laravel::config::database::ConnectionConfig;
use laravel::time::ToSpan;
use laravel_comments::{Author, CommentModel, Location, Sort};

use crate::support::{Comment, on_each_database, post, user};

/// For every sort and page size, the page `locate` names holds the comment's thread.
async fn locate_names_the_page_that_shows_the_thread(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    let (ann, hello) = app
        .scope(async || Ok::<_, laravel::Error>((user("Ann").await?, post("Hello").await?)))
        .await?;
    app.freeze_second();
    let mut tops = Vec::new();
    for index in 0..25_i64 {
        // Some threads share a posting time, so ties are broken by key as on the pages.
        if index % 3 == 0 {
            app.travel(1.minute());
        }
        let top = app
            .scope(async || Comment::post(hello.clone(), Author::user(&ann), &format!("Top {index}")).await)
            .await?;
        tops.push(top);
    }
    let likers = app
        .scope(async || {
            let mut likers = Vec::new();
            for index in 0..4 {
                likers.push(user(&format!("Liker {index}")).await?);
            }
            Ok::<_, laravel::Error>(likers)
        })
        .await?;
    app.scope(async || {
        // Reactions give a different order for `Best`, with ties.
        for (index, top) in tops.iter().enumerate() {
            for liker in likers.iter().take(index % 5) {
                top.react(liker, "like").await?;
            }
        }
        Ok::<_, laravel::Error>(())
    })
    .await?;

    for sort in [Sort::Oldest, Sort::Newest, Sort::Best] {
        for per_page in [1, 7, 10, 25] {
            for top in &tops {
                let hello = hello.clone();
                let (place, page) = app
                    .scope(async move || {
                        let threads = || Comment::threads(hello.clone()).sort(sort).per_page(per_page);
                        let place = threads().locate(top).await?.expect("the thread is shown");
                        let page = threads().page(place.page).get().await?;
                        Ok::<_, laravel::Error>((place, page))
                    })
                    .await?;
                assert_eq!(place.thread_id, top.id);
                assert!(
                    page.threads.iter().any(|node| node.id == top.id),
                    "{sort:?}, {per_page} a page: {} isn't on page {}",
                    top.body,
                    place.page
                );
            }
        }
    }
    Ok(())
}

async fn locate_replies_and_deep_comments(connection: ConnectionConfig) -> laravel::Result<()> {
    let app = support::app(connection).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let (hello, other) = (post("Hello").await?, post("Other").await?);
        let mut top = Comment::post(hello.clone(), Author::user(&ann), "Top").await?;
        let mut one = top.reply(Author::user(&ann), "1").await?;
        let mut two = one.reply(Author::user(&ann), "2").await?;
        let three = two.reply(Author::user(&ann), "3").await?;

        let shallow = Comment::threads(hello.clone()).locate(&three).await?;
        assert_eq!(
            shallow,
            Some(Location {
                page: 1,
                thread_id: top.id,
                comment_id: three.id,
                cut_at: None
            })
        );
        let cut = Comment::threads(hello.clone()).depth(1).locate(&three).await?;
        assert_eq!(
            cut.and_then(|place| place.cut_at),
            Some(one.id),
            "the link goes to `1`'s more replies"
        );

        assert_eq!(
            Comment::threads(other).locate(&three).await?,
            None,
            "another post's threads"
        );

        let mut hidden = Comment::post(hello.clone(), Author::guest("Eve", "eve@example.com"), "Pending").await?;
        assert_eq!(
            Comment::threads(hello.clone()).locate(&hidden).await?,
            None,
            "nothing shown in its thread"
        );
        hidden.approve().await?;
        assert!(Comment::threads(hello).locate(&hidden).await?.is_some());
        Ok(())
    })
    .await
}

on_each_database! {
    locate_names_the_page_that_shows_the_thread => "comments_locate_pages",
    locate_replies_and_deep_comments => "comments_locate_deep",
}
