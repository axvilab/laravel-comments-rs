---
title: Settings
summary: Every setting of Laravel Comments, what it does and its default.
order: 1
---

# Settings

In `.env`:

| Variable | Default | What it does |
|---|---|---|
| `COMMENTS_MAX_DEPTH` | `8` | how deep replies nest; `0` turns them off |
| `COMMENTS_MAX_LENGTH` | `10000` | the most characters in a comment |
| `COMMENTS_REACTIONS` | `like` | the reactions people may leave, with commas between |
| `COMMENTS_AUTO_APPROVE` | `users` | whose comments show at once: `everyone`, `users` or `nobody` |
| `COMMENTS_EDIT_WINDOW` | `0` | for how many minutes authors may edit; `0` is no limit |
| `COMMENTS_RATE_LIMIT` | `10` | how many comments a minute `throttle` lets through; `0` is no limit |
| `COMMENTS_REVISIONS` | `true` | whether the text before each edit is kept |
| `COMMENTS_BROADCAST` | `off` | whether events are broadcast: `off`, `public` or `private` |

Or in `src/app.rs`:

```rust
Application::configure().with_config(|config, _| {
    config.section_mut::<CommentsConfig>().reactions = vec!["like".into(), "heart".into()];
})
```

## Features of the crate

| Feature | What it adds |
|---|---|
| `markdown` | [comments as safe HTML](../guide/markdown.md) |
| `mysql` | locks for replies on MySQL and MariaDB; turn it on there |
| `sqlite`, `postgres` | that driver, if nothing else in your application names one |
