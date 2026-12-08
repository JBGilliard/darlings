//! An open project that a user interface works on.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use darlings_format::{
    Attributes, Definition, Id, Manifest, NodeContent, NotesOwner, Parent, Position, Project,
    Record, RecordKind, Scene, Section, Timestamp,
};

use crate::error::{Error, Result};
use crate::view::{
    AttributesInput, DefinitionKind, DefinitionView, NodeKind, NodeView, Overview, ProblemView,
    RecordKindView, RecordView, SaveOutcome, SceneText, TargetsView, WordTotals,
};
use crate::words::count_words;

const MANUSCRIPT: &str = "manuscript";
const RESEARCH: &str = "research";
const FIRST_SCENE_TITLE: &str = "Scene 1";
const FALLBACK_FOLDER_NAME: &str = "Untitled book";

/// A project that is open for writing.
///
/// The session counts the words of each scene, so that a save answers with
/// the new totals without a read of the other scenes. Each operation writes to
/// the disk before it returns. If another device changed a file after the
/// session read it, the operation stops with an error and the file stays as
/// the other device left it.
#[derive(Debug)]
pub struct Session {
    project: Project,
    scene_words: BTreeMap<Id, u64>,
    session_baseline: u64,
}

impl Session {
    /// Opens a project folder.
    ///
    /// # Errors
    ///
    /// Returns an error if the folder is not a project, or if a file cannot be
    /// read.
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let project = Project::open(root)?;
        let scene_words = project
            .contents()
            .scenes
            .iter()
            .map(|(id, scene)| (id.clone(), count_words(&scene.body)))
            .collect();
        let mut session = Self {
            project,
            scene_words,
            session_baseline: 0,
        };
        session.session_baseline = session.manuscript_words();
        Ok(session)
    }

    /// Makes a project in a new folder inside `parent` and opens it. The
    /// folder has the name of the title. If the folder exists, the name gets
    /// a number. The project starts with one empty scene.
    ///
    /// # Errors
    ///
    /// Returns an error if a file cannot be written.
    pub fn create_in(parent: impl AsRef<Path>, title: &str) -> Result<Self> {
        let root = free_folder(parent.as_ref(), title);
        let mut manifest = Manifest::new(title.trim());
        manifest.created = Some(Timestamp::now());
        manifest.statuses = default_statuses();
        let mut project = Project::create(&root, manifest)?;
        project.add_scene(
            Scene::new(FIRST_SCENE_TITLE),
            Parent::Section(Section::Manuscript),
            &Position::Last,
        )?;
        Self::open(root)
    }

    /// The folder of the project.
    #[must_use]
    pub fn root(&self) -> &Path {
        self.project.root()
    }

    /// The title of the work.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.project.manifest().title
    }

    fn manuscript_words(&self) -> u64 {
        let sections = sections_of(self.project.manifest());
        self.scene_words
            .iter()
            .filter(|(id, _)| sections.get(*id) == Some(&Section::Manuscript))
            .map(|(_, words)| words)
            .sum()
    }

    fn totals(&self) -> WordTotals {
        let manuscript = self.manuscript_words();
        WordTotals {
            manuscript,
            session: manuscript.saturating_sub(self.session_baseline),
        }
    }

    /// The whole project, without the text of scenes.
    #[must_use]
    pub fn overview(&self) -> Overview {
        let contents = self.project.contents();
        let manifest = &contents.manifest;
        let words = subtree_words(manifest, &self.scene_words);
        let nodes = manifest
            .binder
            .iter()
            .map(|node| {
                let (kind, attributes) = match &node.content {
                    NodeContent::Scene => (
                        NodeKind::Scene,
                        contents.scenes.get(&node.id).map_or_else(
                            || Attributes::titled("(missing file)"),
                            |s| s.attributes.clone(),
                        ),
                    ),
                    NodeContent::Folder(attributes) => (NodeKind::Folder, attributes.clone()),
                    NodeContent::File(attributes) => (NodeKind::File, attributes.clone()),
                };
                NodeView {
                    id: node.id.to_string(),
                    kind,
                    parent: parent_text(&node.parent),
                    title: attributes.title,
                    words: words.get(&node.id).copied().unwrap_or(0),
                    synopsis: attributes.synopsis,
                    label: attributes.label,
                    status: attributes.status,
                    keywords: attributes.keywords,
                    has_notes: contents.notes.contains_key(&node.id),
                }
            })
            .collect();
        let mut graveyard: Vec<RecordView> = contents.records.values().map(record_view).collect();
        graveyard.sort_by(|a, b| b.cut_at.cmp(&a.cut_at).then_with(|| a.id.cmp(&b.id)));
        Overview {
            id: manifest.id.to_string(),
            title: manifest.title.clone(),
            root: self.project.root().display().to_string(),
            targets: TargetsView {
                words: manifest.targets.words,
                session_words: manifest.targets.session_words,
            },
            totals: self.totals(),
            nodes,
            graveyard,
            labels: definition_views(&manifest.labels),
            statuses: definition_views(&manifest.statuses),
            keywords: definition_views(&manifest.keywords),
            problems: self
                .project
                .problems()
                .iter()
                .map(|problem| ProblemView {
                    code: problem.code.to_string(),
                    message: problem.message.clone(),
                    path: problem.path.as_ref().map(|path| path.display().to_string()),
                })
                .collect(),
        }
    }

    /// The text of a scene.
    ///
    /// # Errors
    ///
    /// Returns an error if the ID is not the ID of a scene.
    pub fn scene(&self, id: &str) -> Result<SceneText> {
        let id = parse_id(id)?;
        let scene = self
            .project
            .contents()
            .scenes
            .get(&id)
            .ok_or_else(|| Error::NotAScene(id.to_string()))?;
        Ok(SceneText {
            id: id.to_string(),
            body: scene.body.clone(),
        })
    }

    /// Saves the text of a scene. The save does nothing if the text is the
    /// same as the text that the scene has.
    ///
    /// # Errors
    ///
    /// Returns an error if the ID is not the ID of a scene, or if the file
    /// cannot be written. The error `changed-on-disk` means that another
    /// device changed the file. The file is not replaced.
    pub fn save_scene(&mut self, id: &str, text: &str) -> Result<SaveOutcome> {
        let id = parse_id(id)?;
        let current = self
            .project
            .contents()
            .scenes
            .get(&id)
            .ok_or_else(|| Error::NotAScene(id.to_string()))?;
        let text = with_final_line_feed(text);
        let changed = current.body != text;
        if changed {
            let words = count_words(&text);
            self.project.update_scene(&id, |scene| scene.body = text)?;
            self.scene_words.insert(id.clone(), words);
        }
        let totals = self.totals();
        Ok(SaveOutcome {
            changed,
            scene_words: self.scene_words.get(&id).copied().unwrap_or(0),
            manuscript_words: totals.manuscript,
            session_words: totals.session,
        })
    }

    /// Adds an empty scene. `index` is the place among the children of the
    /// parent. Without an index, the scene goes last. Returns the ID of the
    /// scene.
    ///
    /// # Errors
    ///
    /// Returns an error if the parent is not a section or a folder, or if a
    /// file cannot be written.
    pub fn add_scene(&mut self, title: &str, parent: &str, index: Option<usize>) -> Result<String> {
        let parent = parse_parent(parent)?;
        let position = self.position(&parent, None, index);
        let id = self
            .project
            .add_scene(Scene::new(title), parent, &position)?;
        self.scene_words.insert(id.clone(), 0);
        Ok(id.to_string())
    }

    /// Adds an empty folder. See [`Session::add_scene`] for the place.
    ///
    /// # Errors
    ///
    /// Returns an error if the parent is not a section or a folder, or if the
    /// manifest cannot be written.
    pub fn add_folder(
        &mut self,
        title: &str,
        parent: &str,
        index: Option<usize>,
    ) -> Result<String> {
        let parent = parse_parent(parent)?;
        let position = self.position(&parent, None, index);
        let id = self
            .project
            .add_folder(Attributes::titled(title), parent, &position)?;
        Ok(id.to_string())
    }

    /// Renames a node.
    ///
    /// # Errors
    ///
    /// Returns an error if no node has the ID, or if a file cannot be written.
    pub fn rename(&mut self, id: &str, title: &str) -> Result<()> {
        Ok(self.project.rename(&parse_id(id)?, title)?)
    }

    /// Moves a node. `index` is the place among the children of the new
    /// parent, counted without the node itself.
    ///
    /// # Errors
    ///
    /// Returns an error if the node or the parent does not exist, or if the
    /// move would put a folder into itself.
    pub fn move_node(&mut self, id: &str, parent: &str, index: Option<usize>) -> Result<()> {
        let id = parse_id(id)?;
        let parent = parse_parent(parent)?;
        let position = self.position(&parent, Some(&id), index);
        Ok(self.project.move_node(&id, parent, &position)?)
    }

    /// Cuts a node to the graveyard, with the nodes below it. A node that
    /// does not exist is ignored.
    ///
    /// # Errors
    ///
    /// Returns an error if a file cannot be written or moved.
    pub fn cut(&mut self, id: &str) -> Result<()> {
        let id = parse_id(id)?;
        self.project.cut(&id, &Timestamp::now())?;
        self.scene_words
            .retain(|scene, _| self.project.contents().scenes.contains_key(scene));
        Ok(())
    }

    /// Restores a record of the graveyard to the binder.
    ///
    /// # Errors
    ///
    /// Returns an error if no record has the ID, or if the record is a
    /// passage.
    pub fn restore(&mut self, id: &str) -> Result<()> {
        self.project.restore(&parse_id(id)?)?;
        for (id, scene) in &self.project.contents().scenes {
            self.scene_words
                .entry(id.clone())
                .or_insert_with(|| count_words(&scene.body));
        }
        Ok(())
    }

    /// Changes the synopsis, the label, the status and the keywords of a node.
    ///
    /// # Errors
    ///
    /// Returns an error if no node has the ID, or if a file cannot be written.
    pub fn update_attributes(&mut self, id: &str, input: AttributesInput) -> Result<()> {
        Ok(self
            .project
            .update_attributes(&parse_id(id)?, |attributes| {
                attributes.synopsis = input.synopsis;
                attributes.label = input.label;
                attributes.status = input.status;
                attributes.keywords = input.keywords;
            })?)
    }

    /// The notes of a node. A node without notes gives an empty text.
    ///
    /// # Errors
    ///
    /// Returns an error if the text is not an ID.
    pub fn notes(&self, id: &str) -> Result<String> {
        let id = parse_id(id)?;
        Ok(self
            .project
            .contents()
            .notes
            .get(&id)
            .cloned()
            .unwrap_or_default())
    }

    /// Writes the notes of a node. Empty notes remove the notes file.
    ///
    /// # Errors
    ///
    /// Returns an error if no node has the ID, or if a file cannot be written.
    pub fn set_notes(&mut self, id: &str, text: &str) -> Result<()> {
        Ok(self
            .project
            .set_notes(&NotesOwner::Node(parse_id(id)?), text)?)
    }

    /// Sets the targets of the project. A target of `None` removes the target.
    ///
    /// # Errors
    ///
    /// Returns an error if the manifest cannot be written.
    pub fn set_targets(&mut self, words: Option<u64>, session_words: Option<u64>) -> Result<()> {
        Ok(self.project.update_settings(|manifest| {
            manifest.targets.words = words;
            manifest.targets.session_words = session_words;
        })?)
    }

    /// Defines a label, a status or a keyword and returns its key. If a
    /// definition of this kind has the same name, ignoring case, its key is
    /// returned and nothing changes.
    ///
    /// # Errors
    ///
    /// Returns an error if the manifest cannot be written.
    pub fn define(&mut self, kind: DefinitionKind, name: &str) -> Result<String> {
        let name = name.trim();
        let manifest = self.project.manifest();
        let existing = match kind {
            DefinitionKind::Label => &manifest.labels,
            DefinitionKind::Status => &manifest.statuses,
            DefinitionKind::Keyword => &manifest.keywords,
        };
        if let Some(found) = existing
            .iter()
            .find(|d| d.name.to_lowercase() == name.to_lowercase())
        {
            return Ok(found.key.clone());
        }
        let key = free_key(name, existing);
        let definition = Definition {
            key: key.clone(),
            name: name.to_owned(),
            color: None,
            unknown: Vec::new(),
        };
        self.project.update_settings(|manifest| {
            match kind {
                DefinitionKind::Label => &mut manifest.labels,
                DefinitionKind::Status => &mut manifest.statuses,
                DefinitionKind::Keyword => &mut manifest.keywords,
            }
            .push(definition);
        })?;
        Ok(key)
    }

    /// Turns an index among the children of a parent into a position. The
    /// node `moving` is not counted.
    fn position(&self, parent: &Parent, moving: Option<&Id>, index: Option<usize>) -> Position {
        let siblings: Vec<&Id> = self
            .project
            .manifest()
            .children(parent)
            .into_iter()
            .map(|node| &node.id)
            .filter(|id| Some(*id) != moving)
            .collect();
        match index {
            None => Position::Last,
            Some(0) => Position::First,
            Some(index) => siblings.get(index - 1).map_or(Position::Last, |previous| {
                Position::After((*previous).clone())
            }),
        }
    }
}

fn with_final_line_feed(text: &str) -> String {
    if text.is_empty() || text.ends_with('\n') {
        text.to_owned()
    } else {
        format!("{text}\n")
    }
}

fn parse_id(text: &str) -> Result<Id> {
    Id::parse(text).map_err(|_| Error::InvalidId(text.to_owned()))
}

fn parse_parent(text: &str) -> Result<Parent> {
    match text {
        MANUSCRIPT => Ok(Parent::Section(Section::Manuscript)),
        RESEARCH => Ok(Parent::Section(Section::Research)),
        other => Id::parse(other)
            .map(Parent::Folder)
            .map_err(|_| Error::InvalidParent(other.to_owned())),
    }
}

fn parent_text(parent: &Parent) -> String {
    match parent {
        Parent::Section(section) => section.name().to_owned(),
        Parent::Folder(id) => id.to_string(),
    }
}

/// The section of every node, found in one pass.
fn sections_of(manifest: &Manifest) -> HashMap<Id, Section> {
    let by_id: HashMap<&Id, &Parent> = manifest
        .binder
        .iter()
        .map(|node| (&node.id, &node.parent))
        .collect();
    let mut sections = HashMap::with_capacity(manifest.binder.len());
    for node in &manifest.binder {
        let mut path = vec![&node.id];
        let mut parent = &node.parent;
        let section = loop {
            match parent {
                Parent::Section(section) => break Some(*section),
                Parent::Folder(id) => {
                    if let Some(known) = sections.get(id) {
                        break Some(*known);
                    }
                    if path.contains(&id) {
                        break None;
                    }
                    path.push(id);
                    match by_id.get(id) {
                        Some(next) => parent = next,
                        None => break None,
                    }
                }
            }
        };
        if let Some(section) = section {
            for id in path {
                sections.insert(id.clone(), section);
            }
        }
    }
    sections
}

/// The words of each node: a scene has its own words, and a folder has the
/// words of all scenes below it.
fn subtree_words(manifest: &Manifest, scene_words: &BTreeMap<Id, u64>) -> HashMap<Id, u64> {
    let mut words: HashMap<Id, u64> = HashMap::new();
    let parents: HashMap<&Id, &Parent> = manifest
        .binder
        .iter()
        .map(|node| (&node.id, &node.parent))
        .collect();
    for node in &manifest.binder {
        let own = scene_words.get(&node.id).copied().unwrap_or(0);
        words.insert(node.id.clone(), own);
    }
    for node in &manifest.binder {
        let own = scene_words.get(&node.id).copied().unwrap_or(0);
        if own == 0 {
            continue;
        }
        let mut parent = &node.parent;
        let mut steps = 0;
        while let Parent::Folder(id) = parent {
            *words.entry(id.clone()).or_insert(0) += own;
            steps += 1;
            if steps > manifest.binder.len() {
                break;
            }
            match parents.get(id) {
                Some(next) => parent = next,
                None => break,
            }
        }
    }
    words
}

fn record_view(record: &Record) -> RecordView {
    let (kind, cut_at) = match &record.kind {
        RecordKind::Scene { cut, .. } => (RecordKindView::Scene, cut.at.to_string()),
        RecordKind::Folder { cut } => (RecordKindView::Folder, cut.at.to_string()),
        RecordKind::File { cut, .. } => (RecordKindView::File, cut.at.to_string()),
        RecordKind::Passage { cut, .. } => (RecordKindView::Passage, cut.at.to_string()),
    };
    RecordView {
        id: record.id.to_string(),
        kind,
        title: record.attributes.title.clone(),
        cut_at,
        restorable: kind != RecordKindView::Passage,
    }
}

fn definition_views(definitions: &[Definition]) -> Vec<DefinitionView> {
    definitions
        .iter()
        .map(|definition| DefinitionView {
            key: definition.key.clone(),
            name: definition.name.clone(),
            color: definition.color.clone(),
        })
        .collect()
}

fn default_statuses() -> Vec<Definition> {
    [
        ("todo", "To do"),
        ("draft", "First draft"),
        ("revised", "Revised"),
        ("final", "Final"),
    ]
    .into_iter()
    .map(|(key, name)| Definition {
        key: key.to_owned(),
        name: name.to_owned(),
        color: None,
        unknown: Vec::new(),
    })
    .collect()
}

/// A key that matches `[a-z0-9][a-z0-9-]{0,31}` and that no definition has.
fn free_key(name: &str, existing: &[Definition]) -> String {
    let mut base = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            base.push(c);
        } else if !base.is_empty() && !base.ends_with('-') {
            base.push('-');
        }
    }
    let base = base.trim_end_matches('-');
    let base = if base.is_empty() { "value" } else { base };
    let base: String = base.chars().take(28).collect();
    let taken = |key: &str| existing.iter().any(|definition| definition.key == key);
    let mut key = base.clone();
    let mut number = 2;
    while taken(&key) {
        key = format!("{base}-{number}");
        number += 1;
    }
    key
}

/// A folder name from a title, in `parent`, that does not exist yet.
fn free_folder(parent: &Path, title: &str) -> PathBuf {
    let cleaned: String = title
        .trim()
        .chars()
        .map(|c| {
            if c.is_control() || r#"<>:"/\|?*"#.contains(c) {
                '-'
            } else {
                c
            }
        })
        .collect();
    let cleaned = cleaned.trim_matches(|c: char| c == '.' || c.is_whitespace());
    let name = if cleaned.is_empty() {
        FALLBACK_FOLDER_NAME
    } else {
        cleaned
    };
    let mut path = parent.join(name);
    let mut number = 2;
    while fs::metadata(&path).is_ok() {
        path = parent.join(format!("{name} {number}"));
        number += 1;
    }
    path
}
