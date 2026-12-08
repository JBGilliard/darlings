//! One test for each validation code and for each error that stops an open.
//!
//! Each test copies the fixture of Appendix B, breaks one thing and checks the
//! code that validation reports.

mod fixture;

use std::fs;
use std::path::Path;

use darlings_format::{Code, Error, Problem, Project, validate};
use fixture::{
    ARRIVAL, CHAPTER_ONE, PART_ONE, SALT, THE_INN, UNUSED, append, edit, file_starting_with,
    fixture_copy, has_code,
};
use tempfile::TempDir;

const MANIFEST: &str = "darlings.toml";

fn broken(change: impl FnOnce(&Path)) -> TempDir {
    let dir = fixture_copy();
    change(dir.path());
    dir
}

fn problems_of(dir: &TempDir) -> Vec<Problem> {
    validate(dir.path()).expect("the project opens")
}

fn assert_code(dir: &TempDir, code: Code) -> Problem {
    let problems = problems_of(dir);
    problems
        .iter()
        .find(|problem| problem.code == code)
        .unwrap_or_else(|| panic!("no {code} in {problems:#?}"))
        .clone()
}

fn manifest(root: &Path) -> std::path::PathBuf {
    root.join(MANIFEST)
}

fn node(id: &str, kind: &str, parent: &str) -> String {
    format!(
        "\n[[binder]]\nid = \"{id}\"\nkind = \"{kind}\"\nparent = \"{parent}\"\ntitle = \"T\"\n"
    )
}

// ---- errors that stop an open

#[test]
fn manifest_missing() {
    let dir = broken(|root| fs::remove_file(manifest(root)).expect("remove"));
    let error = Project::open(dir.path()).expect_err("no manifest");
    assert_eq!(error.code(), Some("manifest-missing"));
}

#[test]
fn manifest_syntax_error_has_line_and_column() {
    let dir = broken(|root| append(&manifest(root), "\nbroken = \n"));
    let error = Project::open(dir.path()).expect_err("bad TOML");
    let Error::ManifestSyntax {
        line, column, path, ..
    } = &error
    else {
        panic!("{error}")
    };
    assert_eq!(error.code(), Some("manifest-syntax"));
    assert!(path.ends_with(MANIFEST));
    assert!(*line > 40 && *column > 1, "{line}:{column}");
}

#[test]
fn manifest_invalid_without_title_id_or_version() {
    for key in [
        "title = \"The Salt Road\"\n",
        "id = \"01KAV9FT004TFF59TDWH9EDD1R\"\n",
        "format_version = \"0.1\"\n",
    ] {
        let dir = broken(|root| edit(&manifest(root), |text| text.replacen(key, "", 1)));
        let error = Project::open(dir.path()).expect_err("a required key is missing");
        assert_eq!(error.code(), Some("manifest-invalid"), "{key}: {error}");
    }
}

#[test]
fn manifest_invalid_with_a_title_that_is_not_a_string() {
    let dir = broken(|root| {
        edit(&manifest(root), |t| {
            t.replace("title = \"The Salt Road\"", "title = 5")
        })
    });
    let error = Project::open(dir.path()).expect_err("title is a number");
    assert_eq!(error.code(), Some("manifest-invalid"));
}

#[test]
fn version_too_new() {
    let dir = broken(|root| edit(&manifest(root), |t| t.replace("\"0.1\"", "\"0.2\"")));
    let error = Project::open(dir.path()).expect_err("newer version");
    assert_eq!(error.code(), Some("version-too-new"));
    assert!(error.to_string().contains("0.2"), "{error}");
    let dir = broken(|root| edit(&manifest(root), |t| t.replace("\"0.1\"", "\"1.0\"")));
    assert_eq!(
        Project::open(dir.path()).expect_err("newer major").code(),
        Some("version-too-new")
    );
}

#[test]
fn version_too_old() {
    let dir = broken(|root| edit(&manifest(root), |t| t.replace("\"0.1\"", "\"0.0\"")));
    let error = Project::open(dir.path()).expect_err("older version");
    assert_eq!(error.code(), Some("version-too-old"));
}

// ---- the binder

#[test]
fn binder_duplicate_id() {
    let dir = broken(|root| {
        append(
            &manifest(root),
            &node(fixture::EPIGRAPH, "folder", "manuscript"),
        )
    });
    assert_code(&dir, Code::BinderDuplicateId);
}

#[test]
fn binder_dangling_parent() {
    let dir = broken(|root| {
        append(
            &manifest(root),
            &node(UNUSED, "folder", "01KC00000000000000000000AB"),
        )
    });
    assert_code(&dir, Code::BinderDanglingParent);
}

#[test]
fn binder_parent_not_folder() {
    let dir = broken(|root| append(&manifest(root), &node(UNUSED, "folder", ARRIVAL)));
    assert_code(&dir, Code::BinderParentNotFolder);
}

#[test]
fn binder_loop_is_reported_once() {
    let a = "01KC00000000000000000000AA";
    let b = "01KC00000000000000000000AB";
    let dir = broken(|root| {
        append(&manifest(root), &node(a, "folder", b));
        append(&manifest(root), &node(b, "folder", a));
    });
    let loops = problems_of(&dir)
        .into_iter()
        .filter(|p| p.code == Code::BinderLoop)
        .count();
    assert_eq!(loops, 1);
}

#[test]
fn binder_file_outside_research() {
    let dir = broken(|root| append(&manifest(root), &node(UNUSED, "file", "manuscript")));
    assert_code(&dir, Code::BinderFileOutsideResearch);
}

#[test]
fn binder_node_invalid() {
    let dir = broken(|root| append(&manifest(root), &node(UNUSED, "banana", "manuscript")));
    let problem = assert_code(&dir, Code::BinderNodeInvalid);
    assert_eq!(
        problem.id.as_ref().map(ToString::to_string).as_deref(),
        Some(UNUSED)
    );
}

#[test]
fn manifest_key_invalid() {
    let dir = broken(|root| {
        edit(&manifest(root), |t| {
            t.replace("words = 90000", "words = \"many\"")
        })
    });
    assert_code(&dir, Code::ManifestKeyInvalid);
}

#[test]
fn definition_invalid() {
    let dir = broken(|root| edit(&manifest(root), |t| t.replace("\"#2a6f97\"", "\"blue\"")));
    assert_code(&dir, Code::DefinitionInvalid);
}

#[test]
fn definition_duplicate_key() {
    let dir = broken(|root| {
        append(
            &manifest(root),
            "\n[[labels]]\nkey = \"pov-mara\"\nname = \"Again\"\n",
        )
    });
    assert_code(&dir, Code::DefinitionDuplicateKey);
}

#[test]
fn key_undefined() {
    let dir = broken(|root| {
        let salt = file_starting_with(&root.join("manuscript"), "salt-");
        edit(&salt, |t| {
            t.replace("status: \"draft\"", "status: \"gone\"")
        });
    });
    let problem = assert_code(&dir, Code::KeyUndefined);
    assert!(problem.message.contains("gone"));
}

// ---- files

#[test]
fn node_file_missing() {
    let dir = broken(|root| {
        fs::remove_file(file_starting_with(&root.join("manuscript"), "salt-")).expect("remove")
    });
    let problem = assert_code(&dir, Code::NodeFileMissing);
    assert_eq!(problem.id.map(|id| id.to_string()).as_deref(), Some(SALT));
}

#[test]
fn node_file_misplaced_is_still_used() {
    let dir = broken(|root| {
        let salt = file_starting_with(&root.join("manuscript"), "salt-");
        fs::rename(
            &salt,
            root.join("research").join(salt.file_name().expect("name")),
        )
        .expect("move");
    });
    assert_code(&dir, Code::NodeFileMisplaced);
    let project = Project::open(dir.path()).expect("opens");
    assert!(project.contents().scenes.contains_key(&fixture::id(SALT)));
}

#[test]
fn scene_unlisted() {
    let text = format!("---\nid: \"{UNUSED}\"\ntitle: \"Lost\"\n---\nText.\n");
    let dir = broken(|root| {
        fs::write(
            root.join("manuscript").join(format!("lost-{UNUSED}.md")),
            text,
        )
        .expect("write")
    });
    assert_code(&dir, Code::SceneUnlisted);
}

#[test]
fn file_unlisted_is_kept() {
    let dir = broken(|root| fs::write(root.join("manuscript/readme.txt"), "x").expect("write"));
    let problem = assert_code(&dir, Code::FileUnlisted);
    assert!(
        problem
            .path
            .is_some_and(|path| path.ends_with("readme.txt"))
    );
    assert!(dir.path().join("manuscript/readme.txt").exists());
}

#[test]
fn file_without_front_matter_is_unlisted() {
    let dir = broken(|root| {
        fs::write(
            root.join("manuscript").join(format!("plain-{UNUSED}.md")),
            "Just text.\n",
        )
        .expect("write");
    });
    assert_code(&dir, Code::FileUnlisted);
}

#[test]
fn scene_id_mismatch() {
    let dir = broken(|root| {
        let inn = file_starting_with(&root.join("manuscript"), "the-inn-");
        edit(&inn, |t| t.replace(THE_INN, UNUSED));
    });
    assert_code(&dir, Code::SceneIdMismatch);
}

#[test]
fn front_matter_invalid_has_line_and_column() {
    let dir = broken(|root| {
        let inn = file_starting_with(&root.join("manuscript"), "the-inn-");
        edit(&inn, |t| {
            t.replace("title: \"The inn\"", "title: \"The inn")
        });
    });
    let problem = assert_code(&dir, Code::FrontMatterInvalid);
    assert!(
        problem.line.is_some() && problem.column.is_some(),
        "{problem:?}"
    );
}

#[test]
fn front_matter_invalid_with_a_wrong_type() {
    let dir = broken(|root| {
        let inn = file_starting_with(&root.join("manuscript"), "the-inn-");
        edit(&inn, |t| t.replace("title: \"The inn\"", "title: 5"));
    });
    let problem = assert_code(&dir, Code::FrontMatterInvalid);
    assert!(problem.message.contains("title"));
}

#[test]
fn record_invalid() {
    let dir = broken(|root| {
        let record = file_starting_with(&root.join("graveyard"), "old-opening-");
        edit(&record, |t| {
            t.replace("kind: \"scene\"", "kind: \"banana\"")
        });
    });
    assert_code(&dir, Code::RecordInvalid);
}

#[test]
fn notes_orphan() {
    let dir = broken(|root| {
        fs::write(root.join("notes").join(format!("{UNUSED}.md")), "x\n").expect("write")
    });
    assert_code(&dir, Code::NotesOrphan);
}

#[test]
fn project_notes_are_not_an_orphan() {
    let dir = fixture_copy();
    assert!(!has_code(&problems_of(&dir), Code::NotesOrphan));
}

#[test]
fn link_broken() {
    let dir = broken(|root| {
        let salt = file_starting_with(&root.join("manuscript"), "salt-");
        append(&salt, &format!("See [x](darlings:{UNUSED}).\n"));
    });
    assert_code(&dir, Code::LinkBroken);
}

#[test]
fn placeholder_file_is_not_unlisted() {
    let dir = broken(|root| {
        fs::write(
            root.join("manuscript")
                .join(format!(".arrival-{ARRIVAL}.md.icloud")),
            "",
        )
        .expect("write");
    });
    let problems = problems_of(&dir);
    assert!(has_code(&problems, Code::PlaceholderFile));
    assert!(!has_code(&problems, Code::FileUnlisted));
}

#[test]
fn path_too_long() {
    let dir = broken(|root| {
        fs::write(
            root.join("manuscript")
                .join(format!("{}.txt", "a".repeat(120))),
            "x",
        )
        .expect("write")
    });
    assert_code(&dir, Code::PathTooLong);
}

// ---- conflict copies (spec section 13.3)

fn assert_conflict(dir: &TempDir, rule: u8, name_part: &str) {
    let problem = assert_code(dir, Code::ConflictCopy);
    assert!(
        problem.message.contains(&format!("rule {rule}")),
        "{problem:?}"
    );
    assert!(
        problem
            .path
            .as_ref()
            .is_some_and(|path| path.to_string_lossy().contains(name_part)),
        "{problem:?}"
    );
}

#[test]
fn conflict_copy_rule_1_text_in_the_name() {
    let dir = broken(|root| {
        fs::write(root.join("notes/project (conflicted copy).md"), "x\n").expect("write")
    });
    assert_conflict(&dir, 1, "conflicted copy");
}

#[test]
fn conflict_copy_rule_1_syncthing_name() {
    let dir = broken(|root| {
        fs::write(
            root.join("notes/project.sync-conflict-20261201-101500-ABCDEFG.md"),
            "x\n",
        )
        .expect("write")
    });
    assert_conflict(&dir, 1, "sync-conflict");
}

#[test]
fn conflict_copy_rule_2_id_without_the_form() {
    let dir = broken(|root| {
        let arrival = file_starting_with(&root.join("manuscript"), "arrival-");
        let copy = root.join("manuscript").join(format!(
            "arrival-{ARRIVAL} (Joe's conflicted copy 2026-12-01).md"
        ));
        fs::copy(arrival, copy).expect("copy");
    });
    assert_conflict(&dir, 2, "Joe's conflicted copy");
    let project = Project::open(dir.path()).expect("opens");
    assert!(
        project
            .contents()
            .scenes
            .contains_key(&fixture::id(ARRIVAL)),
        "the primary file is used"
    );
}

#[test]
fn conflict_copy_rule_2_icloud_number() {
    let dir = broken(|root| {
        let arrival = file_starting_with(&root.join("manuscript"), "arrival-");
        fs::copy(
            arrival,
            root.join("manuscript")
                .join(format!("arrival-{ARRIVAL} 2.md")),
        )
        .expect("copy");
    });
    assert_conflict(&dir, 2, " 2.md");
}

#[test]
fn conflict_copy_rule_3_two_files_with_one_id() {
    let dir = broken(|root| {
        let arrival = file_starting_with(&root.join("manuscript"), "arrival-");
        fs::copy(
            arrival,
            root.join("manuscript")
                .join(format!("arrival-renamed-{ARRIVAL}.md")),
        )
        .expect("copy");
    });
    assert_conflict(&dir, 3, "arrival-");
    assert_eq!(
        problems_of(&dir)
            .iter()
            .filter(|p| p.code == Code::ConflictCopy)
            .count(),
        1,
        "one file stays primary"
    );
}

#[test]
fn conflict_copy_rule_4_front_matter_id_of_another_file() {
    let dir = broken(|root| {
        let arrival = file_starting_with(&root.join("manuscript"), "arrival-");
        let text = fs::read_to_string(arrival).expect("read");
        fs::write(
            root.join("manuscript").join(format!("other-{UNUSED}.md")),
            text,
        )
        .expect("write");
    });
    assert_conflict(&dir, 4, "other-");
}

#[test]
fn conflict_copy_rule_5_copy_of_the_manifest() {
    let dir = broken(|root| {
        fs::copy(manifest(root), root.join("darlings (conflicted copy).toml"))
            .map(drop)
            .expect("copy")
    });
    assert_conflict(&dir, 5, "darlings (conflicted copy).toml");
}

#[test]
fn a_title_with_the_word_conflict_is_not_a_conflict_copy() {
    let dir = broken(|root| {
        let text = format!("---\nid: \"{UNUSED}\"\ntitle: \"The Conflict\"\n---\nText.\n");
        fs::write(
            root.join("manuscript")
                .join(format!("the-conflict-{UNUSED}.md")),
            text,
        )
        .expect("write");
    });
    assert!(!has_code(&problems_of(&dir), Code::ConflictCopy));
}

#[test]
fn conflict_copies_are_never_deleted_by_open() {
    let dir = broken(|root| {
        fs::write(root.join("notes/project (conflicted copy).md"), "x\n").expect("write")
    });
    Project::open(dir.path()).expect("opens");
    assert!(
        dir.path()
            .join("notes/project (conflicted copy).md")
            .exists()
    );
}

#[test]
fn chapter_one_still_opens_with_problems() {
    let dir = broken(|root| append(&manifest(root), &node(UNUSED, "folder", PART_ONE)));
    let project = Project::open(dir.path()).expect("opens");
    assert!(project.manifest().node(&fixture::id(CHAPTER_ONE)).is_some());
}
