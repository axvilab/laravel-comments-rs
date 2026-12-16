---
title: Who may do what
summary: A ready policy for editing, removing and moderating comments, and a limit on how often one person posts.
order: 7
---

# Who may do what

One line declares a policy:

```rust
laravel_comments::comment_policy! {
    pub struct CommentPolicy for Comment
}
```

| Ability | Who |
|---|---|
| `update` | the author and moderators; nobody once the comment is removed |
| `delete` | the author and moderators |
| `reply` | anyone, to an approved comment |
| `moderate` | moderators |

Ask it as any policy:

```rust
user.authorize(CommentPolicy::update, &comment).await?;
```

## Moderators

Your user says who they are:

```rust
impl Commenter for User {
    fn commenter_id(&self) -> i64 {
        self.id
    }

    fn is_moderator(&self) -> bool {
        self.is_admin
    }
}
```

## A time to edit

`COMMENTS_EDIT_WINDOW=15` lets authors edit for 15 minutes after posting. Without it there is no limit, and moderators
never have one.

## Other rules

Write a policy of your own and call the ready answers where they suit you. They are the functions of
[`laravel_comments::abilities`](https://docs.rs/laravel-comments/latest/laravel_comments/abilities/index.html).

## How often

Call `throttle` before you post:

```rust
laravel_comments::throttle(Author::user(&user), request.ip()).await?;
```

Ten comments a minute are let through, or as many as `COMMENTS_RATE_LIMIT` says. Users are counted by their key and guests
by their IP address. Past the limit the answer is `429`, which says when to try again.
