---
title: Events
summary: The events Laravel Comments sends when a comment is posted, moderated, edited, removed, liked or mentions a user.
order: 2
---

# Events

Every change sends one. They carry keys, so a listener loads what it needs:

```rust
#[listener]
pub async fn notify_the_author(event: Event<CommentPosted>) -> laravel::Result<()> {
    let Some(parent_id) = event.parent_id else {
        return Ok(());
    };
    let parent = Comment::find_or_fail(parent_id).await?;
    // …
    Ok(())
}
```

They are in `laravel_comments::events`:

| Event | When | Fields |
|---|---|---|
| `CommentPosted` | A comment or reply was posted | `comment_id`, `commentable_type`, `commentable_id`, `parent_id`, `author_id`, `status` |
| `CommentModerated` | A moderator changed the status | `comment_id`, `commentable_type`, `commentable_id`, `from`, `to` |
| `CommentApproved` | A moderator approved a comment | `comment_id`, `commentable_type`, `commentable_id` |
| `CommentEdited` | The text was edited | `comment_id`, `commentable_type`, `commentable_id`, `status` |
| `CommentDeleted` | A comment was removed | `comment_id`, `commentable_type`, `commentable_id`, `placeholder`, `status` |
| `ReactionAdded` | Someone reacted | `comment_id`, `commentable_type`, `commentable_id`, `user_id`, `reaction` |
| `ReactionRemoved` | Someone took a reaction back | `comment_id`, `commentable_type`, `commentable_id`, `user_id`, `reaction` |
| `UserMentioned` | A visible comment mentions a user | `comment_id`, `commentable_type`, `commentable_id`, `user_id`, `author_id` |
