# Changelog

All notable changes to this package are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the package follows
[Semantic Versioning](https://semver.org/).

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

[0.1.0]: https://github.com/axvilab/laravel-comments-rs/releases/tag/v0.1.0
