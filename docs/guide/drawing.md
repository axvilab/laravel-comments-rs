---
title: Drawing the threads
summary: A template that draws comment threads with replies, reactions and removed comments.
order: 10
---

# Drawing the threads

Give a page of threads to your view:

```rust
let page = Comment::threads(post).get().await?;
Ok(view("comments.thread", data! { page }))
```

This template draws all of it. The loop calls itself for the replies:

```html
{% for node in page.threads recursive %}
<article id="comment-{{ node.id }}">
  {% if node.visibility == "visible" %}
    {% set comment = node.comment %}
    <header>
      <strong>{{ comment.author.name if comment.author else comment.guest_name }}</strong>
      {% if comment.edited_at %}<small>edited</small>{% endif %}
    </header>
    <p>{{ comment.body }}</p>
    <footer>
      {% for reaction, count in node.reactions|items %}
        <button class="{{ 'mine' if reaction in node.viewer_reactions }}">{{ reaction }} {{ count }}</button>
      {% endfor %}
    </footer>
  {% elif node.visibility == "deleted" %}
    <p class="placeholder">This comment was removed.</p>
  {% else %}
    <p class="placeholder">This comment is hidden.</p>
  {% endif %}
  {% if node.replies %}<div class="replies">{{ loop(node.replies) }}</div>{% endif %}
  {% if node.more_replies %}<a href="/comments/{{ node.id }}">{{ node.more_replies }} more replies</a>{% endif %}
</article>
{% endfor %}
```

The buttons do nothing yet: send them to routes of yours that call
[`toggle_reaction`](reactions.md).

## Inertia

Pass the page as a prop. `threads` is a tree, so one component that draws a comment and itself for its `replies` is
enough.

## htmx

Answer a post with the thread drawn again, and swap it in place.
