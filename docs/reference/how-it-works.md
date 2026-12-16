---
title: How it works
summary: How Laravel Comments keeps trees, counts and locks, for those who tune a busy site or add columns.
order: 3
---

# How it works

You don't need this to use the package.

## One tree for each thread

Every top-level comment starts a tree of its own, a nested set kept by
[`laravel-nestedset`](https://crates.io/crates/laravel-nestedset). A thread is read with one query. A reply changes and
locks only its own thread, so the threads of a busy post don't wait for each other.

## Counts are kept, not counted

The numbers of replies and reactions are columns, changed in the same transaction as what they count. Pages read
numbers and never count rows.

## Seven queries for a page

The number of threads, the top-level comments, their authors, the replies, their authors, the reaction counts and the viewer's
own reactions. The package's tests check that it stays so for any number of comments.

## Writes at the same moment

PostgreSQL locks a thread with an advisory lock, and MySQL, with the `mysql` feature, with a named one. If the database
still stops a write because of a deadlock, the package runs it again, up to five times. Inside a transaction of your own
it runs once: only the outermost transaction can be repeated.

## Columns of your own

`comment_model!` writes a plain model and implements two traits for it, `CommentModel` and
`laravel_nestedset::NestedSet`. To add columns, write the model yourself and implement both as the macro does.
