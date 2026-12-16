---
title: Posting and replying
summary: Post comments by users and guests, and nest replies as deep as you allow.
order: 1
---

# Posting and replying

```rust
let mut comment = Comment::post(post.clone(), Author::user(&user), "Great post!").await?;
let from_guest = Comment::post(post, Author::guest("Ann", "ann@example.com"), "Hi!").await?;
```

A guest gives a name and an email address. The address never reaches the JSON of a page.

By default a user's comment is visible at once and a guest's waits for [a moderator](moderation.md).

## Replies

```rust
let reply = comment.reply(Author::user(&user), "Thanks!").await?;
```

Any approved comment takes replies.

They nest eight levels deep, or as `COMMENTS_MAX_DEPTH` says. A reply to a comment on the last level stands beside that
comment instead of under it, so a thread never grows too narrow to read. `0` turns replies off.

## What is refused

| Why | Setting |
|---|---|
| the text is empty or longer than 10,000 characters | `COMMENTS_MAX_LENGTH` |
| the reply is to a comment that was removed or isn't approved | |
| a guest has no name or email address | |

Each is a [`CommentError`](https://docs.rs/laravel-comments/latest/laravel_comments/enum.CommentError.html), which your
route answers with status `422`.

The text is kept exactly as it was typed. Escape it when you show it, as templates do by themselves, or render it
[as Markdown](markdown.md).
