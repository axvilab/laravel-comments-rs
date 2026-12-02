//! Moderation statuses.

use laravel::Enum;
use serde::{Deserialize, Serialize};

/// Where a comment stands in moderation. Only approved comments are visible.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Waiting for a moderator.
    Pending,
    /// Visible to everyone.
    Approved,
    /// Marked as spam.
    Spam,
    /// Turned down by a moderator.
    Rejected,
}

/// How a comment shows in a thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    /// An approved comment: its text and author are shown.
    Visible,
    /// A comment removed while it had replies: a placeholder keeps the replies in place.
    Deleted,
    /// A comment that isn't approved but has approved replies: a placeholder keeps them in place.
    Hidden,
}
