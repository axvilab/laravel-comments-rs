---
title: Reactions
summary: Likes, hearts and any reactions you allow, counted without a query per comment.
order: 5
---

# Reactions

Name the ones you want. Without the setting there is only `like`:

```ini
COMMENTS_REACTIONS=like,heart,laugh
```

```rust
comment.react(&user, "like").await?;
comment.unreact(&user, "like").await?;
comment.toggle_reaction(&user, "heart").await?;
```

`react` and `unreact` answer whether anything changed, and `toggle_reaction` whether the reaction is there now.

A user leaves one reaction of each kind on a comment. A double click or two requests at once still make one. Only approved
comments take them.

## On a page

Each comment of [a page of threads](reading.md) carries its counts in `reactions`. With `.viewer(&user)` it also has
`viewer_reactions`, to mark the buttons this user pressed.

For a list of your own there is one query for each:

```rust
let counts = laravel_comments::reaction_counts(&ids).await?;
let mine = laravel_comments::reactions_of(user.id, &ids).await?;
```
