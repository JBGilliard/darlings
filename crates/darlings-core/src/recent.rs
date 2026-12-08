//! The list of the projects that the user opened last.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// The number of projects that the list keeps.
pub const RECENT_LIMIT: usize = 10;

/// One project in the list.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct RecentProject {
    /// The folder of the project.
    pub path: String,
    /// The title that the project had when it was opened last.
    pub title: String,
}

/// The projects that the user opened last, newest first.
#[derive(Clone, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub struct RecentProjects {
    projects: Vec<RecentProject>,
}

impl RecentProjects {
    /// Reads the list from a file. A file that does not exist or that cannot
    /// be read gives an empty list. The list is a convenience, so a damaged
    /// file is not an error.
    #[must_use]
    pub fn load(file: &Path) -> Self {
        fs::read(file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// The projects, newest first.
    #[must_use]
    pub fn projects(&self) -> &[RecentProject] {
        &self.projects
    }

    /// Puts a project first. A project that was in the list moves to the
    /// first place. The list keeps [`RECENT_LIMIT`] projects.
    pub fn remember(&mut self, path: &str, title: &str) {
        self.projects.retain(|project| project.path != path);
        self.projects.insert(
            0,
            RecentProject {
                path: path.to_owned(),
                title: title.to_owned(),
            },
        );
        self.projects.truncate(RECENT_LIMIT);
    }

    /// Removes a project from the list. A project that is not in the list is
    /// ignored.
    pub fn forget(&mut self, path: &str) {
        self.projects.retain(|project| project.path != path);
    }

    /// Writes the list to a file. The write goes through a temporary file and
    /// a rename, so a stop in the middle leaves the old list.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] if the file cannot be written.
    pub fn save(&self, file: &Path) -> Result<()> {
        let io = |source| Error::Io {
            path: file.display().to_string(),
            source,
        };
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder).map_err(io)?;
        }
        let temporary = file.with_extension("json.tmp");
        let bytes =
            serde_json::to_vec_pretty(self).map_err(|error| io(std::io::Error::other(error)))?;
        fs::write(&temporary, bytes).map_err(io)?;
        fs::rename(&temporary, file).map_err(io)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_project_is_first() {
        let mut list = RecentProjects::default();
        list.remember("/a", "A");
        list.remember("/b", "B");
        assert_eq!(list.projects()[0].path, "/b");
    }

    #[test]
    fn a_project_is_in_the_list_once() {
        let mut list = RecentProjects::default();
        list.remember("/a", "A");
        list.remember("/b", "B");
        list.remember("/a", "A again");
        assert_eq!(list.projects().len(), 2);
        assert_eq!(list.projects()[0].title, "A again");
    }

    #[test]
    fn the_list_keeps_ten_projects() {
        let mut list = RecentProjects::default();
        for number in 0..15 {
            list.remember(&format!("/p{number}"), "P");
        }
        assert_eq!(list.projects().len(), RECENT_LIMIT);
        assert_eq!(list.projects()[0].path, "/p14");
        assert_eq!(list.projects()[9].path, "/p5");
    }

    #[test]
    fn forget_removes_a_project() {
        let mut list = RecentProjects::default();
        list.remember("/a", "A");
        list.forget("/a");
        list.forget("/missing");
        assert!(list.projects().is_empty());
    }

    #[test]
    fn the_list_survives_a_save_and_a_load() {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("config/recent.json");
        let mut list = RecentProjects::default();
        list.remember("/a", "A");
        list.save(&file).expect("save");
        assert_eq!(RecentProjects::load(&file), list);
    }

    #[test]
    fn a_damaged_file_gives_an_empty_list() {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("recent.json");
        fs::write(&file, "{ not json").expect("write");
        assert!(RecentProjects::load(&file).projects().is_empty());
        assert!(
            RecentProjects::load(&dir.path().join("none.json"))
                .projects()
                .is_empty()
        );
    }
}
