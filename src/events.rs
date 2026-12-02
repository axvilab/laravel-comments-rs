//! Events the package dispatches. Listen to them as to any Laravel Rust event; each one carries
//! keys, so a listener loads what it needs.

use laravel::event::Event;

use crate::Status;

/// A comment or a reply was posted.
#[derive(Debug, Clone, Event)]
pub struct CommentPosted {
    /// The comment's key.
    pub comment_id: i64,
    /// The morph name of the model it belongs to, such as `post`.
    pub commentable_type: String,
    /// The key of the model it belongs to.
    pub commentable_id: i64,
    /// The parent's key, for replies.
    pub parent_id: Option<i64>,
    /// The author's key, for comments by users.
    pub author_id: Option<i64>,
    /// The status the comment got.
    pub status: Status,
}

/// A moderator approved a comment. A comment approved at posting dispatches only
/// [`CommentPosted`], whose `status` says so.
#[derive(Debug, Clone, Event)]
pub struct CommentApproved {
    /// The comment's key.
    pub comment_id: i64,
}

/// A moderator changed a comment's status.
#[derive(Debug, Clone, Event)]
pub struct CommentModerated {
    /// The comment's key.
    pub comment_id: i64,
    /// The status before.
    pub from: Status,
    /// The status now.
    pub to: Status,
}

/// A comment's text was edited.
#[derive(Debug, Clone, Event)]
pub struct CommentEdited {
    /// The comment's key.
    pub comment_id: i64,
}

/// A comment was removed.
#[derive(Debug, Clone, Event)]
pub struct CommentDeleted {
    /// The comment's key.
    pub comment_id: i64,
    /// Whether a placeholder stays because the comment has replies. Otherwise the row is gone.
    pub placeholder: bool,
}

/// Someone reacted to a comment.
#[derive(Debug, Clone, Event)]
pub struct ReactionAdded {
    /// The comment's key.
    pub comment_id: i64,
    /// The user's key.
    pub user_id: i64,
    /// The reaction, such as `like`.
    pub reaction: String,
}

/// Someone took a reaction back.
#[derive(Debug, Clone, Event)]
pub struct ReactionRemoved {
    /// The comment's key.
    pub comment_id: i64,
    /// The user's key.
    pub user_id: i64,
    /// The reaction, such as `like`.
    pub reaction: String,
}
