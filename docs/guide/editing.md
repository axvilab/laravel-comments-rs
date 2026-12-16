---
title: Editing and removing
summary: Edit comments with their earlier texts kept, and remove them without breaking the thread.
order: 4
---

# Editing and removing

## Edit

```rust
comment.edit("Fixed a typo").await?;
```

`edited_at` is set, so the page can say "edited". The text before each edit is kept:

```rust
let earlier: Vec<CommentRevision> = comment.revisions().get().await?;
```

The newest comes first. `COMMENTS_REVISIONS=false` keeps none.

## Remove

```rust
let placeholder = comment.remove().await?;
```

- **A comment with replies** leaves an empty place, so the replies stay where they were. Its text, author, earlier texts
  and mentions are erased. `remove` answers `true`.
- **A comment without replies** is deleted with its reactions, and so are the empty places above it that have nothing
  left to hold.

## When the post is deleted

Its comments stay: the package can't know what you want. To delete them, do it in the post's `deleting` hook:

```rust
Comment::on(post).delete().await?;
```
