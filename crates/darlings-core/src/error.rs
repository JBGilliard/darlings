//! The errors of the crate.

/// An error that stops an operation.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The project format crate failed.
    #[error(transparent)]
    Format(#[from] darlings_format::Error),
    /// A text is not an ID.
    #[error("{0:?} is not an ID")]
    InvalidId(String),
    /// A parent is not a section name or an ID.
    #[error("{0:?} is not a section or an ID")]
    InvalidParent(String),
    /// The node is not a scene.
    #[error("the node {0} is not a scene")]
    NotAScene(String),
    /// A file of the application could not be read or written.
    #[error("{path}: {source}")]
    Io {
        /// The file.
        path: String,
        /// The cause.
        source: std::io::Error,
    },
}

impl Error {
    /// A stable code for the user interface. Errors of the format crate give
    /// `changed-on-disk` or `format`.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Format(darlings_format::Error::ChangedOnDisk { .. }) => "changed-on-disk",
            Self::Format(error) => error.code().unwrap_or("format"),
            Self::InvalidId(_) => "invalid-id",
            Self::InvalidParent(_) => "invalid-parent",
            Self::NotAScene(_) => "not-a-scene",
            Self::Io { .. } => "io",
        }
    }
}

/// The result type of the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;
