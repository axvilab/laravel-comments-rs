mod support;

use std::sync::{Arc, Mutex};

use laravel::config::database::ConnectionConfig;
use laravel::event::Event;
use laravel_comments::events::{
    CommentApproved, CommentDeleted, CommentEdited, CommentModerated, CommentPosted, ReactionAdded, ReactionRemoved,
};
use laravel_comments::{Author, CommentModel, Status};

use crate::support::{Comment, on_each_database, post, user};

#[allow(clippy::many_single_char_names)]
async fn every_change_dispatches_an_event(connection: ConnectionConfig) -> laravel::Result<()> {
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = |seen: &Arc<Mutex<Vec<String>>>, line: String| seen.lock().unwrap().push(line);
    let (a, b, c, d, e, f, g) = (
        seen.clone(),
        seen.clone(),
        seen.clone(),
        seen.clone(),
        seen.clone(),
        seen.clone(),
        seen.clone(),
    );
    let app = support::configure(connection)
        .with_events(move |events, _| {
            events.listen(move |event: Event<CommentPosted>| {
                log(
                    &a,
                    format!(
                        "posted {} {:?} {}",
                        event.commentable_type,
                        event.status,
                        event.parent_id.is_some()
                    ),
                );
                async {}
            });
            events.listen(move |event: Event<CommentApproved>| {
                log(&b, format!("approved {}", event.comment_id > 0));
                async {}
            });
            events.listen(move |event: Event<CommentModerated>| {
                log(&c, format!("moderated {:?} -> {:?}", event.from, event.to));
                async {}
            });
            events.listen(move |_: Event<CommentEdited>| {
                log(&d, "edited".into());
                async {}
            });
            events.listen(move |event: Event<CommentDeleted>| {
                log(&e, format!("deleted placeholder={}", event.placeholder));
                async {}
            });
            events.listen(move |event: Event<ReactionAdded>| {
                log(&f, format!("reacted {}", event.reaction));
                async {}
            });
            events.listen(move |event: Event<ReactionRemoved>| {
                log(&g, format!("unreacted {}", event.reaction));
                async {}
            });
        })
        .create();
    support::migrate(&app).await?;
    app.scope(async || {
        let ann = user("Ann").await?;
        let mut top = Comment::post(post("Hello").await?, Author::user(&ann), "Top").await?;
        let mut reply = top.reply(Author::guest("Bob", "bob@example.com"), "Reply").await?;
        reply.approve().await?;
        reply.edit("Edited").await?;
        reply.react(&ann, "like").await?;
        reply.unreact(&ann, "like").await?;
        top.clone().remove().await?;
        reply.remove().await?;
        Ok::<(), laravel::Error>(())
    })
    .await?;

    assert_eq!(
        *seen.lock().unwrap(),
        [
            format!("posted post {:?} false", Status::Approved),
            format!("posted post {:?} true", Status::Pending),
            "moderated Pending -> Approved".to_owned(),
            "approved true".to_owned(),
            "edited".to_owned(),
            "reacted like".to_owned(),
            "unreacted like".to_owned(),
            "deleted placeholder=true".to_owned(),
            "deleted placeholder=false".to_owned(),
            "deleted placeholder=false".to_owned(),
        ]
    );
    Ok(())
}

on_each_database! {
    every_change_dispatches_an_event => "comments_events",
}
