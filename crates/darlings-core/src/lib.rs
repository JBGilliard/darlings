//! The core of Darlings: an open project, autosave coordination and word
//! counts.
//!
//! The crate sits between the project format and a user interface. It holds
//! the logic that every interface needs, so that a Tauri command is a thin
//! call into this crate.

#![forbid(unsafe_code)]

mod error;
mod recent;
mod session;
mod view;
mod words;

pub use error::{Error, Result};
pub use recent::{RECENT_LIMIT, RecentProject, RecentProjects};
pub use session::Session;
pub use view::{
    AttributesInput, DefinitionKind, DefinitionView, NodeKind, NodeView, Overview, ProblemView,
    RecordKindView, RecordView, SaveOutcome, SceneText, TargetsView, WordTotals,
};
pub use words::count_words;
