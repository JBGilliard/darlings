//! File names on the disk: where a file goes, and what a new name must pass.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::names::{
    MAX_PATH_UNITS, check_file_name, fold_name, parse_file_name, parse_notes_name, path_units,
};
use crate::types::Id;

/// The folder and the name of a file, relative to the project folder.
pub(crate) fn relative(folder: &str, name: &str) -> PathBuf {
    Path::new(folder).join(name)
}

/// The names of the files in a folder. A missing folder is empty.
pub(crate) fn list_names(root: &Path, folder: &str) -> Result<Vec<String>> {
    let reader = match fs::read_dir(root.join(folder)) {
        Ok(reader) => reader,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(Error::io(folder, error)),
    };
    let mut names = Vec::new();
    for item in reader {
        let item = item.map_err(|error| Error::io(folder, error))?;
        names.push(item.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}

/// The name of an existing file of a node, a record or an attachment.
///
/// A file keeps the name that it has, even if the slug is old (spec section
/// 11.7). `text` selects a text file or a file of another kind.
pub(crate) fn find_existing(
    root: &Path,
    folder: &str,
    id: &Id,
    text: bool,
) -> Result<Option<String>> {
    Ok(list_names(root, folder)?.into_iter().find(|name| {
        parse_file_name(name)
            .is_some_and(|parsed| &parsed.id == id && (parsed.extension == "md") == text)
    }))
}

/// The name of an existing notes file of a node.
pub(crate) fn find_notes(root: &Path, id: &Id) -> Result<Option<String>> {
    Ok(list_names(root, "notes")?
        .into_iter()
        .find(|name| parse_notes_name(name).as_ref() == Some(id)))
}

/// Checks the name of a file that a producer is about to create (spec
/// sections 11.3, 11.4 and 11.6).
pub(crate) fn check_new_name(root: &Path, folder: &str, name: &str) -> Result<()> {
    check_file_name(name).map_err(|source| Error::InvalidName {
        name: name.to_owned(),
        source,
    })?;
    let shown = format!("{folder}/{name}");
    let units = path_units(&shown);
    if units > MAX_PATH_UNITS {
        return Err(Error::PathTooLong { path: shown, units });
    }
    let folded = fold_name(name);
    for existing in list_names(root, folder)? {
        if existing == name {
            return Err(Error::AlreadyExists {
                path: relative(folder, name),
            });
        }
        if fold_name(&existing) == folded {
            return Err(Error::NameCollision {
                path: relative(folder, name),
            });
        }
    }
    Ok(())
}
