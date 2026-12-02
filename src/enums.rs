//! The values a ticket's `status` and `priority` columns, and a category's or label's
//! `is_visible` column, can hold.

use laravel::Enum;
use serde::{Deserialize, Serialize};

/// Where a ticket is in its life: open, closed, or archived.
///
/// Stored as `"open"`, `"closed"`, or `"archived"` in the `status` column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// The ticket is waiting for an answer. New tickets start here.
    #[default]
    Open,
    /// The ticket is done.
    Closed,
    /// The ticket is kept for the record but hidden from day to day work.
    Archived,
}

impl Status {
    /// Returns the value stored in the database, such as `"open"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Closed => "closed",
            Self::Archived => "archived",
        }
    }
}

/// How urgent a ticket is.
///
/// Stored as `"low"`, `"normal"`, or `"high"` in the `priority` column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    /// The default for new tickets.
    #[default]
    Low,
    Normal,
    High,
}

impl Priority {
    /// Returns the value stored in the database, such as `"low"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Normal => "normal",
            Self::High => "high",
        }
    }
}

/// Whether a category or label is shown to users.
///
/// The `is_visible` column stores it as a boolean, so this enum only names the two states for
/// code that reads better with a word than with `true` or `false`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    #[default]
    Visible,
    Hidden,
}

impl Visibility {
    /// Returns the value stored in the `is_visible` column.
    pub const fn is_visible(self) -> bool {
        matches!(self, Self::Visible)
    }
}

impl From<bool> for Visibility {
    fn from(visible: bool) -> Self {
        if visible { Self::Visible } else { Self::Hidden }
    }
}

impl From<Visibility> for bool {
    fn from(visibility: Visibility) -> Self {
        visibility.is_visible()
    }
}
