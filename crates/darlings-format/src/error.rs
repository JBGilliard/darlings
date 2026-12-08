//! The errors of the crate.

use std::path::PathBuf;

use crate::names::NameError;
use crate::types::{FormatVersion, Id};

/// An error that stops an operation.
///
/// Each variant that has a file carries its path. A path is relative to the
/// project folder, except for the path of the project folder itself.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// A file system operation failed.
    #[error("{path}: {source}", path = path.display())]
    Io {
        /// The file or folder.
        path: PathBuf,
        /// The cause.
        source: std::io::Error,
    },
    /// The folder has no manifest, so it is not a project.
    #[error("{}: this folder has no darlings.toml, so it is not a project", path.display())]
    ManifestMissing {
        /// The path of the manifest.
        path: PathBuf,
    },
    /// The manifest is not valid TOML.
    #[error("{}:{line}:{column}: {message}", path.display())]
    ManifestSyntax {
        /// The path of the manifest.
        path: PathBuf,
        /// The line, counted from 1.
        line: usize,
        /// The column, counted from 1.
        column: usize,
        /// What is wrong.
        message: String,
    },
    /// The manifest has no valid `format_version`, `id` or `title`.
    #[error("{}: the key `{key}` {message}", path.display())]
    ManifestInvalid {
        /// The path of the manifest.
        path: PathBuf,
        /// The key.
        key: &'static str,
        /// What is wrong.
        message: String,
    },
    /// The project was made with a newer version of the format.
    #[error(
        "{}: the project has the format version {found}, and this program reads {}. \
         Use a newer version of the program",
        path.display(), FormatVersion::CURRENT
    )]
    VersionTooNew {
        /// The path of the manifest.
        path: PathBuf,
        /// The version of the project.
        found: FormatVersion,
    },
    /// The project was made with an older version of the format.
    #[error(
        "{}: the project has the format version {found}, and this program reads {}. \
         The project needs a migration",
        path.display(), FormatVersion::CURRENT
    )]
    VersionTooOld {
        /// The path of the manifest.
        path: PathBuf,
        /// The version of the project.
        found: FormatVersion,
    },
    /// Another device changed the file after this program read it.
    #[error("{}: the file changed on the disk after it was read", path.display())]
    ChangedOnDisk {
        /// The file.
        path: PathBuf,
    },
    /// A file that the operation must create exists.
    #[error("{}: the file exists already", path.display())]
    AlreadyExists {
        /// The file.
        path: PathBuf,
    },
    /// A name breaks the rules of section 11.
    #[error("{name:?}: {source}")]
    InvalidName {
        /// The name.
        name: String,
        /// The rule that the name breaks.
        source: NameError,
    },
    /// A path has more than 128 UTF-16 code units.
    #[error("{path}: the path has {units} UTF-16 code units, and the limit is 128")]
    PathTooLong {
        /// The path.
        path: String,
        /// The length.
        units: usize,
    },
    /// Another file in the folder has a name that differs only in case.
    #[error("{}: another file has a name that differs only in case", path.display())]
    NameCollision {
        /// The file that the operation cannot write.
        path: PathBuf,
    },
    /// The ID is not in the binder, in the graveyard or in the project.
    #[error("no node or record has the ID {0}")]
    NotFound(Id),
    /// The parent is not a folder or a section.
    #[error("the node {0} is not a folder, so it cannot have children")]
    NotAFolder(Id),
    /// A folder cannot move into itself or into one of its children.
    #[error("the folder {0} cannot move into itself or into one of its children")]
    WouldMakeLoop(Id),
    /// An attachment must be in the research section.
    #[error("the attachment {0} must be in the research section")]
    FileOutsideResearch(Id),
    /// The record is a passage. A passage is copied into a scene by the user.
    #[error("the record {0} is a passage, and a passage has no place in the binder")]
    NotRestorable(Id),
    /// The manifest has entries that this crate cannot read. A write would
    /// remove them.
    #[error(
        "{}: the manifest has entries that cannot be read, so a write would remove them",
        path.display()
    )]
    ManifestNotWritable {
        /// The path of the manifest.
        path: PathBuf,
    },
    /// The folder is a project already.
    #[error("{}: the folder is a project already", path.display())]
    ProjectExists {
        /// The path of the manifest.
        path: PathBuf,
    },
}

impl Error {
    /// The stable code of the error, for the errors that stop a project from
    /// opening. Other errors have no code.
    #[must_use]
    pub fn code(&self) -> Option<&'static str> {
        match self {
            Self::ManifestMissing { .. } => Some("manifest-missing"),
            Self::ManifestSyntax { .. } => Some("manifest-syntax"),
            Self::ManifestInvalid { .. } => Some("manifest-invalid"),
            Self::VersionTooNew { .. } => Some("version-too-new"),
            Self::VersionTooOld { .. } => Some("version-too-old"),
            _ => None,
        }
    }

    pub(crate) fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}

/// The result type of the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;
