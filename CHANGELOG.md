# Changelog

All notable changes to this package are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the package follows
[Semantic Versioning](https://semver.org/).

## [0.7.0] - 2026-12-27

### Changed

- Laravel Rust 0.7 is required.

## [0.6.0] - 2026-12-22

### Changed

- Laravel Rust 0.5 is required.

## [0.5.1] - 2026-12-17

### Changed

- The documentation is in pages, in `docs/`, and the README is a short start. A test checks the code
  they show.

### Fixed

- The first example's `NewComment` says who may submit it, without which it didn't compile.

## [0.5.0] - 2026-12-16

### Changed

- Requires Laravel Rust 0.4. Applications on 0.3 stay on laravel-comments 0.4.
- Requires laravel-nestedset 0.5.

## [0.4.0] - 2026-12-09

### Changed

- Requires Laravel Rust 0.3 and laravel-nestedset 0.4. Applications on Laravel Rust 0.2 stay on
  laravel-comments 0.3.

## [0.3.1] - 2026-12-07

### Changed

- README: trimmed to what the package does today. No code changes.

## [0.3.0] - 2026-12-04

### Changed

- Requires `laravel-rust` 0.2 and laravel-nestedset 0.3. Applications on laravel-rust 0.1 stay on
  laravel-comments 0.2.

## [0.2.1] - 2026-12-03

### Added

- `Threads::locate`: the page a comment's thread is on, for a sort and page size, and the
  ancestor whose `more_replies` leads to a comment deeper than the page loads, for links from
  notifications. One counting query.

## [0.2.0] - 2026-12-03

### Added

- `@name` mentions: `CommentsServiceProvider::mentions_with` finds the users, `comment_mentions`
  keeps them, and `UserMentioned` announces each one once the comment is visible; the
  `mentions` function parses a text.
- Edit history: `comment_revisions` keeps the text before each edit, `comment.revisions()` reads
  it, `COMMENTS_REVISIONS` turns it off.
- `comment_policy!` and the `abilities` functions: authors edit within `COMMENTS_EDIT_WINDOW` and
  remove their own, moderators (`Commenter::is_moderator`) do everything.
- `throttle`: `COMMENTS_RATE_LIMIT` comments a minute per user or guest IP address.
- The `markdown` feature: `markdown::to_html`, `comment.body_html()`, and `body_html` on thread
  nodes, rendered with `pulldown-cmark` and cleaned with `ammonia`, tested against script and
  request injection.
- Broadcasting: with `COMMENTS_BROADCAST=public` or `private`, the events broadcast on
  `comments.{commentable_type}.{commentable_id}`, except for comments nobody else may see yet.

### Changed

- Every event carries `commentable_type` and `commentable_id`; `CommentEdited` and `CommentDeleted`
  also carry the comment's status. The events are `#[non_exhaustive]`.
- A removed comment that leaves a placeholder loses its earlier texts and mentions too.
- Editing a comment to the same text changes nothing.

## [0.1.0] - 2026-12-03

First release.

### Added

- `comment_model!`, which declares the application's comment model for its `#[morph]` enum of
  commentable models and its users model, and the `CommentModel` trait it implements.
- Posting on any listed model, checked at compile time, by users (`Commenter`) or guests.
- Threads of replies on `laravel-nestedset`, one tree per top-level comment, with
  `COMMENTS_MAX_DEPTH` and Reddit-style flattening below it.
- Reading threads a page at a time with `Comment::threads(..)`: sorting by oldest, newest, or
  best, a loading depth with `more_replies`, the viewer's reactions, placeholders for removed and
  unapproved comments, and a fixed number of queries per page.
- Moderation statuses (`pending`, `approved`, `spam`, `rejected`) with `COMMENTS_AUTO_APPROVE` or a
  rule set with `CommentsServiceProvider::moderate_with`, and `Comment::pending()`.
- Editing with `edited_at`, and removing that leaves a placeholder for comments with replies.
- Reactions from `COMMENTS_REACTIONS`, one of each per user under concurrent requests, counted in
  columns; `reaction_counts` and `reactions_of` for lists.
- `Comment::where_visible()` for counting comments on a model with `with_count`.
- Events: `CommentPosted`, `CommentModerated`, `CommentApproved`, `CommentEdited`,
  `CommentDeleted`, `ReactionAdded`, `ReactionRemoved`.
- Migrations for `comments`, `comment_reactions`, and `comment_reaction_counts`, and the
  `table.comments()` migration helper.
- The `mysql` feature: on MySQL and MariaDB, replies lock their thread with a named lock
  (laravel-nestedset 0.2.3), so writes to neighbouring threads don't deadlock, and several
  writes to one thread inside a transaction of the application's share the lock.
- Writes retry when the database aborts them for a deadlock, outside the application's own
  transactions.
- Tests on SQLite, PostgreSQL, and MySQL, including concurrent likes and replies, query counts,
  and the README's template.

[0.3.1]: https://github.com/axvilab/laravel-comments-rs/releases/tag/v0.3.1
[0.3.0]: https://github.com/axvilab/laravel-comments-rs/releases/tag/v0.3.0
[0.2.1]: https://github.com/axvilab/laravel-comments-rs/releases/tag/v0.2.1
[0.2.0]: https://github.com/axvilab/laravel-comments-rs/releases/tag/v0.2.0
[0.1.0]: https://github.com/axvilab/laravel-comments-rs/releases/tag/v0.1.0
