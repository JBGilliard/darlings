//! Problems that validation reports (spec section 15).

use std::fmt;
use std::path::PathBuf;

use crate::types::Id;

/// The stable code of a problem. Each code has a row in the table of
/// section 15 of the specification.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[non_exhaustive]
pub enum Code {
    /// Two nodes of the binder have the same ID.
    BinderDuplicateId,
    /// The parent of a node is not in the binder.
    BinderDanglingParent,
    /// The parent of a node is a scene or an attachment.
    BinderParentNotFolder,
    /// The parents of some nodes make a loop.
    BinderLoop,
    /// A node of the kind `file` is not in the research section.
    BinderFileOutsideResearch,
    /// An entry of the binder has a missing or wrong key.
    BinderNodeInvalid,
    /// A key of the manifest has the wrong type or a wrong value.
    ManifestKeyInvalid,
    /// A definition of a label, a status or a keyword is wrong.
    DefinitionInvalid,
    /// Two definitions of one kind have the same key.
    DefinitionDuplicateKey,
    /// A node refers to a label, a status or a keyword that the manifest does
    /// not define.
    KeyUndefined,
    /// A scene or an attachment has no file.
    NodeFileMissing,
    /// The file of a node is not in the folder of its section.
    NodeFileMisplaced,
    /// A scene file has no node in the binder.
    SceneUnlisted,
    /// A file in a folder of the project is not a file of the format.
    FileUnlisted,
    /// The ID in the name of a file is not the `id` of its front matter.
    SceneIdMismatch,
    /// The front matter of a scene file cannot be read.
    FrontMatterInvalid,
    /// A record in the graveyard cannot be read.
    RecordInvalid,
    /// A notes file has no node and no record.
    NotesOrphan,
    /// A link points to an ID that is not in the project.
    LinkBroken,
    /// A file is a conflict copy of a sync service.
    ConflictCopy,
    /// A sync service keeps the file in the cloud.
    PlaceholderFile,
    /// The path of a file has more than 128 UTF-16 code units.
    PathTooLong,
    /// Two names in one folder differ only in case or in Unicode form.
    NameCaseCollision,
}

impl Code {
    /// The code as text, for example `binder-loop`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BinderDuplicateId => "binder-duplicate-id",
            Self::BinderDanglingParent => "binder-dangling-parent",
            Self::BinderParentNotFolder => "binder-parent-not-folder",
            Self::BinderLoop => "binder-loop",
            Self::BinderFileOutsideResearch => "binder-file-outside-research",
            Self::BinderNodeInvalid => "binder-node-invalid",
            Self::ManifestKeyInvalid => "manifest-key-invalid",
            Self::DefinitionInvalid => "definition-invalid",
            Self::DefinitionDuplicateKey => "definition-duplicate-key",
            Self::KeyUndefined => "key-undefined",
            Self::NodeFileMissing => "node-file-missing",
            Self::NodeFileMisplaced => "node-file-misplaced",
            Self::SceneUnlisted => "scene-unlisted",
            Self::FileUnlisted => "file-unlisted",
            Self::SceneIdMismatch => "scene-id-mismatch",
            Self::FrontMatterInvalid => "front-matter-invalid",
            Self::RecordInvalid => "record-invalid",
            Self::NotesOrphan => "notes-orphan",
            Self::LinkBroken => "link-broken",
            Self::ConflictCopy => "conflict-copy",
            Self::PlaceholderFile => "placeholder-file",
            Self::PathTooLong => "path-too-long",
            Self::NameCaseCollision => "name-case-collision",
        }
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One problem in a project.
///
/// A problem does not stop a project from opening. The project is opened as
/// far as it can be, and no data is removed to make it valid.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Problem {
    /// The stable code.
    pub code: Code,
    /// A message for the user.
    pub message: String,
    /// The file, relative to the project folder.
    pub path: Option<PathBuf>,
    /// The line in the file, counted from 1.
    pub line: Option<usize>,
    /// The column in the line, counted from 1.
    pub column: Option<usize>,
    /// The node, record or project that the problem is about.
    pub id: Option<Id>,
}

impl Problem {
    pub(crate) fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            path: None,
            line: None,
            column: None,
            id: None,
        }
    }

    pub(crate) fn at(mut self, path: impl Into<PathBuf>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub(crate) fn about(mut self, id: &Id) -> Self {
        self.id = Some(id.clone());
        self
    }

    pub(crate) fn position(mut self, line: usize, column: usize) -> Self {
        self.line = Some(line);
        self.column = Some(column);
        self
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.code)?;
        if let Some(path) = &self.path {
            write!(f, " {}", path.display())?;
            if let (Some(line), Some(column)) = (self.line, self.column) {
                write!(f, ":{line}:{column}")?;
            }
        }
        write!(f, ": {}", self.message)
    }
}
