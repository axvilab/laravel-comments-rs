---
title: Laravel Comments
summary: Threaded comments for any Laravel Rust model, with replies, moderation, reactions and mentions.
order: 1
---

# Laravel Comments

Comments for any model of a Laravel Rust application: posts, products, tasks.

```rust
let mut comment = Comment::post(post.clone(), Author::user(&user), "Great post!").await?;
comment.reply(Author::guest("Ann", "ann@example.com"), "I agree").await?;

let page = Comment::threads(post).sort(Sort::Best).get().await?;
```

`page` holds the threads with their authors, replies and reactions, ready for JSON or a template.

## What it does

- [Replies](guide/posting.md) to any depth you allow, by users or by guests.
- [Moderation](guide/moderation.md): pending, approved, spam and rejected, with a rule of your own.
- [Reactions](guide/reactions.md), one of each kind per user, even when two requests come at once.
- [Mentions](guide/mentions.md) of users by `@name`.
- [Editing and removing](guide/editing.md) that never breaks a thread.
- [Events](reference/events.md) for notifications, and [live updates](guide/live-updates.md) of open pages.

A page of threads takes [seven queries](reference/how-it-works.md), however many comments are on it.

It works on SQLite, PostgreSQL, MySQL and MariaDB.

## What it leaves to you

The package has no look of its own: it gives the data, and [you draw it](guide/drawing.md) with a template, Inertia
or htmx.

## Begin here

[Install it](start/installation.md), then put [comments under a post](start/first-comments.md).
