---
title: Moderation
summary: Decide which comments show at once, work through the ones that wait and keep spam out.
order: 3
---

# Moderation

A comment is `pending`, `approved`, `spam` or `rejected`. Only approved ones are shown.

## Which show at once

```ini
COMMENTS_AUTO_APPROVE=users
```

`users` approves your users and lets guests wait. The others are `everyone` and `nobody`.

## A rule of your own

Give the provider a closure. It sees each new comment and answers with its status:

```rust
CommentsServiceProvider::new().moderate_with(async |comment: laravel_comments::NewComment| {
    if comment.body.contains("casino") {
        return Ok(Status::Spam);
    }
    Ok(if comment.author_id.is_some() { Status::Approved } else { Status::Pending })
})
```

This is the place to ask a spam service.

## The queue

```rust
for mut comment in Comment::pending().limit(50).get().await? {
    comment.approve().await?;
}
```

`reject()` and `mark_spam()` are the other two answers. Each tells the rest of the application with
[an event](../reference/events.md).

The package doesn't ask who calls them: check that in your route, as [Who may do what](permissions.md) shows.
