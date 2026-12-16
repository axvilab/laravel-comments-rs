---
title: Mentions
summary: Find users by @name in a comment and tell each of them once.
order: 6
---

# Mentions

Tell the provider how to find users by name:

```rust
CommentsServiceProvider::new().mentions_with(async |names: Vec<String>| {
    User::query().filter(User::username.is_in(names)).pluck(User::id).await
})
```

It gets the names in lower case and answers with the users' keys. From then on `@ann` in a comment mentions Ann. An
email address doesn't, nor does anything in `` `code` ``.

## Tell them

Each mentioned user gets one `UserMentioned` event. What to send is up to your listener:

```rust
#[listener]
pub async fn notify_mentioned(event: Event<UserMentioned>) -> laravel::Result<()> {
    let user = User::find_or_fail(event.user_id).await?;
    // …
    Ok(())
}
```

It comes once the comment can be seen: at posting, or when a moderator approves it. An edit tells only those it adds.
Nobody is told about their own comment.
