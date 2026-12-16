---
title: Reading threads
summary: Read a page of comment threads with authors, replies and reactions, sorted and cut to the depth you show.
order: 2
---

# Reading threads

```rust
let page = Comment::threads(post)
    .sort(Sort::Best)
    .depth(3)
    .viewer(&user)
    .page(2)
    .per_page(20)
    .get()
    .await?;
```

| Method | What it does | Without it |
|---|---|---|
| `.sort(..)` | `Oldest`, `Newest`, or `Best`: most reactions first | `Oldest` |
| `.depth(3)` | loads replies to this depth and counts the deeper ones | all of them |
| `.viewer(&user)` | marks this user's own reactions | none marked |
| `.page(2)` | which page, from 1 | the first |
| `.per_page(20)` | how many threads on it | 20 |

## What you get

The page is one value to serialize:

```json
{
  "threads": [
    {
      "id": 1,
      "visibility": "visible",
      "comment": { "id": 1, "body": "Great post!", "author": { "id": 1, "name": "Ann" }, "...": "..." },
      "reactions": { "like": 1 },
      "viewer_reactions": ["like"],
      "replies": [
        {
          "id": 2,
          "visibility": "deleted",
          "comment": null,
          "reactions": {},
          "viewer_reactions": [],
          "replies": [],
          "more_replies": 3
        }
      ],
      "more_replies": 0
    }
  ],
  "page": 1,
  "per_page": 20,
  "total": 1,
  "has_more": false
}
```

`visibility` says what to draw:

| Value | Meaning |
|---|---|
| `visible` | an approved comment |
| `deleted` | removed, but it has replies |
| `hidden` | not approved, but it has approved replies |

The last two have `"comment": null`: nothing of their text or author reaches the page. Their replies keep their
place.

## The rest of a thread

`more_replies` counts what `.depth(..)` left out. For a "continue this thread" page read the whole of it:

```rust
let thread = comment.thread_tree().get().await?;
```

## A link to one comment

"Bob replied to you" needs the page that shows the reply. Ask with the sort, page size and depth your page uses:

```rust
if let Some(place) = Comment::threads(post.clone()).sort(Sort::Best).depth(3).locate(&reply).await? {
    let anchor = place.cut_at.unwrap_or(place.comment_id);
    let url = format!("/posts/{}?sort=best&page={}#comment-{anchor}", post.id, place.page);
    // …
}
```

`cut_at` is there when the reply is deeper than the page loads: link to that comment, the one with "more replies".
`locate` gives `None` for a comment the pages don't show, such as a pending one.

## How many comments

With the relation from [the first steps](../start/first-comments.md#3-the-relation) each post gets its count in the
same query:

```rust
let posts = Post::query().with_count(Post::comments).get().await?;
let count = posts[0].comments.count();
```

## Any other query

`Comment::on(post)` is a query over all comments of a model, in any status. `filter`, `with` and `paginate` work as on
every model.
