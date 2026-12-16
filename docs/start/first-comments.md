---
title: Comments under a post
summary: Declare the comment model, then post, reply and read threads in a Laravel Rust application.
order: 2
---

# Comments under a post

Four steps: who writes, what is commented on, the relation, the routes.

## 1. Who writes

Tell the package the key of your user, in `src/models/user.rs`:

```rust
impl Commenter for User {
    fn commenter_id(&self) -> i64 {
        self.id
    }
}
```

## 2. What is commented on

In `src/models/comment.rs` list the models that take comments, and declare the comment model:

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

`Comment` is a regular model, so everything you know about models works on it. To allow comments on products too, add
`Product(Product)` to the enum. A comment on a model that isn't there doesn't compile.

## 3. The relation

A post knows its comments, the ones everyone may see:

```rust
#[model]
pub struct Post {
    pub id: i64,
    pub title: String,
    #[morph_many(Comment::commentable, filter = Comment::where_visible())]
    pub comments: MorphMany<Comment>,
}
```

## 4. The routes

```rust
#[laravel::input]
#[validate(authenticated)]
pub struct NewComment {
    #[validate(required, max_length(10000))]
    pub body: String,
}

/// `POST /posts/{post}/comments`
pub async fn store(
    post: Post,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewComment>,
) -> laravel::Result<Json<Comment>> {
    Ok(Json(Comment::post(post, Author::user(&user), &input.body).await?))
}

/// `POST /comments/{comment}/replies`
pub async fn reply(
    mut comment: Comment,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewComment>,
) -> laravel::Result<Json<Comment>> {
    Ok(Json(comment.reply(Author::user(&user), &input.body).await?))
}

/// `GET /posts/{post}/comments`, for guests and signed-in users
pub async fn index(post: Post, auth: Auth<User>) -> laravel::Result<Json<ThreadPage<Comment>>> {
    let mut threads = Comment::threads(post).sort(Sort::Best).depth(4);
    if let Some(user) = auth.user().await? {
        threads = threads.viewer(&user);
    }
    Ok(Json(threads.get().await?))
}
```

Import `laravel_comments::CommentModel` wherever you use comments: the methods come from it.

## Next

- [Draw the threads](../guide/drawing.md) on a page.
- Say [who may edit and moderate](../guide/permissions.md).
- [Limit how often](../guide/permissions.md#how-often) one person posts, before the form is public.
