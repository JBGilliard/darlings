//! Reads, validates and writes Darlings projects.
//!
//! This crate implements the project format of `spec/format.md`, version 0.1.
//! It is the only code that knows the layout of a project on the disk.
//!
//! - [`Project::open`] reads a project into a [`ProjectContents`] model and finds
//!   its [`Problem`]s.
//! - The operations of [`Project`] change a project on the disk: add, change,
//!   rename, move, cut and restore a node, and set notes.
//! - [`write`] writes a whole model to a folder.
//! - [`validate`] reports every problem of a project folder.
//!
//! The crate has no history, no network access and no import. The history
//! belongs to `darlings-core`.

#![forbid(unsafe_code)]

mod disk;
mod error;
mod fields;
mod fsio;
mod manifest;
mod model;
mod names;
mod problem;
mod project;
mod read;
mod scene_file;
mod types;
mod validate;
mod write;

pub use error::{Error, Result};
pub use manifest::MANIFEST_NAME;
pub use model::{
    Attachment, Attributes, Definition, Manifest, Node, NodeContent, NodeCut, NodeKind, Parent,
    PassageCut, ProjectContents, Record, RecordKind, Scene, Section, Targets, Unknown, Value,
};
pub use names::{
    MAX_NAME_BYTES, MAX_PATH_UNITS, NameError, ParsedName, attachment_extension, check_file_name,
    file_name, fold_name, has_conflict_text, parse_file_name, path_units, slug,
};
pub use problem::{Code, Problem};
pub use project::{NotesOwner, Position, Project};
pub use types::{Date, FormatVersion, Id, InvalidDate, InvalidId, InvalidTimestamp, Timestamp};
pub use write::{WriteReport, write};

use std::path::Path;

/// Reports every problem of a project folder.
///
/// The check opens the project as [`Project::open`] does, and returns its
/// problems.
///
/// # Errors
///
/// Returns an error if the project cannot be opened at all (spec section 15).
pub fn validate(root: impl AsRef<Path>) -> Result<Vec<Problem>> {
    Ok(read::load(root.as_ref())?.problems)
}
