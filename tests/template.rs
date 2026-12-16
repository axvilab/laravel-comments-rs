mod support;

use laravel::prelude::*;
use laravel_comments::{Author, CommentModel};

use crate::support::{Comment, post, user};

/// The documentation's template renders a thread page, with placeholders, reactions, and the viewer's
/// own reactions, and escapes comment text.
#[tokio::test]
async fn the_documented_template_renders_a_page() -> laravel::Result<()> {
    let mut connection = laravel::config::database::ConnectionConfig::new("sqlite::memory:");
    connection.max_connections = 1;
    let app = support::configure(connection)
        .with_views(|views, _| {
            views.namespace("example", laravel::embed!("tests/views"));
        })
        .create();
    support::migrate(&app).await?;
    let html = app
        .scope(async || {
            let (ann, bob) = (user("Ann").await?, user("Bob").await?);
            let hello = post("Hello").await?;
            let mut top = Comment::post(hello.clone(), Author::user(&ann), "<b>Great</b> post").await?;
            let mut gone = top.reply(Author::user(&bob), "Removed").await?;
            let mut reply = gone.reply(Author::guest("Eve", "eve@example.com"), "Agreed").await?;
            reply.approve().await?;
            gone.remove().await?;
            top.react(&bob, "like").await?;
            let page = Comment::threads(hello).viewer(&bob).get().await?;
            Ok::<_, laravel::Error>(view("example::thread", data! { page }).render()?.into_string())
        })
        .await?;

    assert!(html.contains("<strong>Ann</strong>"), "{html}");
    assert!(
        html.contains("&lt;b&gt;Great&lt;/b&gt; post"),
        "comment text is escaped: {html}"
    );
    assert!(html.contains(r#"<button class="mine">like 1</button>"#), "{html}");
    assert!(html.contains("This comment was removed."), "{html}");
    assert!(
        html.contains("<strong>Eve</strong>"),
        "a guest's reply under the placeholder: {html}"
    );
    assert!(!html.contains("eve@example.com"), "{html}");
    Ok(())
}
