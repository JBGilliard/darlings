//! Helpers for the integration tests.

#![allow(dead_code, reason = "each test file uses some of the helpers")]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use darlings_format::{Code, Id, Problem};
use tempfile::TempDir;

pub const EPIGRAPH: &str = "01KAZ1N0W02R00K6AGV0VFCXEC";
pub const PART_ONE: &str = "01KAW1GVC01HEAD8X4A1JH69RE";
pub const CHAPTER_ONE: &str = "01KAWSHWR0H4QX4FR84G98PBSK";
pub const ARRIVAL: &str = "01KAZSP28027H6P3AMKDQG6STT";
pub const THE_INN: &str = "01KB0HQ3M0HM8HEE7QV4YSR5S4";
pub const CHAPTER_TWO: &str = "01KAXHJY40JMRNV7E9Z0C1HT0H";
pub const THE_CROSSING: &str = "01KB19R500TEP0Y8EXPSPATJH6";
pub const PART_TWO: &str = "01KAY9KZG0G7KYHRJXJG7DJ13N";
pub const SALT: &str = "01KB21S6C0YA61ZCBW4E8C34PF";
pub const PLACES: &str = "01KB2ST7R0M2FT2W5K70WJCC2S";
pub const SALT_ROAD: &str = "01KB3HV9401ZBF578DN6AKYJ7H";
pub const COAST_MAP: &str = "01KB49WAG0CP69BSGAYP9VT16F";
pub const OLD_OPENING: &str = "01KB51XBW072CFKTYTSG6B3RMW";
pub const CHAPTER_THREE: &str = "01KB5SYD80VF28X0CQ7R5YSNXG";
pub const LIGHTHOUSE: &str = "01KB6HZEM0DD64M8YNJRH1FFND";
pub const STORM: &str = "01KB7A0G003RKRMTK3XGJEVSN4";
/// An ID that no file of the fixture has.
pub const UNUSED: &str = "01KC00000000000000000000AA";

pub fn id(text: &str) -> Id {
    Id::parse(text).expect("valid ULID")
}

/// The fixture of Appendix B of the specification.
pub fn fixture_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/format/appendix-b")
}

/// A copy of the fixture in a temporary folder.
pub fn fixture_copy() -> TempDir {
    let dir = tempfile::tempdir().expect("temp dir");
    copy_tree(&fixture_path(), dir.path());
    dir
}

pub fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("create folder");
    for entry in fs::read_dir(from).expect("list folder") {
        let entry = entry.expect("entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("copy file");
        }
    }
}

/// All files of a folder with their bytes, by path relative to the folder.
pub fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    collect(root, root, &mut files);
    files
}

fn collect(root: &Path, folder: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in fs::read_dir(folder).expect("list folder") {
        let entry = entry.expect("entry");
        let path = entry.path();
        if entry.file_type().expect("type").is_dir() {
            collect(root, &path, files);
        } else {
            let relative = path.strip_prefix(root).expect("inside root").to_owned();
            files.insert(relative, fs::read(&path).expect("read file"));
        }
    }
}

/// The name of the only file in a folder that starts with a text.
pub fn file_starting_with(folder: &Path, prefix: &str) -> PathBuf {
    let mut found: Vec<PathBuf> = fs::read_dir(folder)
        .expect("list folder")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(prefix))
        })
        .collect();
    assert_eq!(found.len(), 1, "files that start with {prefix}: {found:?}");
    found.remove(0)
}

pub fn edit(path: &Path, change: impl FnOnce(String) -> String) {
    let text = fs::read_to_string(path).expect("read file");
    fs::write(path, change(text)).expect("write file");
}

pub fn append(path: &Path, text: &str) {
    edit(path, |old| format!("{old}{text}"));
}

pub fn codes(problems: &[Problem]) -> Vec<Code> {
    problems.iter().map(|problem| problem.code).collect()
}

pub fn has_code(problems: &[Problem], code: Code) -> bool {
    problems.iter().any(|problem| problem.code == code)
}
