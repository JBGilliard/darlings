//! The example project of Appendix B of the specification.

mod fixture;

use darlings_format::{NodeKind, Project, RecordKind, validate, write};
use fixture::{ARRIVAL, CHAPTER_ONE, EPIGRAPH, STORM, fixture_copy, id, snapshot};

#[test]
fn the_fixture_has_no_problems() {
    let dir = fixture_copy();
    assert_eq!(validate(dir.path()).expect("opens"), []);
}

#[test]
fn the_fixture_is_read_into_the_model() {
    let dir = fixture_copy();
    let project = Project::open(dir.path()).expect("opens");
    let data = project.data();
    assert_eq!(data.manifest.title, "The Salt Road");
    assert_eq!(data.manifest.binder.len(), 12);
    assert_eq!(data.scenes.len(), 6);
    assert_eq!(data.attachments.len(), 1);
    assert_eq!(data.records.len(), 4);
    assert_eq!(data.notes.len(), 2);
    assert!(data.project_notes.is_some());
    assert_eq!(
        data.scenes[&id(ARRIVAL)].attributes.keywords,
        ["sea", "salt"]
    );
    assert_eq!(
        data.manifest
            .node(&id(CHAPTER_ONE))
            .map(darlings_format::Node::kind),
        Some(NodeKind::Folder)
    );
    assert!(matches!(
        data.records[&id(STORM)].kind,
        RecordKind::Passage { .. }
    ));
    assert!(data.scenes.contains_key(&id(EPIGRAPH)));
}

#[test]
fn read_then_write_gives_the_same_bytes() {
    let dir = fixture_copy();
    let before = snapshot(dir.path());
    let project = Project::open(dir.path()).expect("opens");
    let report = write(dir.path(), project.data()).expect("writes");
    assert_eq!(report.written, Vec::<std::path::PathBuf>::new());
    assert!(report.unchanged > 0);
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn a_write_to_an_empty_folder_gives_the_bytes_of_the_fixture() {
    let source = fixture_copy();
    let project = Project::open(source.path()).expect("opens");
    let target = tempfile::tempdir().expect("temp dir");
    write(target.path(), project.data()).expect("writes");
    assert_eq!(snapshot(target.path()), snapshot(source.path()));
}

#[test]
fn a_write_leaves_no_temporary_file() {
    let source = fixture_copy();
    let project = Project::open(source.path()).expect("opens");
    let target = tempfile::tempdir().expect("temp dir");
    write(target.path(), project.data()).expect("writes");
    let names: Vec<String> = snapshot(target.path())
        .keys()
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    assert!(
        names.iter().all(|name| !name.contains(".darlings-tmp-")),
        "{names:?}"
    );
}
