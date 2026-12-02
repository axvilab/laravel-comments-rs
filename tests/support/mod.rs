#![allow(dead_code, unused_macros, unused_imports)]

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use laravel::config::database::ConnectionConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::model::{MorphMany, create, model, morph};
use laravel::testing::prelude::*;
use laravel_comments::{CommentModel, Commenter, CommentsServiceProvider};

#[model]
pub struct User {
    pub id: i64,
    pub name: String,
}

impl Commenter for User {
    fn commenter_id(&self) -> i64 {
        self.id
    }

    fn is_moderator(&self) -> bool {
        self.name == "Moderator"
    }
}

laravel_comments::comment_policy! {
    /// The test application's comment policy.
    pub struct CommentPolicy for Comment
}

/// Mentions name users by their lowercased name.
pub fn with_mentions() -> CommentsServiceProvider {
    CommentsServiceProvider::new().mentions_with(async |names: Vec<String>| {
        let users = User::all().await?;
        Ok(users
            .into_iter()
            .filter(|user| names.contains(&user.name.to_lowercase()))
            .map(|user| user.id)
            .collect())
    })
}

#[model]
pub struct Post {
    pub id: i64,
    pub title: String,
    #[morph_many(Comment::commentable, filter = Comment::where_visible())]
    pub comments: MorphMany<Comment>,
}

#[model]
pub struct Video {
    pub id: i64,
    pub title: String,
}

#[morph]
pub enum Commentable {
    Post(Post),
    Video(Video),
}

laravel_comments::comment_model! {
    /// The test application's comments.
    pub struct Comment {
        commentable: Commentable,
        author: User,
    }
}

/// The test application, before its tables exist.
pub fn configure(connection: ConnectionConfig) -> ApplicationBuilder {
    configure_with(connection, CommentsServiceProvider::new())
}

/// The test application with `provider`, before its tables exist.
pub fn configure_with(connection: ConnectionConfig, provider: CommentsServiceProvider) -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_config(move |config, _| {
            config.database.default = "app".into();
            config.database.add_connection("app", connection);
        })
        .with_providers(|providers| {
            providers.add(provider);
        })
}

/// Runs the package's migrations and creates the test application's own tables.
pub async fn migrate(app: &Application) -> laravel::Result<()> {
    app.command("migrate").await.assert_successful();
    app.scope(async || {
        let db = laravel::db::default_connection()?;
        for table in ["users", "posts", "videos"] {
            db.schema()
                .create(table, |t| {
                    t.id();
                    t.string(if table == "users" { "name" } else { "title" });
                })
                .await?;
        }
        Ok(())
    })
    .await
}

/// The test application with its tables.
pub async fn app(connection: ConnectionConfig) -> laravel::Result<Application> {
    let app = configure(connection).create();
    migrate(&app).await?;
    Ok(app)
}

pub async fn user(name: &str) -> laravel::Result<User> {
    create!(User { name: name }).await
}

pub async fn post(title: &str) -> laravel::Result<Post> {
    create!(Post { title: title }).await
}

pub async fn video(title: &str) -> laravel::Result<Video> {
    create!(Video { title: title }).await
}

/// Counts the queries the application runs while counting is on.
#[derive(Clone, Default)]
pub struct QueryCounter {
    on: Arc<AtomicBool>,
    count: Arc<AtomicUsize>,
    sql: Arc<Mutex<Vec<String>>>,
}

impl QueryCounter {
    pub fn install() -> Self {
        let counter = Self::default();
        let listener = counter.clone();
        laravel::db::listen(move |query| {
            if listener.on.load(Ordering::SeqCst) {
                listener.count.fetch_add(1, Ordering::SeqCst);
                listener.sql.lock().unwrap().push(query.sql.clone());
            }
        });
        counter
    }

    pub fn start(&self) {
        self.count.store(0, Ordering::SeqCst);
        self.sql.lock().unwrap().clear();
        self.on.store(true, Ordering::SeqCst);
    }

    pub fn stop(&self) -> (usize, Vec<String>) {
        self.on.store(false, Ordering::SeqCst);
        (self.count.load(Ordering::SeqCst), self.sql.lock().unwrap().clone())
    }
}

/// One test per scenario and database: SQLite in memory, and a fresh database named `$database`
/// on the PostgreSQL and MySQL servers that `COMMENTS_TEST_POSTGRES_URL` and
/// `COMMENTS_TEST_MYSQL_URL` name. A scenario takes the connection to its database.
macro_rules! on_each_database {
    ($($scenario:ident => $database:literal,)*) => {
        mod sqlite {
            $(
                #[tokio::test]
                async fn $scenario() -> laravel::Result<()> {
                    let mut connection = ConnectionConfig::new("sqlite::memory:");
                    connection.max_connections = 1;
                    super::$scenario(connection).await
                }
            )*
            use laravel::config::database::ConnectionConfig;
        }

        #[cfg(feature = "postgres")]
        mod postgres {
            $(
                #[tokio::test]
                async fn $scenario() -> laravel::Result<()> {
                    let url = std::env::var("COMMENTS_TEST_POSTGRES_URL")?;
                    let mut connection = crate::support::fresh_database(&url, $database).await?;
                    connection.max_connections = 8;
                    super::$scenario(connection).await
                }
            )*
        }

        #[cfg(feature = "mysql")]
        mod mysql {
            $(
                #[tokio::test]
                async fn $scenario() -> laravel::Result<()> {
                    let url = std::env::var("COMMENTS_TEST_MYSQL_URL")?;
                    let mut connection = crate::support::fresh_database(&url, $database).await?;
                    connection.max_connections = 8;
                    super::$scenario(connection).await
                }
            )*
        }
    };
}

/// A connection to a new, empty database named `name` on the server that `url` points at, so each
/// test has a database of its own.
#[cfg(any(feature = "postgres", feature = "mysql"))]
pub async fn fresh_database(url: &str, name: &str) -> laravel::Result<ConnectionConfig> {
    use laravel::config::database::Database;
    use laravel::db::DatabaseManager;
    use laravel::db::sqlx::AssertSqlSafe;

    let (server, _) = url.rsplit_once('/').expect("the URL names a database");
    let force = if url.starts_with("postgres") {
        " WITH (FORCE)"
    } else {
        ""
    };
    let connection = DatabaseManager::new(&Database::default(), "/tmp").connect(ConnectionConfig::new(url))?;
    for sql in [
        format!("DROP DATABASE IF EXISTS {name}{force}"),
        format!("CREATE DATABASE {name}"),
    ] {
        connection.query(AssertSqlSafe(sql)).statement().await?;
    }
    connection.close().await;
    Ok(ConnectionConfig::new(format!("{server}/{name}")))
}

pub(crate) use on_each_database;

/// Reads `comment` again.
pub async fn reload(comment: &Comment) -> laravel::Result<Comment> {
    Ok(Comment::find(comment.id).await?.expect("the comment exists"))
}
