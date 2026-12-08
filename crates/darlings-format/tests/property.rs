//! Property test: any valid project survives a write and a read.

mod fixture;

use std::collections::BTreeSet;

use darlings_format::{
    Attachment, Attributes, Date, Definition, Id, Manifest, Node, NodeContent, NodeCut, Parent,
    PassageCut, Project, ProjectContents, Record, RecordKind, Scene, Section, Targets, Timestamp,
    Value, write,
};
use fixture::snapshot;
use proptest::collection::{btree_set, vec};
use proptest::prelude::*;

const LABELS: [&str; 2] = ["pov-a", "pov-b"];
const STATUSES: [&str; 2] = ["draft", "final"];
const KEYWORDS: [&str; 2] = ["sea", "salt"];
const EXTENSIONS: [&str; 4] = ["pdf", "png", "svg", "txt"];

/// Printable text with quotes, backslashes, indicators of TOML and YAML, and
/// characters outside ASCII.
fn text() -> impl Strategy<Value = String> {
    "[ -~éü日本😀]{0,24}"
}

fn word() -> impl Strategy<Value = String> {
    "[A-Za-z0-9é日][ -~éü日本😀]{0,20}"
}

/// A line of Markdown that holds no link, no CriticMarkup and no attribute.
fn body() -> impl Strategy<Value = String> {
    vec("[A-Za-z0-9 .,;:!?'\"*_#-]{0,40}", 0..6).prop_map(|lines| {
        if lines.is_empty() {
            String::new()
        } else {
            format!("{}\n", lines.join("\n"))
        }
    })
}

fn notes_text() -> impl Strategy<Value = String> {
    vec("[A-Za-z0-9 .,]{1,30}", 1..4).prop_map(|lines| format!("{}\n", lines.join("\n")))
}

fn key() -> impl Strategy<Value = String> {
    "x_[a-z]{1,5}"
}

fn scalar(with_null: bool) -> BoxedStrategy<Value> {
    let base = prop_oneof![
        text().prop_map(Value::Text),
        any::<i64>().prop_map(Value::Int),
        any::<bool>().prop_map(Value::Bool),
    ];
    if with_null {
        prop_oneof![base, Just(Value::Null)].boxed()
    } else {
        base.boxed()
    }
}

fn value(with_null: bool) -> BoxedStrategy<Value> {
    scalar(with_null)
        .prop_recursive(2, 8, 3, move |inner| {
            prop_oneof![
                vec(inner.clone(), 0..3).prop_map(Value::List),
                vec(("[a-z]{1,4}", inner), 0..3).prop_map(|pairs| {
                    let mut seen = BTreeSet::new();
                    Value::Map(
                        pairs
                            .into_iter()
                            .filter(|(key, _)| seen.insert(key.clone()))
                            .collect(),
                    )
                }),
            ]
        })
        .boxed()
}

fn unknown(with_null: bool) -> impl Strategy<Value = Vec<(String, Value)>> {
    vec((key(), value(with_null)), 0..3).prop_map(distinct_keys)
}

fn custom() -> impl Strategy<Value = Vec<(String, Value)>> {
    vec(("[a-z][a-z0-9_]{0,8}", scalar(false)), 0..3).prop_map(distinct_keys)
}

fn distinct_keys(pairs: Vec<(String, Value)>) -> Vec<(String, Value)> {
    let mut seen = BTreeSet::new();
    pairs
        .into_iter()
        .filter(|(key, _)| seen.insert(key.clone()))
        .collect()
}

fn timestamp() -> impl Strategy<Value = Timestamp> {
    (0_u64..4_000_000_000).prop_map(Timestamp::from_unix_seconds)
}

fn date() -> impl Strategy<Value = Date> {
    (2000_u32..2100, 1_u32..=12, 1_u32..=28).prop_map(|(year, month, day)| {
        Date::parse(&format!("{year}-{month:02}-{day:02}")).expect("valid date")
    })
}

fn attributes(title: BoxedStrategy<String>) -> impl Strategy<Value = Attributes> {
    (
        title,
        text(),
        proptest::option::of(0..LABELS.len()),
        proptest::option::of(0..STATUSES.len()),
        vec(any::<bool>(), KEYWORDS.len()),
        any::<bool>(),
        proptest::option::of(0_u64..1_000_000),
    )
        .prop_map(
            |(title, synopsis, label, status, keywords, include, target_words)| Attributes {
                title,
                synopsis,
                label: label.map(|index| LABELS[index].to_owned()),
                status: status.map(|index| STATUSES[index].to_owned()),
                keywords: KEYWORDS
                    .iter()
                    .zip(keywords)
                    .filter(|(_, wanted)| *wanted)
                    .map(|(key, _)| (*key).to_owned())
                    .collect(),
                include,
                target_words,
            },
        )
}

fn scene_attributes() -> impl Strategy<Value = Attributes> {
    attributes(prop_oneof![Just(String::new()), word()].boxed())
}

fn node_attributes() -> impl Strategy<Value = Attributes> {
    attributes(word().boxed())
}

fn attachment() -> impl Strategy<Value = Attachment> {
    (0..EXTENSIONS.len(), vec(any::<u8>(), 0..48)).prop_map(|(extension, bytes)| Attachment {
        extension: EXTENSIONS[extension].to_owned(),
        bytes,
    })
}

#[derive(Clone, Debug)]
struct NodeSpec {
    kind: u8,
    parent_pick: usize,
    attributes: Attributes,
    attachment: Attachment,
    created: Option<Timestamp>,
    custom: Vec<(String, Value)>,
    unknown: Vec<(String, Value)>,
    manifest_unknown: Vec<(String, Value)>,
    body: String,
}

fn node_spec() -> impl Strategy<Value = NodeSpec> {
    (
        0_u8..3,
        any::<usize>(),
        prop_oneof![scene_attributes(), node_attributes()],
        attachment(),
        proptest::option::of(timestamp()),
        custom(),
        unknown(true),
        unknown(false),
        body(),
    )
        .prop_map(
            |(
                kind,
                parent_pick,
                attributes,
                attachment,
                created,
                custom,
                unknown,
                manifest_unknown,
                body,
            )| {
                NodeSpec {
                    kind,
                    parent_pick,
                    attributes,
                    attachment,
                    created,
                    custom,
                    unknown,
                    manifest_unknown,
                    body,
                }
            },
        )
}

#[derive(Clone, Debug)]
struct RecordSpec {
    kind: u8,
    section: bool,
    after: Option<usize>,
    at: Timestamp,
    attributes: Attributes,
    attachment: Attachment,
    created: Option<Timestamp>,
    custom: Vec<(String, Value)>,
    unknown: Vec<(String, Value)>,
    body: String,
}

fn record_spec() -> impl Strategy<Value = RecordSpec> {
    (
        0_u8..4,
        any::<bool>(),
        proptest::option::of(any::<usize>()),
        timestamp(),
        node_attributes(),
        attachment(),
        proptest::option::of(timestamp()),
        custom(),
        unknown(true),
        body(),
    )
        .prop_map(
            |(kind, section, after, at, attributes, attachment, created, custom, unknown, body)| {
                RecordSpec {
                    kind,
                    section,
                    after,
                    at,
                    attributes,
                    attachment,
                    created,
                    custom,
                    unknown,
                    body,
                }
            },
        )
}

#[derive(Clone, Debug)]
struct ManifestSpec {
    title: String,
    subtitle: String,
    authors: Vec<String>,
    language: &'static str,
    created: Option<Timestamp>,
    targets: (Option<u64>, Option<u64>, Option<Date>),
    targets_unknown: Vec<(String, Value)>,
    unknown: Vec<(String, Value)>,
    label_unknown: Vec<(String, Value)>,
    colors: bool,
}

fn manifest_spec() -> impl Strategy<Value = ManifestSpec> {
    (
        word(),
        text(),
        vec(word(), 0..3),
        prop_oneof![Just("en"), Just("en-GB"), Just("de")],
        proptest::option::of(timestamp()),
        (
            proptest::option::of(0_u64..1_000_000),
            proptest::option::of(0_u64..10_000),
            proptest::option::of(date()),
        ),
        unknown(false),
        unknown(false),
        unknown(false),
        any::<bool>(),
    )
        .prop_map(
            |(
                title,
                subtitle,
                authors,
                language,
                created,
                targets,
                targets_unknown,
                unknown,
                label_unknown,
                colors,
            )| ManifestSpec {
                title,
                subtitle,
                authors,
                language,
                created,
                targets,
                targets_unknown,
                unknown,
                label_unknown,
                colors,
            },
        )
}

#[derive(Clone, Debug)]
struct Spec {
    ids: Vec<u128>,
    manifest: ManifestSpec,
    nodes: Vec<NodeSpec>,
    records: Vec<RecordSpec>,
    notes: Vec<Option<String>>,
    project_notes: Option<String>,
}

fn spec() -> impl Strategy<Value = Spec> {
    (
        btree_set(any::<u128>(), 64..=64),
        manifest_spec(),
        vec(node_spec(), 0..12),
        vec(record_spec(), 0..4),
        vec(proptest::option::of(notes_text()), 16),
        proptest::option::of(notes_text()),
    )
        .prop_map(
            |(ids, manifest, nodes, records, notes, project_notes)| Spec {
                ids: ids.into_iter().collect(),
                manifest,
                nodes,
                records,
                notes,
                project_notes,
            },
        )
}

fn id_of(number: u128) -> Id {
    Id::parse(&ulid::Ulid::from(number).to_string()).expect("a ULID is an ID")
}

fn definitions(keys: &[&str], colors: bool, unknown: &[(String, Value)]) -> Vec<Definition> {
    keys.iter()
        .enumerate()
        .map(|(index, key)| Definition {
            key: (*key).to_owned(),
            name: format!("Name of {key}"),
            color: (colors && index == 0).then(|| "#12abef".to_owned()),
            unknown: if index == 0 {
                unknown.to_vec()
            } else {
                Vec::new()
            },
        })
        .collect()
}

/// Builds a project that follows every rule of the specification.
fn build(spec: &Spec) -> ProjectContents {
    let mut ids = spec.ids.iter().copied().map(id_of);
    let mut next = || ids.next().expect("the pool has enough IDs");
    let manifest_spec = &spec.manifest;
    let mut manifest = Manifest::new(manifest_spec.title.clone());
    manifest.id = next();
    manifest.subtitle = manifest_spec.subtitle.clone();
    manifest.authors = manifest_spec.authors.clone();
    manifest.language = manifest_spec.language.to_owned();
    manifest.created = manifest_spec.created.clone();
    manifest.targets = Targets {
        words: manifest_spec.targets.0,
        session_words: manifest_spec.targets.1,
        deadline: manifest_spec.targets.2.clone(),
        unknown: manifest_spec.targets_unknown.clone(),
    };
    manifest.unknown = manifest_spec.unknown.clone();
    manifest.labels = definitions(&LABELS, manifest_spec.colors, &manifest_spec.label_unknown);
    manifest.statuses = definitions(&STATUSES, false, &[]);
    manifest.keywords = definitions(&KEYWORDS, manifest_spec.colors, &[]);
    let mut contents = ProjectContents::new(manifest);

    let mut folders: Vec<(Id, Section)> = Vec::new();
    for node in &spec.nodes {
        let id = next();
        let kind = node.kind;
        let research_only = kind == 2;
        let mut choices: Vec<Parent> = vec![Parent::Section(Section::Research)];
        if !research_only {
            choices.push(Parent::Section(Section::Manuscript));
        }
        choices.extend(
            folders
                .iter()
                .filter(|(_, section)| !research_only || *section == Section::Research)
                .map(|(folder, _)| Parent::Folder(folder.clone())),
        );
        let parent = choices[node.parent_pick % choices.len()].clone();
        let section = match &parent {
            Parent::Section(section) => *section,
            Parent::Folder(folder) => folders
                .iter()
                .find(|(id, _)| id == folder)
                .map(|(_, section)| *section)
                .expect("a folder"),
        };
        let content = match kind {
            0 => {
                folders.push((id.clone(), section));
                NodeContent::Folder(titled(node))
            }
            1 => {
                contents.scenes.insert(
                    id.clone(),
                    Scene {
                        id: id.clone(),
                        attributes: node.attributes.clone(),
                        created: node.created.clone(),
                        custom: node.custom.clone(),
                        unknown: node.unknown.clone(),
                        body: node.body.clone(),
                    },
                );
                NodeContent::Scene
            }
            _ => {
                contents
                    .attachments
                    .insert(id.clone(), node.attachment.clone());
                NodeContent::File(titled(node))
            }
        };
        let node_unknown = if kind == 1 {
            Vec::new()
        } else {
            node.manifest_unknown.clone()
        };
        contents.manifest.binder.push(Node {
            id,
            parent,
            content,
            unknown: node_unknown,
        });
    }

    for record in &spec.records {
        let id = next();
        let section = if record.kind == 3 || record.section {
            Section::Research
        } else {
            Section::Manuscript
        };
        let cut = NodeCut {
            at: record.at.clone(),
            section,
            from: Parent::Section(section),
            after: record
                .after
                .map(|pick| id_of(spec.ids[pick % spec.ids.len()])),
        };
        let (attributes, unknown, kind) = match record.kind {
            0 => (
                record.attributes.clone(),
                record.unknown.clone(),
                RecordKind::Scene {
                    created: record.created.clone(),
                    custom: record.custom.clone(),
                    body: record.body.clone(),
                    cut,
                },
            ),
            1 => (
                record.attributes.clone(),
                record.unknown.clone(),
                RecordKind::Folder { cut },
            ),
            2 => (
                Attributes::titled(record.attributes.title.clone()),
                Vec::new(),
                RecordKind::Passage {
                    text: record.body.clone(),
                    cut: PassageCut {
                        at: record.at.clone(),
                        scene: id_of(spec.ids[0]),
                        before_text: record.created.as_ref().map(|_| "before".to_owned()),
                        after_text: None,
                    },
                },
            ),
            _ => (
                record.attributes.clone(),
                record.unknown.clone(),
                RecordKind::File {
                    attachment: record.attachment.clone(),
                    cut,
                },
            ),
        };
        contents.records.insert(
            id.clone(),
            Record {
                id,
                attributes,
                unknown,
                kind,
            },
        );
    }

    let owners: Vec<Id> = contents
        .manifest
        .binder
        .iter()
        .map(|node| node.id.clone())
        .chain(contents.records.keys().cloned())
        .collect();
    for (owner, notes) in owners.into_iter().zip(&spec.notes) {
        if let Some(notes) = notes {
            contents.notes.insert(owner, notes.clone());
        }
    }
    contents.project_notes = spec.project_notes.clone();
    contents
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 96, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn writing_then_reading_returns_an_equal_project(spec in spec()) {
        let contents = build(&spec);
        let first = tempfile::tempdir().expect("temp dir");
        write(first.path(), &contents).expect("write");

        let project = Project::open(first.path()).expect("open");
        prop_assert_eq!(project.problems(), &[][..]);
        let read = project.contents();
        prop_assert_eq!(&read.manifest, &contents.manifest);
        prop_assert_eq!(&read.scenes, &contents.scenes);
        prop_assert_eq!(&read.attachments, &contents.attachments);
        prop_assert_eq!(&read.records, &contents.records);
        prop_assert_eq!(&read.notes, &contents.notes);
        prop_assert_eq!(&read.project_notes, &contents.project_notes);

        let second = tempfile::tempdir().expect("temp dir");
        write(second.path(), project.contents()).expect("write again");
        prop_assert_eq!(snapshot(first.path()), snapshot(second.path()));
    }
}

/// The attributes of a folder or an attachment. Their title is never empty.
fn titled(node: &NodeSpec) -> Attributes {
    let mut attributes = node.attributes.clone();
    if attributes.title.is_empty() {
        attributes.title = "Untitled".to_owned();
    }
    attributes
}
