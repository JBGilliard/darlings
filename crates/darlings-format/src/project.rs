//! An open project and the operations on it.
//!
//! Each operation writes to the disk at once, in the order that the
//! specification defines, so that an interrupted operation leaves a state that
//! a consumer can read (sections 4.4, 10.3 and 10.4).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::disk::{check_new_name, find_notes, relative};
use crate::error::{Error, Result};
use crate::fsio::{Digest, Expect, remove, rename_new, write_atomic};
use crate::manifest::{MANIFEST_NAME, read_title_comments, render_manifest};
use crate::model::{
    Attributes, Manifest, Node, NodeContent, NodeCut, NodeKind, Parent, ProjectContents, Record,
    RecordKind, Scene, Section,
};
use crate::names::{PROJECT_NOTES_NAME, file_name, notes_file_name};
use crate::problem::Problem;
use crate::read::{GRAVEYARD, Layout, NOTES, load};
use crate::scene_file::{render_record, render_scene};
use crate::types::{Id, Timestamp};
use crate::write::{ensure_new_project, normalize_notes, write};

/// Where a new or moved node goes among its siblings.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Position {
    /// Before the first sibling.
    First,
    /// After the last sibling.
    Last,
    /// After this sibling. If the node is not a child of the parent, the
    /// position is the last one.
    After(Id),
}

/// The owner of a notes file.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NotesOwner {
    /// A node of the binder, or a record of the graveyard.
    Node(Id),
    /// The project as a whole.
    Project,
}

/// An open project.
///
/// The project keeps the model in memory. Each operation changes the disk and
/// then the model. If another device changed a file after this program read it,
/// the operation stops with [`Error::ChangedOnDisk`] and does not replace the
/// file.
#[derive(Debug)]
pub struct Project {
    root: PathBuf,
    contents: ProjectContents,
    layout: Layout,
    problems: Vec<Problem>,
    manifest_lossy: bool,
    title_comments: BTreeMap<Id, String>,
}

impl Project {
    /// Opens a project folder.
    ///
    /// The project opens as far as it can. Problems that do not stop it are in
    /// [`Project::problems`]. Nothing is removed to make the project valid.
    ///
    /// # Errors
    ///
    /// Returns an error if the folder has no manifest, if the manifest is not
    /// valid TOML or has no valid `format_version`, `id` or `title`, if the
    /// project has another major version, or if a file cannot be read.
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().to_owned();
        let loaded = load(&root)?;
        Ok(Self {
            root,
            contents: loaded.contents,
            layout: loaded.layout,
            problems: loaded.problems,
            manifest_lossy: loaded.manifest_lossy,
            title_comments: loaded.title_comments,
        })
    }

    /// Makes a project in a folder and opens it.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ProjectExists`] if the folder has a manifest, and an
    /// error if a file cannot be written.
    pub fn create(root: impl AsRef<Path>, manifest: Manifest) -> Result<Self> {
        let root = root.as_ref();
        ensure_new_project(root)?;
        write(root, &ProjectContents::new(manifest))?;
        Self::open(root)
    }

    /// The project folder.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The model of the project.
    #[must_use]
    pub fn contents(&self) -> &ProjectContents {
        &self.contents
    }

    /// The manifest.
    #[must_use]
    pub fn manifest(&self) -> &Manifest {
        &self.contents.manifest
    }

    /// The problems that were found when the project opened.
    #[must_use]
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    // ---- writing files

    fn absolute(&self, relative: &Path) -> PathBuf {
        self.root.join(relative)
    }

    /// Writes a text file that this program read before, or makes it.
    fn write_text(&mut self, rel: &Path, text: &str) -> Result<()> {
        let new = Digest::of(text.as_bytes());
        let expect = match self.layout.bases.get(rel) {
            Some(base) if *base == new => return Ok(()),
            Some(base) => Expect::Digest(*base),
            None => Expect::Absent,
        };
        write_atomic(&self.absolute(rel), rel, text.as_bytes(), expect)?;
        self.layout.bases.insert(rel.to_owned(), new);
        Ok(())
    }

    fn write_manifest(&mut self, manifest: &Manifest) -> Result<()> {
        if self.manifest_lossy {
            return Err(Error::ManifestNotWritable {
                path: PathBuf::from(MANIFEST_NAME),
            });
        }
        let titles = self
            .contents
            .scenes
            .iter()
            .map(|(id, scene)| (id.clone(), scene.attributes.title.clone()))
            .collect();
        let text = render_manifest(manifest, &titles, &self.title_comments);
        self.write_text(Path::new(MANIFEST_NAME), &text)?;
        self.title_comments = read_title_comments(&text);
        Ok(())
    }

    /// Moves a file to a new place. The move fails if the target exists.
    fn move_file(&mut self, from: &Path, to: &Path) -> Result<()> {
        if from == to {
            return Ok(());
        }
        let folder = to.parent().and_then(Path::to_str).unwrap_or_default();
        let name = to
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        check_new_name(&self.root, folder, name)?;
        rename_new(&self.absolute(from), &self.absolute(to), to)?;
        if let Some(base) = self.layout.bases.remove(from) {
            self.layout.bases.insert(to.to_owned(), base);
        }
        Ok(())
    }

    fn require_node(&self, id: &Id) -> Result<&Node> {
        self.contents
            .manifest
            .node(id)
            .ok_or_else(|| Error::NotFound(id.clone()))
    }

    fn check_parent(&self, parent: &Parent) -> Result<Section> {
        match parent {
            Parent::Section(section) => Ok(*section),
            Parent::Folder(id) => {
                let node = self.require_node(id)?;
                if node.kind() != NodeKind::Folder {
                    return Err(Error::NotAFolder(id.clone()));
                }
                Ok(self
                    .contents
                    .manifest
                    .section_of(id)
                    .unwrap_or(Section::Manuscript))
            }
        }
    }

    // ---- adding

    /// Adds a scene to the binder.
    ///
    /// The scene file is written first and the manifest second, so that an
    /// interrupted operation leaves an unlisted scene and no lost text.
    ///
    /// # Errors
    ///
    /// Returns an error if the parent is not a folder or a section, if the ID
    /// of the scene is in use, or if a file cannot be written.
    pub fn add_scene(
        &mut self,
        mut scene: Scene,
        parent: Parent,
        position: &Position,
    ) -> Result<Id> {
        let section = self.check_parent(&parent)?;
        if self.contents.manifest.node(&scene.id).is_some()
            || self.contents.records.contains_key(&scene.id)
        {
            return Err(Error::AlreadyExists {
                path: PathBuf::from(MANIFEST_NAME),
            });
        }
        scene.body = normalize_notes(&scene.body);
        let name = file_name(&scene.attributes.title, &scene.id, "md");
        let rel = relative(section.name(), &name);
        check_new_name(&self.root, section.name(), &name)?;
        self.write_text(&rel, &render_scene(&scene))?;
        let id = scene.id.clone();
        let mut manifest = self.contents.manifest.clone();
        insert_node(
            &mut manifest,
            Node {
                id: id.clone(),
                parent,
                content: NodeContent::Scene,
                unknown: Vec::new(),
            },
            position,
        );
        self.contents.scenes.insert(id.clone(), scene);
        self.layout.scenes.insert(id.clone(), rel);
        self.write_manifest(&manifest)?;
        self.contents.manifest = manifest;
        Ok(id)
    }

    /// Adds a folder to the binder.
    ///
    /// # Errors
    ///
    /// Returns an error if the parent is not a folder or a section, or if the
    /// manifest cannot be written.
    pub fn add_folder(
        &mut self,
        attributes: Attributes,
        parent: Parent,
        position: &Position,
    ) -> Result<Id> {
        self.check_parent(&parent)?;
        let id = Id::generate();
        let mut manifest = self.contents.manifest.clone();
        insert_node(
            &mut manifest,
            Node {
                id: id.clone(),
                parent,
                content: NodeContent::Folder(attributes),
                unknown: Vec::new(),
            },
            position,
        );
        self.write_manifest(&manifest)?;
        self.contents.manifest = manifest;
        Ok(id)
    }

    // ---- changing

    /// Changes a scene: its front matter, its text or both.
    ///
    /// The ID cannot change. If the title changes, the file gets the slug of
    /// the new title and the manifest gets the new title comment (section
    /// 11.7).
    ///
    /// # Errors
    ///
    /// Returns [`Error::NotFound`] if no scene has the ID, and an error if a
    /// file cannot be written.
    pub fn update_scene(&mut self, id: &Id, change: impl FnOnce(&mut Scene)) -> Result<()> {
        let old = self
            .contents
            .scenes
            .get(id)
            .ok_or_else(|| Error::NotFound(id.clone()))?;
        let mut scene = old.clone();
        change(&mut scene);
        scene.id = id.clone();
        scene.body = normalize_notes(&scene.body);
        let renamed = scene.attributes.title != old.attributes.title;
        let rel = self
            .layout
            .scenes
            .get(id)
            .cloned()
            .ok_or_else(|| Error::NotFound(id.clone()))?;
        self.write_text(&rel, &render_scene(&scene))?;
        self.contents.scenes.insert(id.clone(), scene);
        if renamed {
            self.finish_rename(id)?;
        }
        Ok(())
    }

    /// Changes the attributes of a node: its title, synopsis, label, status,
    /// keywords, include flag and target.
    ///
    /// # Errors
    ///
    /// Returns [`Error::NotFound`] if no node has the ID, and an error if a
    /// file cannot be written.
    pub fn update_attributes(
        &mut self,
        id: &Id,
        change: impl FnOnce(&mut Attributes),
    ) -> Result<()> {
        if self.require_node(id)?.kind() == NodeKind::Scene {
            return self.update_scene(id, |scene| change(&mut scene.attributes));
        }
        let mut manifest = self.contents.manifest.clone();
        let node = manifest
            .binder
            .iter_mut()
            .find(|node| &node.id == id)
            .ok_or_else(|| Error::NotFound(id.clone()))?;
        let (NodeContent::Folder(attributes) | NodeContent::File(attributes)) = &mut node.content
        else {
            return Ok(());
        };
        let old_title = attributes.title.clone();
        change(attributes);
        if attributes.title != old_title && self.contents.attachments.contains_key(id) {
            let title = attributes.title.clone();
            self.rename_attachment(id, &title)?;
        }
        self.write_manifest(&manifest)?;
        self.contents.manifest = manifest;
        Ok(())
    }

    /// Changes the settings of the project: its title, subtitle, authors,
    /// language, targets and the definitions of labels, statuses and keywords.
    ///
    /// The closure gets a copy of the manifest. A change to the ID, to the
    /// format version or to the binder is ignored. Operations on nodes change
    /// the binder.
    ///
    /// # Errors
    ///
    /// Returns an error if the manifest cannot be written.
    pub fn update_settings(&mut self, change: impl FnOnce(&mut Manifest)) -> Result<()> {
        let mut manifest = self.contents.manifest.clone();
        change(&mut manifest);
        let current = &self.contents.manifest;
        manifest.id = current.id.clone();
        manifest.format_version = current.format_version;
        manifest.binder = current.binder.clone();
        self.write_manifest(&manifest)?;
        self.contents.manifest = manifest;
        Ok(())
    }

    /// Renames a node. The slug of its file follows the title.
    ///
    /// # Errors
    ///
    /// Returns [`Error::NotFound`] if no node has the ID, and an error if a
    /// file cannot be written.
    pub fn rename(&mut self, id: &Id, title: &str) -> Result<()> {
        self.update_attributes(id, |attributes| attributes.title = title.to_owned())
    }

    /// The second and third step of a rename of a scene (section 11.7): the
    /// file gets the new name, then the manifest gets the new comment.
    fn finish_rename(&mut self, id: &Id) -> Result<()> {
        let Some(title) = self
            .contents
            .scenes
            .get(id)
            .map(|scene| scene.attributes.title.clone())
        else {
            return Ok(());
        };
        let Some(from) = self.layout.scenes.get(id).cloned() else {
            return Ok(());
        };
        let folder = from.parent().unwrap_or(Path::new("")).to_owned();
        let to = folder.join(file_name(&title, id, "md"));
        if from != to {
            self.move_file(&from, &to)?;
            self.layout.scenes.insert(id.clone(), to);
        }
        let manifest = self.contents.manifest.clone();
        self.write_manifest(&manifest)
    }

    fn rename_attachment(&mut self, id: &Id, title: &str) -> Result<()> {
        let Some(from) = self.layout.attachments.get(id).cloned() else {
            return Ok(());
        };
        let extension = self
            .contents
            .attachments
            .get(id)
            .map(|a| a.extension.clone())
            .unwrap_or_default();
        let to = from
            .parent()
            .unwrap_or(Path::new(""))
            .join(file_name(title, id, &extension));
        if from != to {
            self.move_file(&from, &to)?;
            self.layout.attachments.insert(id.clone(), to);
        }
        Ok(())
    }

    // ---- moving

    /// Moves a node to a new parent and position.
    ///
    /// A move inside a section changes only the manifest. A move to the other
    /// section also moves the files below the node.
    ///
    /// # Errors
    ///
    /// Returns an error if the node or the parent does not exist, if the parent
    /// is not a folder or a section, if a folder would move into itself, or if
    /// an attachment would leave the research section.
    pub fn move_node(&mut self, id: &Id, parent: Parent, position: &Position) -> Result<()> {
        self.require_node(id)?;
        let new_section = self.check_parent(&parent)?;
        let subtree = self.subtree(id);
        if let Parent::Folder(target) = &parent
            && subtree.contains(target)
        {
            return Err(Error::WouldMakeLoop(id.clone()));
        }
        let old_section = self
            .contents
            .manifest
            .section_of(id)
            .unwrap_or(Section::Manuscript);
        if new_section == Section::Manuscript {
            let file = subtree.iter().find(|node| {
                self.contents
                    .manifest
                    .node(node)
                    .is_some_and(|n| n.kind() == NodeKind::File)
            });
            if let Some(file) = file {
                return Err(Error::FileOutsideResearch(file.clone()));
            }
        }
        if new_section != old_section {
            self.move_subtree_files(&subtree, new_section)?;
        }
        let mut manifest = self.contents.manifest.clone();
        let Some(index) = manifest.binder.iter().position(|node| &node.id == id) else {
            return Err(Error::NotFound(id.clone()));
        };
        let mut node = manifest.binder.remove(index);
        node.parent = parent;
        insert_node(&mut manifest, node, position);
        self.write_manifest(&manifest)?;
        self.contents.manifest = manifest;
        Ok(())
    }

    /// The IDs of a node and all nodes below it.
    fn subtree(&self, id: &Id) -> BTreeSet<Id> {
        let mut found = BTreeSet::from([id.clone()]);
        loop {
            let before = found.len();
            for node in &self.contents.manifest.binder {
                if let Parent::Folder(parent) = &node.parent
                    && found.contains(parent)
                {
                    found.insert(node.id.clone());
                }
            }
            if found.len() == before {
                return found;
            }
        }
    }

    fn move_subtree_files(&mut self, subtree: &BTreeSet<Id>, section: Section) -> Result<()> {
        for id in subtree {
            for attachment in [false, true] {
                let current = if attachment {
                    self.layout.attachments.get(id)
                } else {
                    self.layout.scenes.get(id)
                };
                let Some(from) = current.cloned() else {
                    continue;
                };
                let name = from.file_name().map(PathBuf::from).unwrap_or_default();
                let to = Path::new(section.name()).join(name);
                self.move_file(&from, &to)?;
                if attachment {
                    self.layout.attachments.insert(id.clone(), to);
                } else {
                    self.layout.scenes.insert(id.clone(), to);
                }
            }
        }
        Ok(())
    }

    // ---- the graveyard

    /// Cuts a node to the graveyard (section 10.3).
    ///
    /// If the node is a folder, each node below it is cut first, from the last
    /// to the first, and each has its own record. Cutting a node that does not
    /// exist does nothing. The notes of the node stay in `notes/`.
    ///
    /// # Errors
    ///
    /// Returns an error if a file cannot be written or moved.
    pub fn cut(&mut self, id: &Id, at: &Timestamp) -> Result<()> {
        let Some(node) = self.contents.manifest.node(id).cloned() else {
            return Ok(());
        };
        let children: Vec<Id> = self
            .contents
            .manifest
            .children(&Parent::Folder(id.clone()))
            .iter()
            .map(|child| child.id.clone())
            .collect();
        for child in children.iter().rev() {
            self.cut(child, at)?;
        }
        let section = self
            .contents
            .manifest
            .section_of(id)
            .unwrap_or(Section::Manuscript);
        let siblings = self.contents.manifest.children(&node.parent);
        let after = siblings
            .iter()
            .position(|sibling| &sibling.id == id)
            .and_then(|index| index.checked_sub(1))
            .map(|index| siblings[index].id.clone());
        let cut = NodeCut {
            at: at.clone(),
            section,
            from: node.parent.clone(),
            after,
        };
        let record = self.record_of(&node, cut)?;

        self.cut_files(&record)?;
        let mut manifest = self.contents.manifest.clone();
        manifest.binder.retain(|candidate| &candidate.id != id);
        self.write_manifest(&manifest)?;
        self.contents.manifest = manifest;
        self.contents.scenes.remove(id);
        self.contents.attachments.remove(id);
        self.layout.scenes.remove(id);
        self.layout.attachments.remove(id);
        self.contents.records.insert(id.clone(), record);
        Ok(())
    }

    fn record_of(&self, node: &Node, cut: NodeCut) -> Result<Record> {
        let id = &node.id;
        Ok(match &node.content {
            NodeContent::Scene => {
                let scene = self
                    .contents
                    .scenes
                    .get(id)
                    .ok_or_else(|| Error::NotFound(id.clone()))?;
                Record {
                    id: id.clone(),
                    attributes: scene.attributes.clone(),
                    unknown: scene.unknown.clone(),
                    kind: RecordKind::Scene {
                        created: scene.created.clone(),
                        custom: scene.custom.clone(),
                        body: scene.body.clone(),
                        cut,
                    },
                }
            }
            NodeContent::Folder(attributes) => Record {
                id: id.clone(),
                attributes: attributes.clone(),
                unknown: node.unknown.clone(),
                kind: RecordKind::Folder { cut },
            },
            NodeContent::File(attributes) => {
                let attachment = self
                    .contents
                    .attachments
                    .get(id)
                    .ok_or_else(|| Error::NotFound(id.clone()))?;
                Record {
                    id: id.clone(),
                    attributes: attributes.clone(),
                    unknown: node.unknown.clone(),
                    kind: RecordKind::File {
                        attachment: attachment.clone(),
                        cut,
                    },
                }
            }
        })
    }

    /// Steps 1 and 2 of section 10.3.
    fn cut_files(&mut self, record: &Record) -> Result<()> {
        let id = &record.id;
        let name = file_name(&record.attributes.title, id, "md");
        let record_rel = relative(GRAVEYARD, &name);
        match &record.kind {
            RecordKind::Scene { .. } => {
                let from = self
                    .layout
                    .scenes
                    .get(id)
                    .cloned()
                    .ok_or_else(|| Error::NotFound(id.clone()))?;
                self.write_text(&from, &render_record(record))?;
                self.move_file(&from, &record_rel)?;
            }
            RecordKind::Folder { .. } => {
                check_new_name(&self.root, GRAVEYARD, &name)?;
                self.write_text(&record_rel, &render_record(record))?;
            }
            RecordKind::File { attachment, .. } => {
                check_new_name(&self.root, GRAVEYARD, &name)?;
                self.write_text(&record_rel, &render_record(record))?;
                let from = self
                    .layout
                    .attachments
                    .get(id)
                    .cloned()
                    .ok_or_else(|| Error::NotFound(id.clone()))?;
                let to = relative(
                    GRAVEYARD,
                    &file_name(&record.attributes.title, id, &attachment.extension),
                );
                self.move_file(&from, &to)?;
                self.layout.record_attachments.insert(id.clone(), to);
            }
            RecordKind::Passage { .. } => {}
        }
        self.layout.records.insert(id.clone(), record_rel);
        Ok(())
    }

    /// Restores a record of a scene, a folder or an attachment to the binder
    /// (section 10.4).
    ///
    /// The node goes to its old parent and after its old sibling. If the old
    /// parent is a cut folder, that folder is restored first. If the old
    /// parent does not exist, the node goes to the top level of its section.
    ///
    /// # Errors
    ///
    /// Returns [`Error::NotFound`] if no record has the ID, and
    /// [`Error::NotRestorable`] if the record is a passage.
    pub fn restore(&mut self, id: &Id) -> Result<()> {
        self.restore_guarded(id, &mut BTreeSet::new())
    }

    fn restore_guarded(&mut self, id: &Id, visiting: &mut BTreeSet<Id>) -> Result<()> {
        let record = self
            .contents
            .records
            .get(id)
            .cloned()
            .ok_or_else(|| Error::NotFound(id.clone()))?;
        let cut = record
            .node_cut()
            .cloned()
            .ok_or_else(|| Error::NotRestorable(id.clone()))?;
        visiting.insert(id.clone());
        let mut parent = self.restore_parent(&cut, visiting)?;
        let is_file = matches!(record.kind, RecordKind::File { .. });
        let mut section = self.check_parent(&parent)?;
        if is_file && section == Section::Manuscript {
            parent = Parent::Section(Section::Research);
            section = Section::Research;
        }
        let position = cut.after.clone().map_or(Position::First, Position::After);

        let content = match &record.kind {
            RecordKind::Scene { .. } => NodeContent::Scene,
            RecordKind::Folder { .. } => NodeContent::Folder(record.attributes.clone()),
            RecordKind::File { .. } => NodeContent::File(record.attributes.clone()),
            RecordKind::Passage { .. } => return Err(Error::NotRestorable(id.clone())),
        };
        let node_unknown = match content {
            NodeContent::Scene => Vec::new(),
            _ => record.unknown.clone(),
        };
        self.restore_files(&record, section)?;
        let mut manifest = self.contents.manifest.clone();
        insert_node(
            &mut manifest,
            Node {
                id: id.clone(),
                parent,
                content,
                unknown: node_unknown,
            },
            &position,
        );
        if let RecordKind::Scene {
            created,
            custom,
            body,
            ..
        } = &record.kind
        {
            self.contents.scenes.insert(
                id.clone(),
                Scene {
                    id: id.clone(),
                    attributes: record.attributes.clone(),
                    created: created.clone(),
                    custom: custom.clone(),
                    unknown: record.unknown.clone(),
                    body: body.clone(),
                },
            );
        }
        self.write_manifest(&manifest)?;
        self.contents.manifest = manifest;
        self.finish_restore(&record)?;
        self.contents.records.remove(id);
        Ok(())
    }

    /// Step 1 of section 10.4: the parent of a restored node.
    fn restore_parent(&mut self, cut: &NodeCut, visiting: &mut BTreeSet<Id>) -> Result<Parent> {
        let Parent::Folder(from) = &cut.from else {
            return Ok(cut.from.clone());
        };
        let in_binder = self
            .contents
            .manifest
            .node(from)
            .is_some_and(|node| node.kind() == NodeKind::Folder);
        if in_binder {
            return Ok(Parent::Folder(from.clone()));
        }
        let cut_folder = !visiting.contains(from)
            && self
                .contents
                .records
                .get(from)
                .is_some_and(|record| matches!(record.kind, RecordKind::Folder { .. }));
        if cut_folder {
            self.restore_guarded(from, visiting)?;
            return Ok(Parent::Folder(from.clone()));
        }
        Ok(Parent::Section(cut.section))
    }

    /// Step 3 of section 10.4: the files go back to the folder of the section.
    fn restore_files(&mut self, record: &Record, section: Section) -> Result<()> {
        let id = &record.id;
        match &record.kind {
            RecordKind::Scene { .. } => {
                let from = self
                    .layout
                    .records
                    .get(id)
                    .cloned()
                    .ok_or_else(|| Error::NotFound(id.clone()))?;
                let name = from.file_name().map(PathBuf::from).unwrap_or_default();
                let to = Path::new(section.name()).join(name);
                self.move_file(&from, &to)?;
                self.layout.records.remove(id);
                self.layout.scenes.insert(id.clone(), to);
            }
            RecordKind::File { attachment, .. } => {
                if let Some(from) = self.layout.record_attachments.get(id).cloned() {
                    let to = relative(
                        section.name(),
                        &file_name(&record.attributes.title, id, &attachment.extension),
                    );
                    self.move_file(&from, &to)?;
                    self.layout.record_attachments.remove(id);
                    self.layout.attachments.insert(id.clone(), to);
                }
                self.contents
                    .attachments
                    .insert(id.clone(), attachment.clone());
            }
            RecordKind::Folder { .. } | RecordKind::Passage { .. } => {}
        }
        Ok(())
    }

    /// Step 5 of section 10.4: `kind` and `cut` leave the front matter. A
    /// record of a folder or an attachment has served its purpose and goes.
    fn finish_restore(&mut self, record: &Record) -> Result<()> {
        let id = &record.id;
        match &record.kind {
            RecordKind::Scene { .. } => {
                let Some(scene) = self.contents.scenes.get(id) else {
                    return Ok(());
                };
                let text = render_scene(scene);
                if let Some(rel) = self.layout.scenes.get(id).cloned() {
                    self.write_text(&rel, &text)?;
                }
            }
            RecordKind::Folder { .. } | RecordKind::File { .. } => {
                if let Some(rel) = self.layout.records.remove(id) {
                    remove(&self.absolute(&rel), &rel)?;
                    self.layout.bases.remove(&rel);
                }
            }
            RecordKind::Passage { .. } => {}
        }
        Ok(())
    }

    // ---- notes

    fn notes_name(&self, owner: &NotesOwner) -> Result<String> {
        match owner {
            NotesOwner::Project => Ok(PROJECT_NOTES_NAME.to_owned()),
            NotesOwner::Node(id) => {
                Ok(find_notes(&self.root, id)?.unwrap_or_else(|| notes_file_name(id)))
            }
        }
    }

    /// Writes the notes of a node or of the project. Empty notes remove the
    /// notes file.
    ///
    /// # Errors
    ///
    /// Returns [`Error::NotFound`] if no node or record has the ID, and an
    /// error if the file cannot be written.
    pub fn set_notes(&mut self, owner: &NotesOwner, text: &str) -> Result<()> {
        if text.is_empty() {
            return self.remove_notes(owner);
        }
        if let NotesOwner::Node(id) = owner
            && self.contents.manifest.node(id).is_none()
            && !self.contents.records.contains_key(id)
        {
            return Err(Error::NotFound(id.clone()));
        }
        let name = self.notes_name(owner)?;
        let text = normalize_notes(text);
        self.write_text(&relative(NOTES, &name), &text)?;
        match owner {
            NotesOwner::Node(id) => {
                self.contents.notes.insert(id.clone(), text);
            }
            NotesOwner::Project => self.contents.project_notes = Some(text),
        }
        Ok(())
    }

    /// Removes the notes of a node or of the project. If there are no notes,
    /// nothing happens.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be removed.
    pub fn remove_notes(&mut self, owner: &NotesOwner) -> Result<()> {
        let rel = relative(NOTES, &self.notes_name(owner)?);
        remove(&self.absolute(&rel), &rel)?;
        self.layout.bases.remove(&rel);
        match owner {
            NotesOwner::Node(id) => {
                self.contents.notes.remove(id);
            }
            NotesOwner::Project => self.contents.project_notes = None,
        }
        Ok(())
    }
}

/// Puts a node into the binder list at the place that the position gives.
///
/// A node goes after the whole subtree of its previous sibling, so a binder
/// that lists each folder before its children stays in that order.
fn insert_node(manifest: &mut Manifest, node: Node, position: &Position) {
    let sibling_indexes: Vec<usize> = manifest
        .binder
        .iter()
        .enumerate()
        .filter(|(_, other)| other.parent == node.parent)
        .map(|(index, _)| index)
        .collect();
    let after_sibling = |index: usize| index_after_subtree(&manifest.binder, index);
    let index = match position {
        Position::First => sibling_indexes.first().copied(),
        Position::After(after) => manifest
            .binder
            .iter()
            .position(|other| &other.id == after && other.parent == node.parent)
            .map(after_sibling)
            .or_else(|| sibling_indexes.last().copied().map(after_sibling)),
        Position::Last => sibling_indexes.last().copied().map(after_sibling),
    };
    let index = index.unwrap_or(manifest.binder.len());
    manifest.binder.insert(index, node);
}

/// The index after a node and the nodes that follow it directly and are
/// below it.
fn index_after_subtree(binder: &[Node], index: usize) -> usize {
    let mut subtree = BTreeSet::from([&binder[index].id]);
    let mut end = index + 1;
    while let Some(next) = binder.get(end) {
        let Parent::Folder(parent) = &next.parent else {
            break;
        };
        if !subtree.contains(parent) {
            break;
        }
        subtree.insert(&next.id);
        end += 1;
    }
    end
}
