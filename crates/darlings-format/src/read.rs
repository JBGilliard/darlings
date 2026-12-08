//! Reads a project folder into the model (spec sections 2 to 11 and 13.3).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::error::{Error, Result};
use crate::fsio::{Digest, read_optional};
use crate::manifest::{MANIFEST_NAME, ParsedManifest, parse_manifest};
use crate::model::{Attachment, NodeContent, ProjectContents, Record, RecordKind, Scene, Section};
use crate::names::{
    MAX_PATH_UNITS, PROJECT_NOTES_NAME, TEMP_PREFIX, colliding_names, has_conflict_text,
    ids_in_name, parse_file_name, parse_notes_name, path_units,
};
use crate::problem::{Code, Problem};
use crate::scene_file::{decode_text, has_front_matter, parse_record, parse_scene};
use crate::types::Id;
use crate::validate::validate_contents;

pub(crate) const MANUSCRIPT: &str = "manuscript";
pub(crate) const RESEARCH: &str = "research";
pub(crate) const GRAVEYARD: &str = "graveyard";
pub(crate) const NOTES: &str = "notes";

/// Where the files of the model are on the disk, and what they held when this
/// program read them.
#[derive(Clone, Default, Debug)]
pub(crate) struct Layout {
    /// The scene file of each scene, relative to the project folder.
    pub(crate) scenes: BTreeMap<Id, PathBuf>,
    /// The file of each attachment of the binder.
    pub(crate) attachments: BTreeMap<Id, PathBuf>,
    /// The record file of each record of the graveyard.
    pub(crate) records: BTreeMap<Id, PathBuf>,
    /// The attachment file of each record of the kind `file`.
    pub(crate) record_attachments: BTreeMap<Id, PathBuf>,
    /// The digest of each text file, as it was read or written.
    pub(crate) bases: BTreeMap<PathBuf, Digest>,
}

/// A project that was read.
pub(crate) struct Loaded {
    pub(crate) contents: ProjectContents,
    pub(crate) layout: Layout,
    pub(crate) problems: Vec<Problem>,
    pub(crate) manifest_lossy: bool,
    pub(crate) title_comments: BTreeMap<Id, String>,
}

struct Entry {
    name: String,
    path: PathBuf,
    modified: SystemTime,
}

fn list_files(root: &Path, folder: &str) -> Result<Vec<Entry>> {
    let directory = root.join(folder);
    let reader = match fs::read_dir(&directory) {
        Ok(reader) => reader,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(Error::io(folder, error)),
    };
    let mut entries = Vec::new();
    for item in reader {
        let item = item.map_err(|error| Error::io(folder, error))?;
        let Ok(metadata) = fs::metadata(item.path()) else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        let name = item.file_name().to_string_lossy().into_owned();
        entries.push(Entry {
            path: Path::new(folder).join(&name),
            modified: metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            name,
        });
    }
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(entries)
}

/// A file with a name of the form of section 11.1.
struct Candidate {
    entry: Entry,
    id: Id,
    extension: String,
}

impl Candidate {
    fn is_text(&self) -> bool {
        self.extension == "md"
    }
}

/// The files of one folder, sorted by what they are.
#[derive(Default)]
struct Folder {
    candidates: Vec<Candidate>,
}

/// A scene file or record that was parsed.
struct ParsedFile {
    candidate: Candidate,
    content: Content,
}

enum Content {
    Scene(Scene),
    Record(Record),
}

impl ParsedFile {
    fn file_id(&self) -> &Id {
        match &self.content {
            Content::Scene(scene) => &scene.id,
            Content::Record(record) => &record.id,
        }
    }
}

struct Reader<'a> {
    root: &'a Path,
    problems: Vec<Problem>,
    layout: Layout,
    known: BTreeSet<Id>,
}

pub(crate) fn load(root: &Path) -> Result<Loaded> {
    let manifest_path = root.join(MANIFEST_NAME);
    let bytes = read_optional(&manifest_path)?.ok_or_else(|| Error::ManifestMissing {
        path: manifest_path.clone(),
    })?;
    let text = decode_text(&bytes).map_err(|error| Error::ManifestSyntax {
        path: manifest_path.clone(),
        line: 1,
        column: 1,
        message: error.message,
    })?;
    let ParsedManifest {
        manifest,
        problems,
        lossy,
        title_comments,
    } = parse_manifest(&manifest_path, &text)?;

    let mut reader = Reader {
        root,
        problems,
        layout: Layout::default(),
        known: manifest.binder.iter().map(|node| node.id.clone()).collect(),
    };
    reader
        .layout
        .bases
        .insert(PathBuf::from(MANIFEST_NAME), Digest::of(&bytes));
    reader.report_manifest_copies()?;

    let listings: Vec<(&str, Vec<Entry>)> = [MANUSCRIPT, RESEARCH, GRAVEYARD, NOTES]
        .into_iter()
        .map(|folder| list_files(root, folder).map(|entries| (folder, entries)))
        .collect::<Result<_>>()?;
    for (_, entries) in &listings {
        for entry in entries {
            if let Some(parsed) = parse_file_name(&entry.name) {
                reader.known.insert(parsed.id);
            } else if let Some(id) = parse_notes_name(&entry.name) {
                reader.known.insert(id);
            }
        }
    }

    let mut contents = ProjectContents::new(manifest);
    let mut folders: BTreeMap<&str, Folder> = BTreeMap::new();
    for (name, entries) in listings {
        if name == NOTES {
            reader.read_notes(entries, &mut contents)?;
        } else {
            folders.insert(name, reader.classify(name, entries));
        }
    }
    reader.assemble(&mut folders, &mut contents)?;

    let mut problems = reader.problems;
    problems.extend(validate_contents(&contents));
    Ok(Loaded {
        contents,
        layout: reader.layout,
        problems,
        manifest_lossy: lossy,
        title_comments,
    })
}

impl Reader<'_> {
    fn report_manifest_copies(&mut self) -> Result<()> {
        for entry in list_files(self.root, "")? {
            let lowered = entry.name.to_lowercase();
            if lowered.starts_with("darlings")
                && lowered.ends_with(".toml")
                && entry.name != MANIFEST_NAME
            {
                self.problems.push(
                    Problem::new(
                        Code::ConflictCopy,
                        "this file is a copy of the manifest that a sync service made (rule 5)",
                    )
                    .at(entry.name),
                );
            }
        }
        Ok(())
    }

    fn conflict(&mut self, entry: &Entry, rule: u8) {
        self.problems.push(
            Problem::new(
                Code::ConflictCopy,
                format!("this file is a conflict copy of a sync service (rule {rule})"),
            )
            .at(&entry.path),
        );
    }

    fn unlisted(&mut self, entry: &Entry, reason: &str) {
        self.problems
            .push(Problem::new(Code::FileUnlisted, reason).at(&entry.path));
    }

    /// Sorts the files of one folder: temporary files, placeholders, conflict
    /// copies, unlisted files and files of the form of section 11.1.
    fn classify(&mut self, folder: &str, entries: Vec<Entry>) -> Folder {
        self.report_name_problems(folder, &entries);
        let mut candidates = Vec::new();
        for entry in entries {
            if entry.name.starts_with(TEMP_PREFIX) {
                continue;
            }
            if entry.name.starts_with('.') && entry.name.ends_with(".icloud") {
                self.problems.push(
                    Problem::new(
                        Code::PlaceholderFile,
                        "a sync service keeps this file in the cloud, and it is not on the disk",
                    )
                    .at(&entry.path),
                );
                continue;
            }
            if entry.name.starts_with('.') {
                continue;
            }
            match parse_file_name(&entry.name) {
                Some(parsed) => candidates.push(Candidate {
                    entry,
                    id: parsed.id,
                    extension: parsed.extension,
                }),
                None => self.invalid_form(&entry),
            }
        }
        self.drop_duplicate_ids(folder, &mut candidates);
        Folder { candidates }
    }

    /// A name that does not have the form of section 11.1 is a conflict copy
    /// (rules 1 and 2) or an unlisted file.
    fn invalid_form(&mut self, entry: &Entry) {
        if ids_in_name(&entry.name)
            .iter()
            .any(|id| self.known.contains(id))
        {
            self.conflict(entry, 2);
        } else if has_conflict_text(&entry.name) {
            self.conflict(entry, 1);
        } else {
            self.unlisted(
                entry,
                "the name of this file does not have the form <slug>-<ULID>.<extension>",
            );
        }
    }

    fn report_name_problems(&mut self, folder: &str, entries: &[Entry]) {
        for entry in entries {
            let shown = format!("{folder}/{}", entry.name);
            let units = path_units(&shown);
            if units > MAX_PATH_UNITS {
                self.problems.push(
                    Problem::new(
                        Code::PathTooLong,
                        format!("the path has {units} UTF-16 code units, and the limit is {MAX_PATH_UNITS}"),
                    )
                    .at(&entry.path),
                );
            }
        }
        for group in colliding_names(entries.iter().map(|entry| entry.name.as_str())) {
            self.problems.push(
                Problem::new(
                    Code::NameCaseCollision,
                    format!(
                        "these names differ only in case or in Unicode form: {}",
                        group.join(", ")
                    ),
                )
                .at(Path::new(folder).join(group[0])),
            );
        }
    }

    /// Rule 3 of section 13.3: two files with the same ID in one folder. The
    /// newest file is the primary file. The others are conflict copies.
    fn drop_duplicate_ids(&mut self, folder: &str, candidates: &mut Vec<Candidate>) {
        let mut groups: BTreeMap<(Id, bool), Vec<usize>> = BTreeMap::new();
        for (index, candidate) in candidates.iter().enumerate() {
            // A record of the kind `file` has a text file and an attachment with one name.
            let separate = folder == GRAVEYARD && candidate.is_text();
            groups
                .entry((candidate.id.clone(), separate))
                .or_default()
                .push(index);
        }
        let mut removed = BTreeSet::new();
        for indexes in groups.values().filter(|indexes| indexes.len() > 1) {
            let primary = indexes
                .iter()
                .copied()
                .max_by(|a, b| {
                    let (a, b) = (&candidates[*a].entry, &candidates[*b].entry);
                    a.modified
                        .cmp(&b.modified)
                        .then_with(|| b.name.cmp(&a.name))
                })
                .unwrap_or(indexes[0]);
            for index in indexes.iter().copied().filter(|index| *index != primary) {
                removed.insert(index);
            }
        }
        let mut kept = Vec::new();
        for (index, candidate) in std::mem::take(candidates).into_iter().enumerate() {
            if removed.contains(&index) {
                self.conflict(&candidate.entry, 3);
            } else {
                kept.push(candidate);
            }
        }
        *candidates = kept;
    }

    fn read_text(&mut self, entry: &Entry) -> Option<String> {
        let bytes = match fs::read(self.root.join(&entry.path)) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.unlisted(entry, &format!("the file cannot be read: {error}"));
                return None;
            }
        };
        match decode_text(&bytes) {
            Ok(text) => {
                self.layout
                    .bases
                    .insert(entry.path.clone(), Digest::of(&bytes));
                Some(text)
            }
            Err(error) => {
                self.unlisted(entry, &error.message);
                None
            }
        }
    }

    fn read_notes(&mut self, entries: Vec<Entry>, contents: &mut ProjectContents) -> Result<()> {
        self.report_name_problems(NOTES, &entries);
        for entry in entries {
            if entry.name.starts_with(TEMP_PREFIX) {
                continue;
            }
            if entry.name.starts_with('.') && entry.name.ends_with(".icloud") {
                self.problems.push(
                    Problem::new(
                        Code::PlaceholderFile,
                        "a sync service keeps this file in the cloud",
                    )
                    .at(&entry.path),
                );
                continue;
            }
            let id = parse_notes_name(&entry.name);
            if id.is_none() && entry.name != PROJECT_NOTES_NAME {
                self.invalid_form(&entry);
                continue;
            }
            let Some(text) = self.read_text(&entry) else {
                continue;
            };
            match id {
                Some(id) => {
                    contents.notes.insert(id, text);
                }
                None => contents.project_notes = Some(text),
            }
        }
        Ok(())
    }

    fn parse_text_file(
        &mut self,
        folder: &str,
        candidate: Candidate,
        contents: &ProjectContents,
    ) -> Option<ParsedFile> {
        let text = self.read_text(&candidate.entry)?;
        if !has_front_matter(&text) {
            self.unlisted(
                &candidate.entry,
                "the file has no front matter, so it is not a scene file",
            );
            return None;
        }
        let is_record = folder == GRAVEYARD && contents.manifest.node(&candidate.id).is_none();
        let parsed = if is_record {
            parse_record(&text).map(Content::Record)
        } else {
            parse_scene(&text).map(Content::Scene)
        };
        match parsed {
            Ok(content) => Some(ParsedFile { candidate, content }),
            Err(error) => {
                let code = if is_record {
                    Code::RecordInvalid
                } else {
                    Code::FrontMatterInvalid
                };
                let mut problem = Problem::new(code, error.message)
                    .at(&candidate.entry.path)
                    .about(&candidate.id);
                if let (Some(line), Some(column)) = (error.line, error.column) {
                    problem = problem.position(line, column);
                }
                self.problems.push(problem);
                None
            }
        }
    }

    fn assemble(
        &mut self,
        folders: &mut BTreeMap<&str, Folder>,
        contents: &mut ProjectContents,
    ) -> Result<()> {
        // Parse every text file of the three folders.
        let mut parsed: BTreeMap<&str, Vec<ParsedFile>> = BTreeMap::new();
        let mut attachments: BTreeMap<&str, Vec<Candidate>> = BTreeMap::new();
        for (folder, content) in std::mem::take(folders) {
            for candidate in content.candidates {
                if candidate.is_text() {
                    if let Some(file) = self.parse_text_file(folder, candidate, contents) {
                        parsed.entry(folder).or_default().push(file);
                    }
                } else {
                    attachments.entry(folder).or_default().push(candidate);
                }
            }
        }
        self.resolve_id_conflicts(&mut parsed);

        // The scenes and the attachments of the binder.
        let nodes: Vec<(Id, NodeContent)> = contents
            .manifest
            .binder
            .iter()
            .map(|node| (node.id.clone(), node.content.clone()))
            .collect();
        let mut seen = BTreeSet::new();
        for (id, content) in nodes {
            if !seen.insert(id.clone()) {
                continue;
            }
            let expected = contents
                .manifest
                .section_of(&id)
                .unwrap_or(Section::Manuscript);
            match content {
                NodeContent::Scene => self.attach_scene(&id, expected, &mut parsed, contents),
                NodeContent::File(_) => {
                    self.attach_file(&id, expected, &mut attachments, contents)?
                }
                NodeContent::Folder(_) => {}
            }
        }
        self.report_leftovers(parsed, attachments, contents)
    }

    /// Rule 4 of section 13.3, and the ID that differs from the name.
    fn resolve_id_conflicts(&mut self, parsed: &mut BTreeMap<&str, Vec<ParsedFile>>) {
        let name_ids: BTreeSet<Id> = parsed
            .values()
            .flatten()
            .map(|file| file.candidate.id.clone())
            .collect();
        for files in parsed.values_mut() {
            let mut kept = Vec::new();
            for file in std::mem::take(files) {
                let file_id = file.file_id().clone();
                if file_id == file.candidate.id {
                    kept.push(file);
                } else if name_ids.contains(&file_id) {
                    self.conflict(&file.candidate.entry, 4);
                } else {
                    self.problems.push(
                        Problem::new(
                            Code::SceneIdMismatch,
                            format!(
                                "the name has the ID {} and the front matter has the ID {file_id}",
                                file.candidate.id
                            ),
                        )
                        .at(&file.candidate.entry.path)
                        .about(&file_id),
                    );
                    kept.push(file);
                }
            }
            *files = kept;
        }
    }

    fn attach_scene(
        &mut self,
        id: &Id,
        expected: Section,
        parsed: &mut BTreeMap<&str, Vec<ParsedFile>>,
        contents: &mut ProjectContents,
    ) {
        let order = [expected.name(), other_section(expected), GRAVEYARD];
        for (rank, folder) in order.iter().enumerate() {
            let Some(files) = parsed.get_mut(folder) else {
                continue;
            };
            let Some(position) = files
                .iter()
                .position(|file| matches!(&file.content, Content::Scene(scene) if &scene.id == id))
            else {
                continue;
            };
            let file = files.remove(position);
            let Content::Scene(scene) = file.content else {
                continue;
            };
            if rank > 0 {
                self.problems.push(
                    Problem::new(
                        Code::NodeFileMisplaced,
                        format!(
                            "the file is not in the folder `{}` of its section",
                            expected.name()
                        ),
                    )
                    .at(&file.candidate.entry.path)
                    .about(id),
                );
            }
            self.layout
                .scenes
                .insert(id.clone(), file.candidate.entry.path);
            contents.scenes.insert(id.clone(), scene);
            return;
        }
        if !self.has_unreadable_file(id) {
            self.problems.push(
                Problem::new(
                    Code::NodeFileMissing,
                    "the binder has a scene that has no file",
                )
                .about(id),
            );
        }
    }

    /// A file that exists but cannot be read has a problem already.
    fn has_unreadable_file(&self, id: &Id) -> bool {
        self.problems.iter().any(|problem| {
            matches!(problem.code, Code::FrontMatterInvalid | Code::FileUnlisted)
                && problem.id.as_ref() == Some(id)
        })
    }

    fn attach_file(
        &mut self,
        id: &Id,
        expected: Section,
        attachments: &mut BTreeMap<&str, Vec<Candidate>>,
        contents: &mut ProjectContents,
    ) -> Result<()> {
        for (rank, folder) in [expected.name(), other_section(expected), GRAVEYARD]
            .iter()
            .enumerate()
        {
            let Some(files) = attachments.get_mut(folder) else {
                continue;
            };
            let Some(position) = files.iter().position(|file| &file.id == id) else {
                continue;
            };
            let file = files.remove(position);
            let bytes = fs::read(self.root.join(&file.entry.path))
                .map_err(|error| Error::io(&file.entry.path, error))?;
            if rank > 0 {
                self.problems.push(
                    Problem::new(
                        Code::NodeFileMisplaced,
                        format!(
                            "the file is not in the folder `{}` of its section",
                            expected.name()
                        ),
                    )
                    .at(&file.entry.path)
                    .about(id),
                );
            }
            contents.attachments.insert(
                id.clone(),
                Attachment {
                    extension: file.extension,
                    bytes,
                },
            );
            self.layout.attachments.insert(id.clone(), file.entry.path);
            return Ok(());
        }
        self.problems.push(
            Problem::new(
                Code::NodeFileMissing,
                "the binder has an attachment that has no file",
            )
            .about(id),
        );
        Ok(())
    }

    /// What is left after the nodes took their files: unlisted scenes, the
    /// records of the graveyard and unlisted files.
    fn report_leftovers(
        &mut self,
        parsed: BTreeMap<&str, Vec<ParsedFile>>,
        mut attachments: BTreeMap<&str, Vec<Candidate>>,
        contents: &mut ProjectContents,
    ) -> Result<()> {
        for (folder, files) in parsed {
            for file in files {
                match file.content {
                    Content::Record(mut record) if folder == GRAVEYARD => {
                        if matches!(record.kind, RecordKind::File { .. }) {
                            self.attach_record_file(
                                &mut record,
                                &mut attachments,
                                &file.candidate,
                            )?;
                        }
                        self.layout
                            .records
                            .insert(record.id.clone(), file.candidate.entry.path);
                        contents.records.insert(record.id.clone(), record);
                    }
                    Content::Scene(scene) => {
                        self.problems.push(
                            Problem::new(
                                Code::SceneUnlisted,
                                "this scene file has no node in the binder",
                            )
                            .at(&file.candidate.entry.path)
                            .about(&scene.id),
                        );
                    }
                    Content::Record(record) => {
                        self.problems.push(
                            Problem::new(
                                Code::SceneUnlisted,
                                "this file has the front matter of a record, outside the graveyard",
                            )
                            .at(&file.candidate.entry.path)
                            .about(&record.id),
                        );
                    }
                }
            }
        }
        for files in attachments.into_values() {
            for file in files {
                self.unlisted(
                    &file.entry,
                    "this file has no node in the binder and no record",
                );
            }
        }
        Ok(())
    }

    fn attach_record_file(
        &mut self,
        record: &mut Record,
        attachments: &mut BTreeMap<&str, Vec<Candidate>>,
        record_file: &Candidate,
    ) -> Result<()> {
        let found = attachments.get_mut(GRAVEYARD).and_then(|files| {
            files
                .iter()
                .position(|file| file.id == record.id)
                .map(|index| files.remove(index))
        });
        let Some(file) = found else {
            self.problems.push(
                Problem::new(
                    Code::RecordInvalid,
                    "the record of an attachment has no attachment file",
                )
                .at(&record_file.entry.path)
                .about(&record.id),
            );
            return Ok(());
        };
        let bytes = fs::read(self.root.join(&file.entry.path))
            .map_err(|error| Error::io(&file.entry.path, error))?;
        if let RecordKind::File { attachment, .. } = &mut record.kind {
            *attachment = Attachment {
                extension: file.extension,
                bytes,
            };
        }
        self.layout
            .record_attachments
            .insert(record.id.clone(), file.entry.path);
        Ok(())
    }
}

fn other_section(section: Section) -> &'static str {
    match section {
        Section::Manuscript => RESEARCH,
        Section::Research => MANUSCRIPT,
    }
}
