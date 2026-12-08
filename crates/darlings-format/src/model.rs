//! The in-memory model of a project.
//!
//! The types are plain data. Each type states the rules that a valid project
//! follows. [`crate::validate`] reports a project that breaks them.

use std::collections::BTreeMap;

use crate::types::{Date, FormatVersion, Id, Timestamp};

/// Data that this version of the format does not define, kept as read.
///
/// A key that a newer version added must survive a read and a write (spec
/// section 1.6).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Value {
    /// The YAML value `null`. TOML has no such value.
    Null,
    /// A boolean.
    Bool(bool),
    /// An integer.
    Int(i64),
    /// A floating-point number, as the text that was read.
    Real(String),
    /// A string.
    Text(String),
    /// A TOML date or time, as the text that was read.
    Datetime(String),
    /// A list.
    List(Vec<Value>),
    /// A mapping. The order of the keys is kept.
    Map(Vec<(String, Value)>),
}

/// Keys and values that this version does not define, in their original order.
pub type Unknown = Vec<(String, Value)>;

/// One of the two top-level parts of the binder.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Section {
    /// The text of the work.
    Manuscript,
    /// Material that is not part of the work.
    Research,
}

impl Section {
    /// The name in the manifest and the name of the folder: `manuscript` or
    /// `research`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Manuscript => "manuscript",
            Self::Research => "research",
        }
    }

    /// The section with this name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "manuscript" => Some(Self::Manuscript),
            "research" => Some(Self::Research),
            _ => None,
        }
    }
}

/// The parent of a node: a section, or a folder of the binder.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Parent {
    /// The node is at the top level of a section.
    Section(Section),
    /// The node is a child of this folder.
    Folder(Id),
}

/// The kind of a binder node.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NodeKind {
    /// A scene file.
    Scene,
    /// A folder. It has no file.
    Folder,
    /// An attachment in the research section.
    File,
}

impl NodeKind {
    /// The name in the manifest.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Scene => "scene",
            Self::Folder => "folder",
            Self::File => "file",
        }
    }
}

/// The metadata that a scene, a folder and an attachment share (spec
/// section 5.2).
///
/// A field that has its default value is not written.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Attributes {
    /// The title. For a scene it can be empty.
    pub title: String,
    /// A short summary in plain text. The default is empty.
    pub synopsis: String,
    /// The key of a label that the manifest defines.
    pub label: Option<String>,
    /// The key of a status that the manifest defines.
    pub status: Option<String>,
    /// The keys of keywords that the manifest defines.
    pub keywords: Vec<String>,
    /// If false, compile leaves out the node. The default is true.
    pub include: bool,
    /// The number of words that the node must have.
    pub target_words: Option<u64>,
}

impl Attributes {
    /// Attributes with a title and the default value for every other field.
    #[must_use]
    pub fn titled(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            synopsis: String::new(),
            label: None,
            status: None,
            keywords: Vec::new(),
            include: true,
            target_words: None,
        }
    }
}

/// A scene: its front matter and its text.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Scene {
    /// The ID of the scene. It never changes.
    pub id: Id,
    /// The metadata of the scene.
    pub attributes: Attributes,
    /// The time when the scene was created.
    pub created: Option<Timestamp>,
    /// Metadata of the user. Each value is a string, a number or a boolean.
    pub custom: Vec<(String, Value)>,
    /// Front matter keys that this version does not define.
    pub unknown: Unknown,
    /// The Markdown text. It is empty, or it ends with a line feed.
    pub body: String,
}

impl Scene {
    /// A scene with a new ID, a title and no text.
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            id: Id::generate(),
            attributes: Attributes::titled(title),
            created: None,
            custom: Vec::new(),
            unknown: Vec::new(),
            body: String::new(),
        }
    }
}

/// The content of a binder node, apart from its place in the tree.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NodeContent {
    /// A scene. Its metadata is in its scene file.
    Scene,
    /// A folder. Its metadata is in the manifest.
    Folder(Attributes),
    /// An attachment. Its metadata is in the manifest.
    File(Attributes),
}

/// One entry of the binder (spec section 4).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Node {
    /// The ID of the node.
    pub id: Id,
    /// The parent of the node.
    pub parent: Parent,
    /// The kind of the node and the metadata that the manifest holds.
    pub content: NodeContent,
    /// Manifest keys of this node that this version does not define.
    pub unknown: Unknown,
}

impl Node {
    /// The kind of the node.
    #[must_use]
    pub fn kind(&self) -> NodeKind {
        match self.content {
            NodeContent::Scene => NodeKind::Scene,
            NodeContent::Folder(_) => NodeKind::Folder,
            NodeContent::File(_) => NodeKind::File,
        }
    }
}

/// A label, a status or a keyword that the manifest defines.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Definition {
    /// The key that nodes use. It matches `[a-z0-9][a-z0-9-]{0,31}`.
    pub key: String,
    /// The name that the user sees.
    pub name: String,
    /// A color, as `#rrggbb`. A status has no color.
    pub color: Option<String>,
    /// Keys that this version does not define.
    pub unknown: Unknown,
}

/// The targets of the whole project (spec section 3.2).
#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct Targets {
    /// The number of words that the manuscript must have.
    pub words: Option<u64>,
    /// The number of words to write in one session.
    pub session_words: Option<u64>,
    /// The date when the manuscript must be complete.
    pub deadline: Option<Date>,
    /// Keys that this version does not define.
    pub unknown: Unknown,
}

impl Targets {
    pub(crate) fn is_empty(&self) -> bool {
        self.words.is_none()
            && self.session_words.is_none()
            && self.deadline.is_none()
            && self.unknown.is_empty()
    }
}

/// The manifest `darlings.toml` (spec section 3).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Manifest {
    /// The version of the format.
    pub format_version: FormatVersion,
    /// The ID of the project. It never changes.
    pub id: Id,
    /// The title of the work.
    pub title: String,
    /// The subtitle. The default is empty.
    pub subtitle: String,
    /// The names of the authors.
    pub authors: Vec<String>,
    /// The language of the text, as a BCP 47 tag. The default is `en`.
    pub language: String,
    /// The time when the project was created.
    pub created: Option<Timestamp>,
    /// The targets of the project.
    pub targets: Targets,
    /// The labels that nodes can have.
    pub labels: Vec<Definition>,
    /// The statuses that nodes can have.
    pub statuses: Vec<Definition>,
    /// The keywords that nodes can have.
    pub keywords: Vec<Definition>,
    /// The binder as a flat list. The order of the list is the order of the
    /// siblings.
    pub binder: Vec<Node>,
    /// Top-level keys that this version does not define.
    pub unknown: Unknown,
}

impl Manifest {
    /// A manifest with a new ID, a title and an empty binder.
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            format_version: FormatVersion::CURRENT,
            id: Id::generate(),
            title: title.into(),
            subtitle: String::new(),
            authors: Vec::new(),
            language: DEFAULT_LANGUAGE.to_owned(),
            created: None,
            targets: Targets::default(),
            labels: Vec::new(),
            statuses: Vec::new(),
            keywords: Vec::new(),
            binder: Vec::new(),
            unknown: Vec::new(),
        }
    }

    /// The node with this ID.
    #[must_use]
    pub fn node(&self, id: &Id) -> Option<&Node> {
        self.binder.iter().find(|node| &node.id == id)
    }

    /// The IDs of the children of a parent, in order.
    #[must_use]
    pub fn children(&self, parent: &Parent) -> Vec<&Node> {
        self.binder
            .iter()
            .filter(|node| &node.parent == parent)
            .collect()
    }

    /// The section of a node, found by following the `parent` keys.
    ///
    /// Returns `None` if a parent is missing or the parents make a loop.
    #[must_use]
    pub fn section_of(&self, id: &Id) -> Option<Section> {
        let mut current = self.node(id)?;
        for _ in 0..=self.binder.len() {
            match &current.parent {
                Parent::Section(section) => return Some(*section),
                Parent::Folder(parent) => current = self.node(parent)?,
            }
        }
        None
    }
}

pub(crate) const DEFAULT_LANGUAGE: &str = "en";

/// A file that is not text, such as a PDF file or an image (spec section 9).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Attachment {
    /// The extension in lowercase, without the dot. It is not `md`.
    pub extension: String,
    /// The bytes of the file.
    pub bytes: Vec<u8>,
}

/// Where and when a node was cut (spec section 10.2).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NodeCut {
    /// The time of the cut.
    pub at: Timestamp,
    /// The section that the node was in.
    pub section: Section,
    /// The parent of the node at the time of the cut. It is a section, or the
    /// ID of a folder or of another record.
    pub from: Parent,
    /// The sibling that was before the node. `None` if the node was first.
    pub after: Option<Id>,
}

/// Where and when a passage was cut.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PassageCut {
    /// The time of the cut.
    pub at: Timestamp,
    /// The scene that the text came from.
    pub scene: Id,
    /// Up to 80 characters of text before the passage.
    pub before_text: Option<String>,
    /// Up to 80 characters of text after the passage.
    pub after_text: Option<String>,
}

/// What a record in the graveyard holds.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RecordKind {
    /// A cut scene.
    Scene {
        /// The time when the scene was created.
        created: Option<Timestamp>,
        /// Metadata of the user.
        custom: Vec<(String, Value)>,
        /// The text of the scene.
        body: String,
        /// The cut.
        cut: NodeCut,
    },
    /// A cut folder. Its children have their own records.
    Folder {
        /// The cut.
        cut: NodeCut,
    },
    /// A cut attachment.
    File {
        /// The attachment, a second file in the graveyard.
        attachment: Attachment,
        /// The cut.
        cut: NodeCut,
    },
    /// A cut passage of text.
    Passage {
        /// The text that was cut.
        text: String,
        /// The cut.
        cut: PassageCut,
    },
}

/// A record in the graveyard (spec section 10).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Record {
    /// The ID of the cut node. For a passage, a new ID.
    pub id: Id,
    /// The metadata. For a passage, only the title is used.
    pub attributes: Attributes,
    /// Front matter keys that this version does not define.
    pub unknown: Unknown,
    /// The kind of the record and its cut.
    pub kind: RecordKind,
}

impl Record {
    /// The cut of a record that holds a node.
    #[must_use]
    pub fn node_cut(&self) -> Option<&NodeCut> {
        match &self.kind {
            RecordKind::Scene { cut, .. }
            | RecordKind::Folder { cut }
            | RecordKind::File { cut, .. } => Some(cut),
            RecordKind::Passage { .. } => None,
        }
    }
}

/// Everything that a project holds, as plain data.
///
/// The model has no file names. The names follow from the IDs and the titles
/// (spec section 11).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ProjectContents {
    /// The manifest.
    pub manifest: Manifest,
    /// The scenes of the binder, by ID. A scene is in the section that its
    /// node has.
    pub scenes: BTreeMap<Id, Scene>,
    /// The attachments of the binder, by ID.
    pub attachments: BTreeMap<Id, Attachment>,
    /// The records of the graveyard, by ID.
    pub records: BTreeMap<Id, Record>,
    /// The notes of nodes and records, by ID.
    pub notes: BTreeMap<Id, String>,
    /// The notes of the project.
    pub project_notes: Option<String>,
}

impl ProjectContents {
    /// A project with a manifest and nothing else.
    #[must_use]
    pub fn new(manifest: Manifest) -> Self {
        Self {
            manifest,
            scenes: BTreeMap::new(),
            attachments: BTreeMap::new(),
            records: BTreeMap::new(),
            notes: BTreeMap::new(),
            project_notes: None,
        }
    }
}
