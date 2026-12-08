//! Tests of the session, on a copy of the example project of the
//! specification.

use std::fs;
use std::path::Path;

use darlings_core::{AttributesInput, DefinitionKind, NodeKind, NodeView, Overview, Session};
use tempfile::TempDir;

const CHAPTER_ONE: &str = "01KAWSHWR0H4QX4FR84G98PBSK";
const ARRIVAL: &str = "01KAZSP28027H6P3AMKDQG6STT";
const THE_INN: &str = "01KB0HQ3M0HM8HEE7QV4YSR5S4";
const PART_ONE: &str = "01KAW1GVC01HEAD8X4A1JH69RE";
const PART_TWO: &str = "01KAY9KZG0G7KYHRJXJG7DJ13N";
const OLD_OPENING: &str = "01KB51XBW072CFKTYTSG6B3RMW";
const SALT: &str = "01KB21S6C0YA61ZCBW4E8C34PF";
const PASSAGE: &str = "01KB7A0G003RKRMTK3XGJEVSN4";

fn copy_tree(from: &Path, to: &Path) {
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

fn open() -> (TempDir, Session) {
    let dir = tempfile::tempdir().expect("temp dir");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/format/appendix-b");
    copy_tree(&source, dir.path());
    let session = Session::open(dir.path()).expect("the fixture opens");
    (dir, session)
}

fn node<'a>(overview: &'a Overview, id: &str) -> &'a NodeView {
    overview
        .nodes
        .iter()
        .find(|node| node.id == id)
        .expect("node")
}

fn children(overview: &Overview, parent: &str) -> Vec<String> {
    overview
        .nodes
        .iter()
        .filter(|node| node.parent == parent)
        .map(|n| n.id.clone())
        .collect()
}

#[test]
fn the_overview_lists_the_binder_in_order() {
    let (_dir, session) = open();
    let overview = session.overview();
    assert_eq!(overview.title, "The Salt Road");
    assert_eq!(overview.nodes.len(), 12);
    assert_eq!(children(&overview, CHAPTER_ONE), [ARRIVAL, THE_INN]);
    assert_eq!(overview.targets.words, Some(90000));
    assert!(overview.problems.is_empty());
}

#[test]
fn a_folder_has_the_words_of_the_scenes_below_it() {
    let (_dir, session) = open();
    let overview = session.overview();
    let own = |id: &str| node(&overview, id).words;
    assert!(own(ARRIVAL) > 0);
    assert_eq!(own(CHAPTER_ONE), own(ARRIVAL) + own(THE_INN));
    assert!(own(PART_ONE) >= own(CHAPTER_ONE));
    assert_eq!(node(&overview, CHAPTER_ONE).kind, NodeKind::Folder);
}

#[test]
fn the_manuscript_total_leaves_out_the_research_section() {
    let (_dir, session) = open();
    let overview = session.overview();
    let manuscript: u64 = overview
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Scene && node.parent != "research")
        .filter(|node| !["01KB3HV9401ZBF578DN6AKYJ7H"].contains(&node.id.as_str()))
        .map(|node| node.words)
        .sum();
    assert_eq!(overview.totals.manuscript, manuscript);
}

#[test]
fn a_save_changes_the_text_and_the_totals() {
    let (dir, mut session) = open();
    let before = session.overview().totals;
    let mut text = session.scene(SALT).expect("scene").body;
    text.push_str("\nOne two three four five.\n");
    let outcome = session.save_scene(SALT, &text).expect("save");
    assert!(outcome.changed);
    assert_eq!(outcome.manuscript_words, before.manuscript + 5);
    assert_eq!(outcome.session_words, 5);
    let again = Session::open(dir.path()).expect("open again");
    assert_eq!(again.scene(SALT).expect("scene").body, text);
}

#[test]
fn a_save_of_the_same_text_changes_nothing() {
    let (_dir, mut session) = open();
    let text = session.scene(SALT).expect("scene").body;
    assert!(!session.save_scene(SALT, &text).expect("save").changed);
    let without_line_feed = text.trim_end_matches('\n');
    assert!(
        !session
            .save_scene(SALT, without_line_feed)
            .expect("save")
            .changed
    );
}

#[test]
fn a_save_of_a_folder_is_an_error() {
    let (_dir, mut session) = open();
    let error = session
        .save_scene(CHAPTER_ONE, "x")
        .expect_err("a folder has no text");
    assert_eq!(error.code(), "not-a-scene");
    assert_eq!(
        session
            .save_scene("nonsense", "x")
            .expect_err("bad ID")
            .code(),
        "invalid-id"
    );
}

#[test]
fn a_file_that_another_device_changed_is_not_replaced() {
    let (dir, mut session) = open();
    let scene_file = fs::read_dir(dir.path().join("manuscript"))
        .expect("list")
        .map(|entry| entry.expect("entry").path())
        .find(|path| path.to_string_lossy().contains(SALT))
        .expect("file");
    let other = format!(
        "{}\nWritten elsewhere.\n",
        fs::read_to_string(&scene_file).expect("read")
    );
    fs::write(&scene_file, &other).expect("write");
    let error = session.save_scene(SALT, "Mine.\n").expect_err("changed");
    assert_eq!(error.code(), "changed-on-disk");
    assert_eq!(fs::read_to_string(&scene_file).expect("read"), other);
}

#[test]
fn add_scene_places_the_scene_by_index() {
    let (_dir, mut session) = open();
    let first = session
        .add_scene("First", CHAPTER_ONE, Some(0))
        .expect("add");
    let middle = session
        .add_scene("Middle", CHAPTER_ONE, Some(2))
        .expect("add");
    let last = session.add_scene("Last", CHAPTER_ONE, None).expect("add");
    assert_eq!(
        children(&session.overview(), CHAPTER_ONE),
        [first, ARRIVAL.to_owned(), middle, THE_INN.to_owned(), last]
    );
}

#[test]
fn add_folder_adds_a_folder_in_a_section() {
    let (_dir, mut session) = open();
    let folder = session
        .add_folder("Part three", "manuscript", None)
        .expect("add");
    let overview = session.overview();
    assert_eq!(node(&overview, &folder).kind, NodeKind::Folder);
    assert_eq!(children(&overview, "manuscript").last(), Some(&folder));
    assert_eq!(
        session
            .add_folder("x", "banana", None)
            .expect_err("bad parent")
            .code(),
        "invalid-parent"
    );
}

#[test]
fn move_counts_the_index_without_the_moved_node() {
    let (_dir, mut session) = open();
    session
        .move_node(THE_INN, CHAPTER_ONE, Some(0))
        .expect("move");
    assert_eq!(
        children(&session.overview(), CHAPTER_ONE),
        [THE_INN, ARRIVAL]
    );
    session
        .move_node(THE_INN, CHAPTER_ONE, Some(1))
        .expect("move");
    assert_eq!(
        children(&session.overview(), CHAPTER_ONE),
        [ARRIVAL, THE_INN]
    );
    session.move_node(ARRIVAL, PART_TWO, Some(1)).expect("move");
    assert_eq!(children(&session.overview(), PART_TWO), [SALT, ARRIVAL]);
}

#[test]
fn a_move_that_makes_a_loop_is_an_error() {
    let (_dir, mut session) = open();
    assert!(session.move_node(PART_ONE, CHAPTER_ONE, None).is_err());
}

#[test]
fn cut_and_restore_change_the_totals_and_the_graveyard() {
    let (_dir, mut session) = open();
    let before = session.overview();
    session.cut(THE_INN).expect("cut");
    let cut = session.overview();
    assert_eq!(
        cut.totals.manuscript,
        before.totals.manuscript - node(&before, THE_INN).words
    );
    assert!(cut.graveyard.iter().any(|record| record.id == THE_INN));
    session.restore(THE_INN).expect("restore");
    let restored = session.overview();
    assert_eq!(restored.totals.manuscript, before.totals.manuscript);
    assert_eq!(children(&restored, CHAPTER_ONE), [ARRIVAL, THE_INN]);
}

#[test]
fn a_cut_scene_comes_back_with_its_words() {
    let (_dir, mut session) = open();
    let before = session.overview().totals.manuscript;
    session.restore(OLD_OPENING).expect("restore");
    assert!(session.overview().totals.manuscript > before);
}

#[test]
fn a_passage_cannot_be_restored() {
    let (_dir, mut session) = open();
    let record = session
        .overview()
        .graveyard
        .into_iter()
        .find(|record| record.id == PASSAGE)
        .expect("record");
    assert!(!record.restorable);
    assert!(session.restore(PASSAGE).is_err());
}

#[test]
fn the_newest_record_is_first_in_the_graveyard() {
    let (_dir, session) = open();
    let times: Vec<String> = session
        .overview()
        .graveyard
        .iter()
        .map(|r| r.cut_at.clone())
        .collect();
    let mut sorted = times.clone();
    sorted.sort_by(|a, b| b.cmp(a));
    assert_eq!(times, sorted);
}

#[test]
fn attributes_and_notes_survive_a_reopen() {
    let (dir, mut session) = open();
    session
        .update_attributes(
            ARRIVAL,
            AttributesInput {
                synopsis: "She comes.".to_owned(),
                label: Some("pov-jonas".to_owned()),
                status: Some("final".to_owned()),
                keywords: vec!["sea".to_owned()],
            },
        )
        .expect("update");
    session
        .set_notes(THE_INN, "Check the tide.")
        .expect("notes");
    let again = Session::open(dir.path()).expect("open again");
    let overview = again.overview();
    let arrival = node(&overview, ARRIVAL);
    assert_eq!(arrival.synopsis, "She comes.");
    assert_eq!(arrival.label.as_deref(), Some("pov-jonas"));
    assert_eq!(arrival.keywords, ["sea"]);
    assert_eq!(again.notes(THE_INN).expect("notes"), "Check the tide.\n");
    assert!(node(&overview, THE_INN).has_notes);
}

#[test]
fn targets_survive_a_reopen() {
    let (dir, mut session) = open();
    session.set_targets(Some(50_000), None).expect("targets");
    let overview = Session::open(dir.path()).expect("open again").overview();
    assert_eq!(overview.targets.words, Some(50_000));
    assert_eq!(overview.targets.session_words, None);
}

#[test]
fn define_reuses_a_name_and_makes_unique_keys() {
    let (_dir, mut session) = open();
    assert_eq!(
        session
            .define(DefinitionKind::Label, "mara")
            .expect("define"),
        "pov-mara"
    );
    let key = session
        .define(DefinitionKind::Label, "Sea voyage")
        .expect("define");
    assert_eq!(key, "sea-voyage");
    assert_eq!(
        session
            .define(DefinitionKind::Label, "SEA VOYAGE")
            .expect("define"),
        key
    );
    let other = session
        .define(
            DefinitionKind::Keyword,
            "A very long keyword name that exceeds the limit",
        )
        .expect("define");
    assert!(other.len() <= 32);
    assert_eq!(
        session
            .define(DefinitionKind::Status, "  ")
            .expect("define"),
        "value"
    );
}

#[test]
fn create_in_makes_a_project_with_one_scene() {
    let dir = tempfile::tempdir().expect("temp dir");
    let session = Session::create_in(dir.path(), "My: book?").expect("create");
    assert_eq!(session.title(), "My: book?");
    assert!(session.root().ends_with("My- book-"));
    let overview = session.overview();
    assert_eq!(overview.nodes.len(), 1);
    assert!(overview.statuses.iter().any(|status| status.key == "draft"));
    assert!(overview.problems.is_empty());
    let second = Session::create_in(dir.path(), "My: book?").expect("create again");
    assert!(second.root().ends_with("My- book- 2"));
}

#[test]
fn an_empty_title_gives_a_folder_with_a_fallback_name() {
    let dir = tempfile::tempdir().expect("temp dir");
    let session = Session::create_in(dir.path(), "   ").expect("create");
    assert!(session.root().ends_with("Untitled book"));
}
