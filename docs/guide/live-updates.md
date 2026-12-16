---
title: Live updates
summary: Broadcast comment events so that open pages show new comments without a reload.
order: 9
---

# Live updates

Turn it on in `.env`, with Laravel Rust's
[broadcasting](https://github.com/laravel/rust-framework/blob/0.x/docs/broadcasting.md) set up:

```ini
COMMENTS_BROADCAST=private
```

`public` is the other choice. Every [event](../reference/events.md) then goes to the channel of the model the comment is
on: `private-comments.post.42` for the post 42. Authorize that channel as any private one.

A broadcast never carries the text. A page that hears one loads its thread again, through your route and its rules.

Nothing is sent about a comment that nobody else may see yet, nor about mentions.
