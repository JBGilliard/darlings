//! What the user interface sees of a project.
//!
//! The types hold plain strings and numbers, so a shell can send them to a
//! user interface without knowing the project format.

use serde::{Deserialize, Serialize};

/// The kind of a node of the binder.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeKind {
    /// A scene.
    Scene,
    /// A folder.
    Folder,
    /// A research file.
    File,
}

/// A node of the binder.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
pub struct NodeView {
    /// The ID of the node.
    pub id: String,
    /// The kind of the node.
    pub kind: NodeKind,
    /// The ID of the parent folder, or `manuscript`, or `research`.
    pub parent: String,
    /// The title.
    pub title: String,
    /// The words of a scene, or the words of all scenes below a folder.
    pub words: u64,
    /// The synopsis.
    pub synopsis: String,
    /// The key of the label, if the node has one.
    pub label: Option<String>,
    /// The key of the status, if the node has one.
    pub status: Option<String>,
    /// The keys of the keywords.
    pub keywords: Vec<String>,
    /// True if the node has a notes file.
    pub has_notes: bool,
}

/// The kind of a record of the graveyard.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordKindView {
    /// A cut scene.
    Scene,
    /// A cut folder.
    Folder,
    /// A cut research file.
    File,
    /// A cut passage.
    Passage,
}

/// A record of the graveyard.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
pub struct RecordView {
    /// The ID of the record.
    pub id: String,
    /// What the record holds.
    pub kind: RecordKindView,
    /// The title.
    pub title: String,
    /// The time of the cut, as `2026-12-07T10:15:00Z`.
    pub cut_at: String,
    /// True if the record can go back to the binder.
    pub restorable: bool,
}

/// A label, a status or a keyword.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
pub struct DefinitionView {
    /// The key that nodes use.
    pub key: String,
    /// The name that the user sees.
    pub name: String,
    /// A color as `#rrggbb`, if the definition has one.
    pub color: Option<String>,
}

/// The kind of a definition.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DefinitionKind {
    /// A label.
    Label,
    /// A status.
    Status,
    /// A keyword.
    Keyword,
}

/// A problem that opening the project found.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
pub struct ProblemView {
    /// The stable code, for example `conflict-copy`.
    pub code: String,
    /// A message for the user.
    pub message: String,
    /// The file, relative to the project folder.
    pub path: Option<String>,
}

/// The targets of the project.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize)]
pub struct TargetsView {
    /// The words that the manuscript must have.
    pub words: Option<u64>,
    /// The words to write in one session.
    pub session_words: Option<u64>,
}

/// The counts of words in the project.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize)]
pub struct WordTotals {
    /// The words of the manuscript.
    pub manuscript: u64,
    /// The words that the manuscript gained since the session began. A
    /// manuscript that lost words gives 0.
    pub session: u64,
}

/// The whole project, without the text of scenes.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
pub struct Overview {
    /// The ID of the project.
    pub id: String,
    /// The title of the work.
    pub title: String,
    /// The folder of the project.
    pub root: String,
    /// The targets.
    pub targets: TargetsView,
    /// The words.
    pub totals: WordTotals,
    /// The nodes of the binder, in the order of the manifest. The order of the
    /// nodes with one parent is the order of the siblings.
    pub nodes: Vec<NodeView>,
    /// The records of the graveyard, the newest first.
    pub graveyard: Vec<RecordView>,
    /// The labels.
    pub labels: Vec<DefinitionView>,
    /// The statuses.
    pub statuses: Vec<DefinitionView>,
    /// The keywords.
    pub keywords: Vec<DefinitionView>,
    /// The problems that opening the project found.
    pub problems: Vec<ProblemView>,
}

/// The text of a scene.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
pub struct SceneText {
    /// The ID of the scene.
    pub id: String,
    /// The Markdown text of the scene.
    pub body: String,
}

/// The result of a save of a scene.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
pub struct SaveOutcome {
    /// False if the text was the same as the text on the disk.
    pub changed: bool,
    /// The words of the scene.
    pub scene_words: u64,
    /// The words of the manuscript.
    pub manuscript_words: u64,
    /// The words that the manuscript gained since the session began.
    pub session_words: u64,
}

/// The attributes of a node that the user can change, apart from the title.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
pub struct AttributesInput {
    /// The synopsis.
    pub synopsis: String,
    /// The key of the label.
    pub label: Option<String>,
    /// The key of the status.
    pub status: Option<String>,
    /// The keys of the keywords.
    pub keywords: Vec<String>,
}
