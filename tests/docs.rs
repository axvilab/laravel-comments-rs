//! The Rust code of the README and of the pages in `docs/` is code of this file, so a page can't show what doesn't
//! compile. `// …` on a page stands for what it leaves out.
#![allow(dead_code)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

mod app {
    use laravel::Application;
    use laravel::auth::{Auth, Authenticatable, RememberToken};
    use laravel::event::{Event, listener};
    use laravel::foundation::ApplicationBuilder;
    use laravel::hash::PasswordHash;
    use laravel::model::{MorphMany, model, morph};
    use laravel::prelude::*;
    use laravel_comments::events::{CommentPosted, UserMentioned};
    use laravel_comments::{
        Author, CommentModel, CommentRevision, Commenter, CommentsConfig, CommentsServiceProvider, Sort, Status,
        ThreadPage,
    };

    #[model]
    #[derive(Authenticatable)]
    pub struct User {
        pub id: i64,
        pub username: String,
        pub is_admin: bool,
        #[serde(skip)]
        pub password: PasswordHash,
        #[serde(skip)]
        pub remember_token: Option<RememberToken>,
    }

    mod first_user {
        use laravel::model::model;
        use laravel_comments::Commenter;

        #[model]
        pub struct User {
            pub id: i64,
        }

        impl Commenter for User {
            fn commenter_id(&self) -> i64 {
                self.id
            }
        }
    }

    impl Commenter for User {
        fn commenter_id(&self) -> i64 {
            self.id
        }

        fn is_moderator(&self) -> bool {
            self.is_admin
        }
    }

    #[model]
    pub struct Post {
        pub id: i64,
        pub title: String,
        #[morph_many(Comment::commentable, filter = Comment::where_visible())]
        pub comments: MorphMany<Comment>,
    }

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

    laravel_comments::comment_policy! {
        pub struct CommentPolicy for Comment
    }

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

    fn configure() -> ApplicationBuilder {
        Application::configure().with_providers(|providers| {
            providers.add(CommentsServiceProvider::new());
        })
    }

    fn configure_settings() -> ApplicationBuilder {
        Application::configure().with_config(|config, _| {
            config.section_mut::<CommentsConfig>().reactions = vec!["like".into(), "heart".into()];
        })
    }

    fn moderated() -> CommentsServiceProvider {
        CommentsServiceProvider::new().moderate_with(async |comment: laravel_comments::NewComment| {
            if comment.body.contains("casino") {
                return Ok(Status::Spam);
            }
            Ok(if comment.author_id.is_some() {
                Status::Approved
            } else {
                Status::Pending
            })
        })
    }

    fn mentioning() -> CommentsServiceProvider {
        CommentsServiceProvider::new().mentions_with(async |names: Vec<String>| {
            User::query().filter(User::username.is_in(names)).pluck(User::id).await
        })
    }

    async fn first_look(post: Post, user: User) -> laravel::Result<ThreadPage<Comment>> {
        let mut comment = Comment::post(post.clone(), Author::user(&user), "Great post!").await?;
        comment
            .reply(Author::guest("Ann", "ann@example.com"), "I agree")
            .await?;

        let page = Comment::threads(post).sort(Sort::Best).get().await?;
        Ok(page)
    }

    async fn posting(post: Post, user: User) -> laravel::Result<(Comment, Comment)> {
        let mut comment = Comment::post(post.clone(), Author::user(&user), "Great post!").await?;
        let from_guest = Comment::post(post, Author::guest("Ann", "ann@example.com"), "Hi!").await?;
        let reply = comment.reply(Author::user(&user), "Thanks!").await?;
        Ok((from_guest, reply))
    }

    async fn reading(post: Post, user: User) -> laravel::Result<ThreadPage<Comment>> {
        let page = Comment::threads(post)
            .sort(Sort::Best)
            .depth(3)
            .viewer(&user)
            .page(2)
            .per_page(20)
            .get()
            .await?;
        Ok(page)
    }

    async fn one_thread(comment: Comment) -> laravel::Result<()> {
        let thread = comment.thread_tree().get().await?;
        drop(thread);
        Ok(())
    }

    async fn linking(post: Post, reply: Comment) -> laravel::Result<()> {
        if let Some(place) = Comment::threads(post.clone())
            .sort(Sort::Best)
            .depth(3)
            .locate(&reply)
            .await?
        {
            let anchor = place.cut_at.unwrap_or(place.comment_id);
            let url = format!("/posts/{}?sort=best&page={}#comment-{anchor}", post.id, place.page);
            drop(url);
        }
        Ok(())
    }

    async fn counting() -> laravel::Result<()> {
        let posts = Post::query().with_count(Post::comments).get().await?;
        let count = posts[0].comments.count();
        let _ = count;
        Ok(())
    }

    async fn the_queue() -> laravel::Result<()> {
        for mut comment in Comment::pending().limit(50).get().await? {
            comment.approve().await?;
        }
        Ok(())
    }

    async fn editing(mut comment: Comment, post: Post) -> laravel::Result<()> {
        comment.edit("Fixed a typo").await?;
        let earlier: Vec<CommentRevision> = comment.revisions().get().await?;
        let placeholder = comment.remove().await?;
        Comment::on(post).delete().await?;
        let _ = (earlier, placeholder);
        Ok(())
    }

    async fn reacting(comment: Comment, user: User, ids: Vec<i64>) -> laravel::Result<()> {
        comment.react(&user, "like").await?;
        comment.unreact(&user, "like").await?;
        comment.toggle_reaction(&user, "heart").await?;
        let counts = laravel_comments::reaction_counts(&ids).await?;
        let mine = laravel_comments::reactions_of(user.id, &ids).await?;
        drop((counts, mine));
        Ok(())
    }

    async fn authorizing(comment: Comment, user: User, request: Request) -> laravel::Result<()> {
        user.authorize(CommentPolicy::update, &comment).await?;
        laravel_comments::throttle(Author::user(&user), request.ip()).await?;
        Ok(())
    }

    #[cfg(feature = "markdown")]
    fn markdown(comment: &Comment) {
        let html = comment.body_html();
        let preview = laravel_comments::markdown::to_html("**Hello**");
        drop((html, preview));
    }

    async fn drawing(post: Post) -> laravel::Result<impl IntoResponse> {
        let page = Comment::threads(post).get().await?;
        Ok(view("comments.thread", data! { page }))
    }

    #[listener]
    pub async fn notify_mentioned(event: Event<UserMentioned>) -> laravel::Result<()> {
        let user = User::find_or_fail(event.user_id).await?;
        drop(user);
        Ok(())
    }

    #[listener]
    pub async fn notify_the_author(event: Event<CommentPosted>) -> laravel::Result<()> {
        let Some(parent_id) = event.parent_id else {
            return Ok(());
        };
        let parent = Comment::find_or_fail(parent_id).await?;
        drop(parent);
        Ok(())
    }
}

#[test]
fn the_code_of_the_pages_compiles() {
    let here = squeeze(include_str!("docs.rs"));
    let readme = Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md");
    let missing: Vec<_> = pages()
        .iter()
        .chain([&readme])
        .flat_map(|page| blocks(page, "rust").into_iter().map(move |block| (page, block)))
        .filter(|(_, block)| block.split("// …").any(|piece| !here.contains(&squeeze(piece))))
        .map(|(page, block)| format!("{}:\n{block}", page.display()))
        .collect();

    assert!(
        missing.is_empty(),
        "code that isn't in tests/docs.rs:\n\n{}",
        missing.join("\n\n")
    );
}

/// `tests/template.rs` renders it.
#[test]
fn the_page_shows_the_tested_template() {
    let template = blocks(&docs().join("guide/drawing.md"), "html");

    assert_eq!(template[0], include_str!("views/thread.html"));
}

#[test]
fn every_setting_is_on_its_page() {
    let names = |text: &str| -> BTreeSet<String> {
        text.split(|letter: char| !(letter.is_ascii_uppercase() || letter == '_'))
            .filter(|word| word.starts_with("COMMENTS_"))
            .map(str::to_owned)
            .collect()
    };
    let page = fs::read_to_string(docs().join("reference/settings.md")).expect("the page of settings");

    assert_eq!(names(&page), names(include_str!("../src/config.rs")));
}

#[test]
fn links_lead_to_pages() {
    for page in pages() {
        let text = read(&page);
        for link in text
            .split("](")
            .skip(1)
            .filter_map(|rest| rest.split_once(')'))
            .map(|(link, _)| link)
        {
            let file = link.split('#').next().unwrap_or_default();
            if file.is_empty() || link.starts_with("http") {
                continue;
            }
            let target = page.with_file_name(file);
            assert!(target.exists(), "{} links to {link}", page.display());
        }
    }
}

fn docs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("docs")
}

fn pages() -> Vec<PathBuf> {
    let mut folders = vec![docs()];
    let mut pages = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).expect("a folder of docs") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "md") {
                pages.push(path);
            }
        }
    }
    pages
}

fn read(page: &Path) -> String {
    fs::read_to_string(page).expect("a page")
}

fn blocks(page: &Path, language: &str) -> Vec<String> {
    read(page)
        .split(&format!("```{language}\n"))
        .skip(1)
        .filter_map(|rest| rest.split_once("```"))
        .map(|(block, _)| block.to_owned())
        .collect()
}

/// A page may break lines where this file doesn't.
fn squeeze(code: &str) -> String {
    code.split_whitespace().collect()
}
