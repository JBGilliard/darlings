//! Writes a whole project (spec section 13.1).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::disk::{check_new_name, find_existing, find_notes, relative};
use crate::error::{Error, Result};
use crate::fsio::{Digest, Expect, make_folder, read_optional, write_atomic};
use crate::manifest::{MANIFEST_NAME, parse_manifest, render_manifest};
use crate::model::{ProjectContents, RecordKind, Section};
use crate::names::{PROJECT_NOTES_NAME, file_name, notes_file_name};
use crate::read::{GRAVEYARD, MANUSCRIPT, NOTES, RESEARCH};
use crate::scene_file::{decode_text, render_record, render_scene};
use crate::types::Id;

/// The folder inside the project that holds data that a program makes.
pub(crate) const DARLINGS_FOLDER: &str = ".darlings";

/// The content of `.darlings/.gitignore` (spec section 12.1).
pub(crate) const DARLINGS_GITIGNORE: &str = "*\n";

/// What a write did.
#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct WriteReport {
    /// The files that the write created or changed, relative to the project
    /// folder.
    pub written: Vec<PathBuf>,
    /// The number of files that already had the bytes of the model.
    pub unchanged: usize,
}

struct Writer<'a> {
    root: &'a Path,
    report: WriteReport,
}

impl Writer<'_> {
    /// Writes a file if its bytes differ from the bytes on the disk.
    fn put(&mut self, folder: &str, name: &str, bytes: &[u8]) -> Result<()> {
        let rel = relative(folder, name);
        let target = self.root.join(&rel);
        match read_optional(&target)? {
            Some(current) if current == bytes => self.report.unchanged += 1,
            Some(current) => {
                write_atomic(&target, &rel, bytes, Expect::Digest(Digest::of(&current)))?;
                self.report.written.push(rel);
            }
            None => {
                write_atomic(&target, &rel, bytes, Expect::Absent)?;
                self.report.written.push(rel);
            }
        }
        Ok(())
    }

    /// The name of the file of an ID: the name that exists, or a new name.
    fn name_for(
        &self,
        folder: &str,
        id: &Id,
        text: bool,
        title: &str,
        extension: &str,
    ) -> Result<String> {
        if let Some(existing) = find_existing(self.root, folder, id, text)? {
            return Ok(existing);
        }
        let name = file_name(title, id, extension);
        check_new_name(self.root, folder, &name)?;
        Ok(name)
    }
}

/// Writes a project to a folder.
///
/// The write makes the four folders and `.darlings/.gitignore`. It writes each
/// file of the model whose bytes differ from the bytes on the disk, and the
/// manifest last. A file that has a name already keeps the name, even if the
/// title changed. Files on the disk that the model does not have stay as they
/// are: a write never deletes a file.
///
/// A second write of the same model changes no bytes.
///
/// # Errors
///
/// Returns an error if a file cannot be written, if a new name breaks the
/// rules of section 11, or if another device changed a file during the write.
pub fn write(root: &Path, contents: &ProjectContents) -> Result<WriteReport> {
    for folder in [MANUSCRIPT, RESEARCH, GRAVEYARD, NOTES, DARLINGS_FOLDER] {
        make_folder(&root.join(folder), Path::new(folder))?;
    }
    let mut writer = Writer {
        root,
        report: WriteReport::default(),
    };
    let gitignore = root.join(DARLINGS_FOLDER).join(".gitignore");
    if !gitignore.exists() {
        writer.put(DARLINGS_FOLDER, ".gitignore", DARLINGS_GITIGNORE.as_bytes())?;
    }

    for (id, scene) in &contents.scenes {
        let section = contents
            .manifest
            .section_of(id)
            .unwrap_or(Section::Manuscript);
        let name = writer.name_for(section.name(), id, true, &scene.attributes.title, "md")?;
        writer.put(section.name(), &name, render_scene(scene).as_bytes())?;
    }
    for (id, attachment) in &contents.attachments {
        let section = contents
            .manifest
            .section_of(id)
            .unwrap_or(Section::Research);
        let title = contents
            .manifest
            .node(id)
            .and_then(|node| match &node.content {
                crate::model::NodeContent::File(attributes) => Some(attributes.title.as_str()),
                _ => None,
            })
            .unwrap_or_default();
        let name = writer.name_for(section.name(), id, false, title, &attachment.extension)?;
        writer.put(section.name(), &name, &attachment.bytes)?;
    }
    for (id, record) in &contents.records {
        let name = writer.name_for(GRAVEYARD, id, true, &record.attributes.title, "md")?;
        writer.put(GRAVEYARD, &name, render_record(record).as_bytes())?;
        if let RecordKind::File { attachment, .. } = &record.kind {
            let stem = name.trim_end_matches(".md");
            writer.put(
                GRAVEYARD,
                &format!("{stem}.{}", attachment.extension),
                &attachment.bytes,
            )?;
        }
    }
    for (id, text) in &contents.notes {
        let name = find_notes(root, id)?.unwrap_or_else(|| notes_file_name(id));
        writer.put(NOTES, &name, normalize_notes(text).as_bytes())?;
    }
    if let Some(text) = &contents.project_notes {
        writer.put(NOTES, PROJECT_NOTES_NAME, normalize_notes(text).as_bytes())?;
    }

    let scene_titles: BTreeMap<Id, String> = contents
        .scenes
        .iter()
        .map(|(id, scene)| (id.clone(), scene.attributes.title.clone()))
        .collect();
    let existing = existing_comments(root)?;
    let manifest = render_manifest(&contents.manifest, &scene_titles, &existing);
    writer.put("", MANIFEST_NAME, manifest.as_bytes())?;
    Ok(writer.report)
}

/// The title comments of the manifest that is on the disk, if there is one.
fn existing_comments(root: &Path) -> Result<BTreeMap<Id, String>> {
    let path = root.join(MANIFEST_NAME);
    let Some(bytes) = read_optional(&path)? else {
        return Ok(BTreeMap::new());
    };
    let comments = decode_text(&bytes)
        .ok()
        .and_then(|text| parse_manifest(&path, &text).ok())
        .map(|parsed| parsed.title_comments);
    Ok(comments.unwrap_or_default())
}

/// Text of a notes file ends with one line feed, or the file is empty.
pub(crate) fn normalize_notes(text: &str) -> String {
    if text.is_empty() || text.ends_with('\n') {
        text.to_owned()
    } else {
        format!("{text}\n")
    }
}

/// Returns an error if the folder is a project already.
pub(crate) fn ensure_new_project(root: &Path) -> Result<()> {
    let manifest = root.join(MANIFEST_NAME);
    if manifest.exists() {
        return Err(Error::ProjectExists { path: manifest });
    }
    Ok(())
}
