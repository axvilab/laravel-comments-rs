---
title: Markdown
summary: Let people write comments in Markdown and show them as safe HTML.
order: 8
---

# Markdown

Turn on the feature:

```toml
laravel-comments = { version = "0.5", features = ["markdown"] }
```

Each visible comment of [a page of threads](reading.md) then has `body_html`. For one comment, or for any text:

```rust
let html = comment.body_html();
let preview = laravel_comments::markdown::to_html("**Hello**");
```

It is safe to print as it is. In a template that is `{{ node.body_html|safe }}`.

## What is taken out

- HTML in the text shows as text.
- Links lead only to `http`, `https` and `mailto` addresses, and get `rel="nofollow ugc noopener noreferrer"`.
- Pictures are dropped, so a comment can't load anything into your page.

The comment itself is kept as it was typed.
