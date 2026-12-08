//! Tests of the operations of `Project`.
//!
//! Each test changes a copy of the fixture of Appendix B. Then it opens the
//! folder again and checks that the disk holds what the model holds, with no
//! problem.

mod fixture;

use std::fs;
use std::path::Path;

use darlings_format::{
    Attributes, Error, Id, Manifest, NotesOwner, Parent, Position, Project, RecordKind, Scene,
    Section, Timestamp, validate,
};
use fixture::{
    ARRIVAL, CHAPTER_ONE, CHAPTER_THREE, CHAPTER_TWO, COAST_MAP, EPIGRAPH, LIGHTHOUSE, OLD_OPENING,
    PART_ONE, PART_TWO, PLACES, SALT, STORM, THE_CROSSING, THE_INN, UNUSED, fixture_copy, id,
    snapshot,
};
use tempfile::TempDir;

fn open() -> (TempDir, Project) {
    let dir = fixture_copy();
    let project = Project::open(dir.path()).expect("the fixture opens");
    (dir, project)
}

/// Opens the folder again. The disk must hold what the project holds.
fn reopen(project: &Project) -> Project {
    let again = Project::open(project.root()).expect("the project opens again");
    assert_eq!(again.problems(), [], "problems after the operation");
    assert_eq!(
        again.contents(),
        project.contents(),
        "the disk differs from the model"
    );
    again
}

fn at() -> Timestamp {
    Timestamp::parse("2026-12-07T10:00:00Z").expect("valid time")
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .expect("list folder")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

fn has_file_starting_with(folder: &Path, prefix: &str) -> bool {
    names(folder).iter().any(|name| name.starts_with(prefix))
}

fn children(project: &Project, parent: &Parent) -> Vec<String> {
    project
        .manifest()
        .children(parent)
        .iter()
        .map(|node| node.id.to_string())
        .collect()
}

fn folder(text: &str) -> Parent {
    Parent::Folder(id(text))
}

// ---- create

#[test]
fn create_makes_a_project_that_opens_without_problems() {
    let dir = tempfile::tempdir().expect("temp dir");
    let root = dir.path().join("book");
    let project = Project::create(&root, Manifest::new("Title")).expect("create");
    assert_eq!(project.manifest().title, "Title");
    reopen(&project);
    assert!(validate(&root).expect("validate").is_empty());
}

#[test]
fn create_in_a_project_folder_fails_and_changes_nothing() {
    let dir = fixture_copy();
    let before = snapshot(dir.path());
    let error = Project::create(dir.path(), Manifest::new("Other")).expect_err("exists");
    assert!(matches!(error, Error::ProjectExists { .. }), "{error}");
    assert_eq!(snapshot(dir.path()), before);
}

// ---- adding

#[test]
fn add_scene_writes_the_file_and_the_node() {
    let (dir, mut project) = open();
    let mut scene = Scene::new("The market");
    scene.body = "Fish and rope.\n".to_owned();
    let scene_id = scene.id.clone();
    project
        .add_scene(scene, folder(CHAPTER_TWO), &Position::First)
        .expect("add");
    assert_eq!(
        children(&project, &folder(CHAPTER_TWO))[0],
        scene_id.to_string()
    );
    assert!(has_file_starting_with(
        &dir.path().join("manuscript"),
        "the-market-"
    ));
    reopen(&project);
}

#[test]
fn add_scene_at_every_position() {
    let (_dir, mut project) = open();
    let parent = folder(CHAPTER_ONE);
    let first = project
        .add_scene(Scene::new("First"), parent.clone(), &Position::First)
        .expect("add");
    let last = project
        .add_scene(Scene::new("Last"), parent.clone(), &Position::Last)
        .expect("add");
    let middle = project
        .add_scene(
            Scene::new("Middle"),
            parent.clone(),
            &Position::After(id(ARRIVAL)),
        )
        .expect("add");
    let order = children(&project, &parent);
    assert_eq!(
        order,
        [first, id(ARRIVAL), middle, id(THE_INN), last].map(|id| id.to_string())
    );
    reopen(&project);
}

#[test]
fn add_scene_after_a_node_of_another_parent_goes_last() {
    let (_dir, mut project) = open();
    let added = project
        .add_scene(
            Scene::new("Stray"),
            folder(CHAPTER_ONE),
            &Position::After(id(SALT)),
        )
        .expect("add");
    assert_eq!(
        children(&project, &folder(CHAPTER_ONE)).last(),
        Some(&added.to_string())
    );
}

#[test]
fn add_scene_to_the_research_section_writes_into_research() {
    let (dir, mut project) = open();
    project
        .add_scene(
            Scene::new("Tides"),
            Parent::Section(Section::Research),
            &Position::Last,
        )
        .expect("add");
    assert!(has_file_starting_with(
        &dir.path().join("research"),
        "tides-"
    ));
    reopen(&project);
}

#[test]
fn add_scene_with_a_known_id_fails() {
    let (dir, mut project) = open();
    let before = snapshot(dir.path());
    let mut scene = Scene::new("Again");
    scene.id = id(ARRIVAL);
    let error = project
        .add_scene(scene, folder(CHAPTER_ONE), &Position::Last)
        .expect_err("in use");
    assert!(matches!(error, Error::AlreadyExists { .. }), "{error}");
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn add_scene_below_a_scene_fails() {
    let (_dir, mut project) = open();
    let error = project
        .add_scene(Scene::new("Below"), folder(ARRIVAL), &Position::Last)
        .expect_err("a scene is no parent");
    assert!(matches!(error, Error::NotAFolder(found) if found == id(ARRIVAL)));
}

#[test]
fn add_scene_below_an_unknown_folder_fails() {
    let (_dir, mut project) = open();
    let error = project
        .add_scene(Scene::new("Lost"), folder(UNUSED), &Position::Last)
        .expect_err("no such parent");
    assert!(matches!(error, Error::NotFound(_)));
}

#[test]
fn add_scene_with_an_empty_title_gets_the_slug_untitled() {
    let (dir, mut project) = open();
    let scene = Scene::new("");
    let scene_id = scene.id.clone();
    project
        .add_scene(scene, Parent::Section(Section::Manuscript), &Position::Last)
        .expect("add");
    assert!(
        dir.path()
            .join("manuscript")
            .join(format!("untitled-{scene_id}.md"))
            .exists()
    );
    reopen(&project);
}

#[test]
fn add_folder_in_a_folder() {
    let (_dir, mut project) = open();
    let mut attributes = Attributes::titled("Interlude");
    attributes.synopsis = "A pause.".to_owned();
    let added = project
        .add_folder(attributes, folder(PART_TWO), &Position::First)
        .expect("add folder");
    assert_eq!(children(&project, &folder(PART_TWO))[0], added.to_string());
    reopen(&project);
}

// ---- changing

#[test]
fn update_scene_changes_the_text_and_keeps_the_name() {
    let (dir, mut project) = open();
    let names_before = names(&dir.path().join("manuscript"));
    project
        .update_scene(&id(SALT), |scene| scene.body.push_str("One more line.\n"))
        .expect("update");
    assert_eq!(names(&dir.path().join("manuscript")), names_before);
    assert!(
        project.contents().scenes[&id(SALT)]
            .body
            .ends_with("One more line.\n")
    );
    reopen(&project);
}

#[test]
fn update_scene_cannot_change_the_id() {
    let (_dir, mut project) = open();
    project
        .update_scene(&id(SALT), |scene| scene.id = id(UNUSED))
        .expect("update");
    assert!(project.contents().scenes.contains_key(&id(SALT)));
    assert!(!project.contents().scenes.contains_key(&id(UNUSED)));
}

#[test]
fn update_scene_of_an_unknown_id_fails() {
    let (_dir, mut project) = open();
    let error = project
        .update_scene(&id(UNUSED), |_| ())
        .expect_err("unknown");
    assert!(matches!(error, Error::NotFound(_)));
}

#[test]
fn rename_a_scene_moves_the_file_and_updates_the_comment() {
    let (dir, mut project) = open();
    project.rename(&id(THE_INN), "The old inn").expect("rename");
    let manuscript = dir.path().join("manuscript");
    assert!(has_file_starting_with(&manuscript, "the-old-inn-"));
    assert!(!has_file_starting_with(&manuscript, "the-inn-"));
    let manifest = fs::read_to_string(dir.path().join("darlings.toml")).expect("read");
    assert!(
        manifest.contains(&format!("id = \"{THE_INN}\" # The old inn")),
        "{manifest}"
    );
    reopen(&project);
}

#[test]
fn rename_a_scene_changes_nothing_else_in_the_manifest() {
    let (dir, mut project) = open();
    let before = fs::read_to_string(dir.path().join("darlings.toml")).expect("read");
    project.rename(&id(THE_INN), "The old inn").expect("rename");
    let after = fs::read_to_string(dir.path().join("darlings.toml")).expect("read");
    assert_eq!(before.replace("# The inn", "# The old inn"), after);
}

#[test]
fn rename_a_folder_changes_the_manifest_only() {
    let (dir, mut project) = open();
    let files = names(&dir.path().join("manuscript"));
    project.rename(&id(PART_ONE), "Part 1").expect("rename");
    assert_eq!(names(&dir.path().join("manuscript")), files);
    let manifest = fs::read_to_string(dir.path().join("darlings.toml")).expect("read");
    assert!(manifest.contains("title = \"Part 1\""));
    assert!(
        manifest.contains(&format!("id = \"{PART_ONE}\" # Part 1")),
        "{manifest}"
    );
    reopen(&project);
}

#[test]
fn rename_an_attachment_renames_its_file() {
    let (dir, mut project) = open();
    project
        .rename(&id(COAST_MAP), "Map of the coast")
        .expect("rename");
    let research = dir.path().join("research");
    assert!(has_file_starting_with(&research, "map-of-the-coast-"));
    assert!(!has_file_starting_with(&research, "coast-map-"));
    reopen(&project);
}

#[test]
fn rename_an_unknown_node_fails() {
    let (_dir, mut project) = open();
    assert!(matches!(
        project.rename(&id(UNUSED), "x"),
        Err(Error::NotFound(_))
    ));
}

#[test]
fn rename_with_the_same_title_writes_nothing() {
    let (dir, mut project) = open();
    let before = snapshot(dir.path());
    project.rename(&id(THE_INN), "The inn").expect("rename");
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn update_attributes_of_a_folder() {
    let (_dir, mut project) = open();
    project
        .update_attributes(&id(PLACES), |attributes| {
            attributes.status = Some("draft".to_owned());
            attributes.target_words = Some(500);
        })
        .expect("update");
    reopen(&project);
}

#[test]
fn update_attributes_of_a_scene_goes_through_its_file() {
    let (dir, mut project) = open();
    project
        .update_attributes(&id(EPIGRAPH), |attributes| {
            attributes.label = Some("pov-jonas".to_owned())
        })
        .expect("update");
    let manifest_before_rename =
        fs::read_to_string(dir.path().join("darlings.toml")).expect("read");
    assert!(manifest_before_rename.contains("# Epigraph"));
    reopen(&project);
}

// ---- moving

#[test]
fn move_within_a_folder_changes_only_the_manifest() {
    let (dir, mut project) = open();
    let files = snapshot(&dir.path().join("manuscript"));
    project
        .move_node(&id(THE_INN), folder(CHAPTER_ONE), &Position::First)
        .expect("move");
    assert_eq!(
        children(&project, &folder(CHAPTER_ONE)),
        [THE_INN, ARRIVAL].map(str::to_owned)
    );
    assert_eq!(snapshot(&dir.path().join("manuscript")), files);
    reopen(&project);
}

#[test]
fn move_to_another_folder() {
    let (_dir, mut project) = open();
    project
        .move_node(
            &id(THE_CROSSING),
            folder(PART_TWO),
            &Position::After(id(SALT)),
        )
        .expect("move");
    assert_eq!(
        children(&project, &folder(PART_TWO)),
        [SALT, THE_CROSSING].map(str::to_owned)
    );
    assert!(children(&project, &folder(CHAPTER_TWO)).is_empty());
    reopen(&project);
}

#[test]
fn move_a_folder_with_its_children() {
    let (_dir, mut project) = open();
    project
        .move_node(&id(CHAPTER_ONE), folder(PART_TWO), &Position::Last)
        .expect("move");
    assert_eq!(
        children(&project, &folder(PART_TWO)),
        [SALT, CHAPTER_ONE].map(str::to_owned)
    );
    assert_eq!(
        children(&project, &folder(CHAPTER_ONE)),
        [ARRIVAL, THE_INN].map(str::to_owned)
    );
    reopen(&project);
}

#[test]
fn move_a_scene_to_the_research_section_moves_its_file() {
    let (dir, mut project) = open();
    project
        .move_node(
            &id(SALT),
            Parent::Section(Section::Research),
            &Position::Last,
        )
        .expect("move");
    assert!(has_file_starting_with(
        &dir.path().join("research"),
        "salt-"
    ));
    assert!(!has_file_starting_with(
        &dir.path().join("manuscript"),
        "salt-"
    ));
    reopen(&project);
}

#[test]
fn move_a_folder_to_the_other_section_moves_the_files_below_it() {
    let (dir, mut project) = open();
    project
        .move_node(
            &id(PLACES),
            Parent::Section(Section::Manuscript),
            &Position::Last,
        )
        .expect("move");
    assert!(has_file_starting_with(
        &dir.path().join("manuscript"),
        "the-salt-road-"
    ));
    assert!(!has_file_starting_with(
        &dir.path().join("research"),
        "the-salt-road-"
    ));
    assert!(has_file_starting_with(
        &dir.path().join("research"),
        "coast-map-"
    ));
    reopen(&project);
}

#[test]
fn move_a_folder_into_itself_fails() {
    let (dir, mut project) = open();
    let before = snapshot(dir.path());
    let error = project
        .move_node(&id(PART_ONE), folder(PART_ONE), &Position::Last)
        .expect_err("loop");
    assert!(matches!(error, Error::WouldMakeLoop(_)));
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn move_a_folder_into_its_own_child_fails() {
    let (dir, mut project) = open();
    let before = snapshot(dir.path());
    let error = project
        .move_node(&id(PART_ONE), folder(CHAPTER_TWO), &Position::Last)
        .expect_err("loop");
    assert!(matches!(error, Error::WouldMakeLoop(_)));
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn move_an_attachment_into_the_manuscript_fails() {
    let (dir, mut project) = open();
    let before = snapshot(dir.path());
    let error = project
        .move_node(
            &id(COAST_MAP),
            Parent::Section(Section::Manuscript),
            &Position::Last,
        )
        .expect_err("attachment");
    assert!(matches!(error, Error::FileOutsideResearch(_)));
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn move_a_folder_with_an_attachment_into_the_manuscript_fails() {
    let (dir, mut project) = open();
    project
        .move_node(&id(COAST_MAP), folder(PLACES), &Position::Last)
        .expect("move");
    let before = snapshot(dir.path());
    let error = project
        .move_node(
            &id(PLACES),
            Parent::Section(Section::Manuscript),
            &Position::Last,
        )
        .expect_err("attachment below");
    assert!(matches!(error, Error::FileOutsideResearch(found) if found == id(COAST_MAP)));
    assert_eq!(snapshot(dir.path()), before);
}

// ---- the graveyard

#[test]
fn cut_a_scene_moves_its_file_to_the_graveyard() {
    let (dir, mut project) = open();
    project.cut(&id(THE_INN), &at()).expect("cut");
    assert!(project.manifest().node(&id(THE_INN)).is_none());
    assert!(has_file_starting_with(
        &dir.path().join("graveyard"),
        "the-inn-"
    ));
    assert!(!has_file_starting_with(
        &dir.path().join("manuscript"),
        "the-inn-"
    ));
    let record = &project.contents().records[&id(THE_INN)];
    let cut = record.node_cut().expect("a node cut");
    assert_eq!(cut.from, folder(CHAPTER_ONE));
    assert_eq!(cut.after, Some(id(ARRIVAL)));
    assert_eq!(cut.section, Section::Manuscript);
    reopen(&project);
}

#[test]
fn cut_the_first_scene_has_no_after() {
    let (_dir, mut project) = open();
    project.cut(&id(ARRIVAL), &at()).expect("cut");
    let cut = project.contents().records[&id(ARRIVAL)]
        .node_cut()
        .expect("cut")
        .clone();
    assert_eq!(cut.after, None);
}

#[test]
fn cut_keeps_the_notes_of_the_node() {
    let (dir, mut project) = open();
    project.cut(&id(ARRIVAL), &at()).expect("cut");
    assert!(
        dir.path()
            .join("notes")
            .join(format!("{ARRIVAL}.md"))
            .exists()
    );
    reopen(&project);
}

#[test]
fn cut_an_attachment_keeps_its_bytes() {
    let (dir, mut project) = open();
    let bytes = project.contents().attachments[&id(COAST_MAP)].bytes.clone();
    project.cut(&id(COAST_MAP), &at()).expect("cut");
    let graveyard = dir.path().join("graveyard");
    assert!(has_file_starting_with(&graveyard, "coast-map-"));
    assert!(names(&graveyard).iter().any(|name| name.ends_with(".svg")));
    let RecordKind::File { attachment, .. } = &project.contents().records[&id(COAST_MAP)].kind
    else {
        panic!("a record of a file");
    };
    assert_eq!(attachment.bytes, bytes);
    reopen(&project);
}

#[test]
fn cut_a_folder_cuts_its_children_first() {
    let (_dir, mut project) = open();
    project.cut(&id(CHAPTER_ONE), &at()).expect("cut");
    for cut_id in [CHAPTER_ONE, ARRIVAL, THE_INN] {
        assert!(
            project.contents().records.contains_key(&id(cut_id)),
            "{cut_id}"
        );
        assert!(project.manifest().node(&id(cut_id)).is_none(), "{cut_id}");
    }
    assert_eq!(
        project.contents().records[&id(THE_INN)]
            .node_cut()
            .expect("cut")
            .from,
        folder(CHAPTER_ONE)
    );
    reopen(&project);
}

#[test]
fn cut_an_unknown_id_does_nothing() {
    let (dir, mut project) = open();
    let before = snapshot(dir.path());
    project.cut(&id(UNUSED), &at()).expect("no-op");
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn cut_twice_does_nothing_the_second_time() {
    let (dir, mut project) = open();
    project.cut(&id(THE_INN), &at()).expect("cut");
    let before = snapshot(dir.path());
    project.cut(&id(THE_INN), &at()).expect("no-op");
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn restore_a_scene_to_its_place() {
    let (dir, mut project) = open();
    let text = project.contents().scenes[&id(THE_INN)].clone();
    project.cut(&id(THE_INN), &at()).expect("cut");
    project.restore(&id(THE_INN)).expect("restore");
    assert_eq!(
        children(&project, &folder(CHAPTER_ONE)),
        [ARRIVAL, THE_INN].map(str::to_owned)
    );
    assert_eq!(project.contents().scenes[&id(THE_INN)], text);
    assert!(has_file_starting_with(
        &dir.path().join("manuscript"),
        "the-inn-"
    ));
    reopen(&project);
}

#[test]
fn cut_then_restore_gives_back_every_byte() {
    let (dir, mut project) = open();
    let before = snapshot(dir.path());
    project.cut(&id(THE_INN), &at()).expect("cut");
    project.restore(&id(THE_INN)).expect("restore");
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn restore_the_first_scene_of_a_folder() {
    let (_dir, mut project) = open();
    project.cut(&id(ARRIVAL), &at()).expect("cut");
    project.restore(&id(ARRIVAL)).expect("restore");
    assert_eq!(
        children(&project, &folder(CHAPTER_ONE)),
        [ARRIVAL, THE_INN].map(str::to_owned)
    );
}

#[test]
fn restore_an_attachment() {
    let (dir, mut project) = open();
    let before = snapshot(dir.path());
    project.cut(&id(COAST_MAP), &at()).expect("cut");
    project.restore(&id(COAST_MAP)).expect("restore");
    assert_eq!(snapshot(dir.path()), before);
    reopen(&project);
}

#[test]
fn restore_a_folder_and_then_its_children() {
    let (_dir, mut project) = open();
    project.cut(&id(CHAPTER_ONE), &at()).expect("cut");
    project.restore(&id(CHAPTER_ONE)).expect("restore folder");
    project.restore(&id(ARRIVAL)).expect("restore first scene");
    project.restore(&id(THE_INN)).expect("restore second scene");
    assert_eq!(
        children(&project, &folder(CHAPTER_ONE)),
        [ARRIVAL, THE_INN].map(str::to_owned)
    );
    assert_eq!(
        children(&project, &folder(PART_ONE)),
        [CHAPTER_ONE, CHAPTER_TWO].map(str::to_owned)
    );
    reopen(&project);
}

#[test]
fn restore_after_the_original_parent_moved() {
    let (_dir, mut project) = open();
    project.cut(&id(THE_INN), &at()).expect("cut");
    project
        .move_node(&id(CHAPTER_ONE), folder(PART_TWO), &Position::Last)
        .expect("move parent");
    project.restore(&id(THE_INN)).expect("restore");
    assert_eq!(
        project.manifest().node(&id(THE_INN)).expect("node").parent,
        folder(CHAPTER_ONE),
        "the scene follows the folder, which is found by its ID"
    );
    assert_eq!(
        children(&project, &folder(CHAPTER_ONE)),
        [ARRIVAL, THE_INN].map(str::to_owned)
    );
    reopen(&project);
}

#[test]
fn restore_when_the_original_parent_is_gone_goes_to_the_top_of_the_section() {
    let (dir, mut project) = open();
    project
        .cut(&id(CHAPTER_ONE), &at())
        .expect("cut the folder and its scenes");
    let record = fixture::file_starting_with(&dir.path().join("graveyard"), "chapter-1-");
    fs::remove_file(record).expect("remove the record of the folder");
    fs::remove_file(dir.path().join("notes").join(format!("{CHAPTER_ONE}.md")))
        .expect("remove the notes of the folder");
    let mut project = Project::open(dir.path()).expect("open again");
    project.restore(&id(THE_INN)).expect("restore");
    assert_eq!(
        project.manifest().node(&id(THE_INN)).expect("node").parent,
        Parent::Section(Section::Manuscript)
    );
    reopen(&project);
}

#[test]
fn restore_a_scene_whose_parent_is_a_cut_folder() {
    let (dir, mut project) = open();
    project.restore(&id(LIGHTHOUSE)).expect("restore");
    let node = project
        .manifest()
        .node(&id(CHAPTER_THREE))
        .expect("the folder is back");
    assert_eq!(node.parent, folder(PART_ONE));
    assert_eq!(
        project
            .manifest()
            .node(&id(LIGHTHOUSE))
            .expect("scene")
            .parent,
        folder(CHAPTER_THREE)
    );
    assert_eq!(
        children(&project, &folder(PART_ONE)),
        [CHAPTER_ONE, CHAPTER_TWO, CHAPTER_THREE].map(str::to_owned),
        "the folder goes after its old sibling"
    );
    assert!(has_file_starting_with(
        &dir.path().join("manuscript"),
        "the-lighthouse-"
    ));
    assert!(!has_file_starting_with(
        &dir.path().join("graveyard"),
        "chapter-3-"
    ));
    reopen(&project);
}

#[test]
fn restore_a_record_that_is_not_there_fails() {
    let (_dir, mut project) = open();
    assert!(matches!(
        project.restore(&id(UNUSED)),
        Err(Error::NotFound(_))
    ));
}

#[test]
fn restore_a_passage_fails() {
    let (dir, mut project) = open();
    let before = snapshot(dir.path());
    assert!(matches!(
        project.restore(&id(STORM)),
        Err(Error::NotRestorable(_))
    ));
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn restore_a_scene_that_was_cut_from_the_research_section() {
    let (_dir, mut project) = open();
    project.cut(&id(SALT), &at()).expect("cut");
    project.restore(&id(SALT)).expect("restore");
    assert_eq!(
        project.manifest().section_of(&id(SALT)),
        Some(Section::Manuscript)
    );
    reopen(&project);
}

#[test]
fn restore_the_old_opening_from_the_fixture() {
    let (_dir, mut project) = open();
    project.restore(&id(OLD_OPENING)).expect("restore");
    assert_eq!(
        project
            .manifest()
            .node(&id(OLD_OPENING))
            .expect("node")
            .parent,
        folder(CHAPTER_ONE)
    );
    assert!(!project.contents().records.contains_key(&id(OLD_OPENING)));
    reopen(&project);
}

// ---- notes

#[test]
fn set_notes_of_a_node() {
    let (dir, mut project) = open();
    project
        .set_notes(&NotesOwner::Node(id(THE_INN)), "Check the dates.")
        .expect("set");
    let text =
        fs::read_to_string(dir.path().join("notes").join(format!("{THE_INN}.md"))).expect("read");
    assert_eq!(text, "Check the dates.\n");
    reopen(&project);
}

#[test]
fn set_notes_replaces_the_old_notes() {
    let (dir, mut project) = open();
    project
        .set_notes(&NotesOwner::Node(id(ARRIVAL)), "New.\n")
        .expect("set");
    let text =
        fs::read_to_string(dir.path().join("notes").join(format!("{ARRIVAL}.md"))).expect("read");
    assert_eq!(text, "New.\n");
    reopen(&project);
}

#[test]
fn set_notes_of_the_project() {
    let (dir, mut project) = open();
    project
        .set_notes(&NotesOwner::Project, "A plan.\n")
        .expect("set");
    assert_eq!(
        fs::read_to_string(dir.path().join("notes/project.md")).expect("read"),
        "A plan.\n"
    );
    reopen(&project);
}

#[test]
fn set_notes_of_a_record() {
    let (_dir, mut project) = open();
    project
        .set_notes(&NotesOwner::Node(id(OLD_OPENING)), "Why I cut it.\n")
        .expect("set");
    reopen(&project);
}

#[test]
fn set_notes_of_an_unknown_node_fails() {
    let (_dir, mut project) = open();
    let error = project
        .set_notes(&NotesOwner::Node(id(UNUSED)), "x")
        .expect_err("unknown");
    assert!(matches!(error, Error::NotFound(_)));
}

#[test]
fn empty_notes_remove_the_file() {
    let (dir, mut project) = open();
    project
        .set_notes(&NotesOwner::Node(id(ARRIVAL)), "")
        .expect("set");
    assert!(
        !dir.path()
            .join("notes")
            .join(format!("{ARRIVAL}.md"))
            .exists()
    );
    assert!(!project.contents().notes.contains_key(&id(ARRIVAL)));
    reopen(&project);
}

#[test]
fn remove_notes_of_the_project() {
    let (dir, mut project) = open();
    project.remove_notes(&NotesOwner::Project).expect("remove");
    assert!(!dir.path().join("notes/project.md").exists());
    assert_eq!(project.contents().project_notes, None);
    reopen(&project);
}

#[test]
fn remove_notes_that_do_not_exist_does_nothing() {
    let (dir, mut project) = open();
    let before = snapshot(dir.path());
    project
        .remove_notes(&NotesOwner::Node(id(THE_INN)))
        .expect("no-op");
    assert_eq!(snapshot(dir.path()), before);
}

// ---- another device

#[test]
fn a_scene_that_changed_on_disk_is_not_overwritten() {
    let (dir, mut project) = open();
    let path = fixture::file_starting_with(&dir.path().join("manuscript"), "salt-");
    fixture::append(&path, "Typed on another device.\n");
    let before = snapshot(dir.path());
    let error = project
        .update_scene(&id(SALT), |scene| scene.body.push_str("Typed here.\n"))
        .expect_err("changed");
    assert!(matches!(error, Error::ChangedOnDisk { .. }), "{error}");
    assert_eq!(
        snapshot(dir.path()),
        before,
        "the file of the other device stays"
    );
}

#[test]
fn a_manifest_that_changed_on_disk_is_not_overwritten() {
    let (dir, mut project) = open();
    fixture::append(&dir.path().join("darlings.toml"), "\n# edited elsewhere\n");
    let before = snapshot(dir.path());
    let error = project
        .move_node(&id(THE_INN), folder(CHAPTER_ONE), &Position::First)
        .expect_err("changed");
    assert!(matches!(error, Error::ChangedOnDisk { .. }), "{error}");
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn a_new_file_does_not_replace_a_file_of_another_device() {
    let (dir, mut project) = open();
    let scene = Scene::new("Clash");
    let name = format!("clash-{}.md", scene.id);
    fs::write(dir.path().join("manuscript").join(&name), "other\n").expect("write");
    let error = project
        .add_scene(scene, folder(CHAPTER_ONE), &Position::Last)
        .expect_err("exists");
    assert!(
        matches!(
            error,
            Error::AlreadyExists { .. } | Error::ChangedOnDisk { .. }
        ),
        "{error}"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("manuscript").join(name)).expect("read"),
        "other\n"
    );
}

#[test]
fn no_operation_leaves_a_temporary_file() {
    let (dir, mut project) = open();
    project.rename(&id(THE_INN), "The old inn").expect("rename");
    project.cut(&id(ARRIVAL), &at()).expect("cut");
    project.restore(&id(ARRIVAL)).expect("restore");
    project.set_notes(&NotesOwner::Project, "x").expect("notes");
    let leftovers: Vec<_> = snapshot(dir.path())
        .into_keys()
        .filter(|path| path.to_string_lossy().contains(".darlings-tmp-"))
        .collect();
    assert_eq!(leftovers, Vec::<std::path::PathBuf>::new());
}

#[test]
fn ids_stay_the_same_through_all_operations() {
    let (_dir, mut project) = open();
    let project_id: Id = project.manifest().id.clone();
    project.rename(&id(THE_INN), "Renamed").expect("rename");
    project.cut(&id(THE_INN), &at()).expect("cut");
    project.restore(&id(THE_INN)).expect("restore");
    assert_eq!(project.manifest().id, project_id);
    assert!(project.manifest().node(&id(THE_INN)).is_some());
}

// ---- settings

#[test]
fn update_settings_changes_the_targets_and_keeps_the_binder() {
    let (_dir, mut project) = open();
    let binder = project.manifest().binder.clone();
    project
        .update_settings(|manifest| {
            manifest.targets.words = Some(120_000);
            manifest.id = id(UNUSED);
            manifest.binder.clear();
        })
        .expect("update");
    assert_eq!(project.manifest().targets.words, Some(120_000));
    assert_eq!(project.manifest().binder, binder);
    assert_ne!(project.manifest().id, id(UNUSED));
    reopen(&project);
}
