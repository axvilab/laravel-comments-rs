---
title: Installation
summary: Add threaded comments to a Laravel Rust application and create their tables.
order: 1
---

# Installation

You need Laravel Rust 0.4 and Rust 1.99 or later.

## Add the crate

```toml
[dependencies]
laravel-comments = "0.5"
```

It uses the database driver your application has on `laravel-rust`. On MySQL and MariaDB turn on one feature more:

```toml
laravel-comments = { version = "0.5", features = ["mysql"] }
```

It keeps replies written at the same moment from blocking each other.

## Register it

In `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(CommentsServiceProvider::new());
    })
```

## Create the tables

```shell
laravel migrate
```

The migrations come with the package. They make `comments` and four tables beside it, for reactions, their counts,
mentions and earlier texts.

Next: [comments under a post](first-comments.md).
