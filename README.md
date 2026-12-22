<p align="center">
  <img src="https://raw.githubusercontent.com/axvilab/laravel-comments-rs/main/assets/logo.png" alt="laravel-comments" width="128">
</p>

# laravel-comments

[![Crates.io](https://img.shields.io/crates/v/laravel-comments.svg)](https://crates.io/crates/laravel-comments)
[![Docs.rs](https://docs.rs/laravel-comments/badge.svg)](https://docs.rs/laravel-comments)
[![CI](https://github.com/axvilab/laravel-comments-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/axvilab/laravel-comments-rs/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Comments for any model of a [Laravel Rust](https://crates.io/crates/laravel-rust) application: posts,
products, tasks. Replies, moderation, reactions, mentions and events, with a page of threads read in seven
queries however many comments it holds.

```rust
let mut comment = Comment::post(post.clone(), Author::user(&user), "Great post!").await?;
comment.reply(Author::guest("Ann", "ann@example.com"), "I agree").await?;

let page = Comment::threads(post).sort(Sort::Best).get().await?;
```

`page` is ready for JSON or a template. The package has no look of its own: you draw the comments with a
template, Inertia or htmx.

## Features

- Comments by users and by guests, on every model you list, checked at compile time
- Replies to any depth you allow, sorted by oldest, newest or best
- Moderation with a rule of your own, such as a spam check
- Removing a comment never breaks its thread, and earlier texts are kept
- Likes and any other reactions, one of each kind per user
- `@name` mentions, a ready policy, a rate limit, safe Markdown, live updates
- SQLite, PostgreSQL, MySQL and MariaDB

## Installation

```toml
[dependencies]
laravel-comments = "0.6"
```

On MySQL and MariaDB add `features = ["mysql"]`. Register the provider in `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(CommentsServiceProvider::new());
    })
```

```shell
laravel migrate
```

Then declare the model:

```rust
#[morph]
pub enum Commentable {
    Post(Post),
}

laravel_comments::comment_model! {
    pub struct Comment {
        commentable: Commentable,
        author: User,
    }
}
```

[Comments under a post](https://github.com/axvilab/laravel-comments-rs/blob/main/docs/start/first-comments.md) goes on
from here, with the routes.

## Documentation

- [Start](https://github.com/axvilab/laravel-comments-rs/blob/main/docs/index.md)
- [Reading threads](https://github.com/axvilab/laravel-comments-rs/blob/main/docs/guide/reading.md)
- [Moderation](https://github.com/axvilab/laravel-comments-rs/blob/main/docs/guide/moderation.md)
- [Drawing the threads](https://github.com/axvilab/laravel-comments-rs/blob/main/docs/guide/drawing.md)
- [Settings](https://github.com/axvilab/laravel-comments-rs/blob/main/docs/reference/settings.md) and
  [events](https://github.com/axvilab/laravel-comments-rs/blob/main/docs/reference/events.md)
- [Every page](https://github.com/axvilab/laravel-comments-rs/tree/main/docs)

## Testing

```shell
cargo test --features markdown
```

runs on SQLite, in memory. For PostgreSQL and MySQL:

```shell
docker compose up -d
COMMENTS_TEST_POSTGRES_URL=postgres://postgres:secret@127.0.0.1:55432/postgres \
COMMENTS_TEST_MYSQL_URL=mysql://root:secret@127.0.0.1:53306/comments \
    cargo test --features postgres,mysql,markdown
```

## Support

If laravel-comments saves you time, you can support its development by getting one of my books. They're about Rust and Laravel Rust, written for Laravel developers: [axvi.dev/books](https://axvi.dev/books).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without
any additional terms or conditions.
