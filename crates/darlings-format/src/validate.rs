//! Checks of the model that need no file names (spec sections 3, 4 and 15).

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{
    Attributes, NodeContent, NodeKind, Parent, ProjectContents, RecordKind, Section,
};
use crate::problem::{Code, Problem};
use crate::types::{Id, find_ulids};

/// Finds the problems that follow from the content of the model alone.
pub(crate) fn validate_contents(contents: &ProjectContents) -> Vec<Problem> {
    let mut problems = Vec::new();
    check_binder(contents, &mut problems);
    check_definitions(contents, &mut problems);
    check_keys(contents, &mut problems);
    check_notes(contents, &mut problems);
    check_links(contents, &mut problems);
    problems
}

fn manifest_problem(code: Code, message: impl Into<String>, id: &Id) -> Problem {
    Problem::new(code, message)
        .at(crate::manifest::MANIFEST_NAME)
        .about(id)
}

fn check_binder(contents: &ProjectContents, problems: &mut Vec<Problem>) {
    let manifest = &contents.manifest;
    let mut seen = BTreeSet::new();
    for node in &manifest.binder {
        if !seen.insert(node.id.clone()) {
            problems.push(manifest_problem(
                Code::BinderDuplicateId,
                "two nodes of the binder have this ID",
                &node.id,
            ));
        }
    }
    let by_id: BTreeMap<&Id, &crate::model::Node> = manifest
        .binder
        .iter()
        .map(|node| (&node.id, node))
        .collect();
    for node in &manifest.binder {
        if let Parent::Folder(parent) = &node.parent {
            match by_id.get(parent) {
                None => problems.push(manifest_problem(
                    Code::BinderDanglingParent,
                    format!("the parent {parent} is not in the binder"),
                    &node.id,
                )),
                Some(found) if found.kind() != NodeKind::Folder => problems.push(manifest_problem(
                    Code::BinderParentNotFolder,
                    format!("the parent {parent} is not a folder"),
                    &node.id,
                )),
                Some(_) => {}
            }
        }
        if node.kind() == NodeKind::File
            && manifest.section_of(&node.id) == Some(Section::Manuscript)
        {
            problems.push(manifest_problem(
                Code::BinderFileOutsideResearch,
                "an attachment must be in the research section",
                &node.id,
            ));
        }
    }
    report_loops(&by_id, problems);
}

/// Reports each loop of parents once, at its smallest ID.
fn report_loops(by_id: &BTreeMap<&Id, &crate::model::Node>, problems: &mut Vec<Problem>) {
    let mut reported = BTreeSet::new();
    for start in by_id.keys() {
        let mut path: Vec<&Id> = Vec::new();
        let mut current = *start;
        loop {
            if let Some(index) = path.iter().position(|id| *id == current) {
                let cycle = &path[index..];
                if let Some(smallest) = cycle.iter().min().copied()
                    && reported.insert(smallest.clone())
                {
                    problems.push(manifest_problem(
                        Code::BinderLoop,
                        "the parents of some nodes make a loop",
                        smallest,
                    ));
                }
                break;
            }
            path.push(current);
            match by_id.get(current).map(|node| &node.parent) {
                Some(Parent::Folder(parent)) if by_id.contains_key(parent) => current = parent,
                _ => break,
            }
        }
    }
}

fn check_definitions(contents: &ProjectContents, problems: &mut Vec<Problem>) {
    let manifest = &contents.manifest;
    for (name, definitions) in [
        ("labels", &manifest.labels),
        ("statuses", &manifest.statuses),
        ("keywords", &manifest.keywords),
    ] {
        let mut seen = BTreeSet::new();
        for definition in definitions {
            if !seen.insert(definition.key.as_str()) {
                problems.push(
                    Problem::new(
                        Code::DefinitionDuplicateKey,
                        format!("two entries of `{name}` have the key `{}`", definition.key),
                    )
                    .at(crate::manifest::MANIFEST_NAME),
                );
            }
        }
    }
}

fn check_keys(contents: &ProjectContents, problems: &mut Vec<Problem>) {
    let manifest = &contents.manifest;
    let defined = |list: &[crate::model::Definition], key: &str| list.iter().any(|d| d.key == key);
    let mut check = |id: &Id, attributes: &Attributes| {
        let mut missing = |kind: &str, key: &str| {
            problems.push(
                Problem::new(
                    Code::KeyUndefined,
                    format!("the {kind} `{key}` is not defined in the manifest"),
                )
                .about(id),
            );
        };
        if let Some(label) = &attributes.label
            && !defined(&manifest.labels, label)
        {
            missing("label", label);
        }
        if let Some(status) = &attributes.status
            && !defined(&manifest.statuses, status)
        {
            missing("status", status);
        }
        for keyword in &attributes.keywords {
            if !defined(&manifest.keywords, keyword) {
                missing("keyword", keyword);
            }
        }
    };
    for scene in contents.scenes.values() {
        check(&scene.id, &scene.attributes);
    }
    for node in &manifest.binder {
        if let NodeContent::Folder(attributes) | NodeContent::File(attributes) = &node.content {
            check(&node.id, attributes);
        }
    }
}

fn check_notes(contents: &ProjectContents, problems: &mut Vec<Problem>) {
    for id in contents.notes.keys() {
        if contents.manifest.node(id).is_none() && !contents.records.contains_key(id) {
            problems.push(
                Problem::new(
                    Code::NotesOrphan,
                    "this notes file has no node in the binder and no record in the graveyard",
                )
                .at(format!("notes/{id}.md"))
                .about(id),
            );
        }
    }
}

/// Finds `darlings:<ULID>` links in a text.
fn link_targets(text: &str) -> Vec<Id> {
    let mut targets = Vec::new();
    let mut rest = text;
    while let Some(index) = rest.find("darlings:") {
        rest = &rest[index + "darlings:".len()..];
        if let Some(head) = rest.get(..26) {
            targets.extend(find_ulids(head));
        }
    }
    targets
}

fn check_links(contents: &ProjectContents, problems: &mut Vec<Problem>) {
    let exists =
        |id: &Id| contents.manifest.node(id).is_some() || contents.records.contains_key(id);
    let mut check = |source: &Id, text: &str| {
        for target in link_targets(text) {
            if !exists(&target) {
                problems.push(
                    Problem::new(
                        Code::LinkBroken,
                        format!("the link points to {target}, which is not in the project"),
                    )
                    .about(source),
                );
            }
        }
    };
    for scene in contents.scenes.values() {
        check(&scene.id, &scene.body);
    }
    for record in contents.records.values() {
        match &record.kind {
            RecordKind::Scene { body, .. } => check(&record.id, body),
            RecordKind::Passage { text, .. } => check(&record.id, text),
            RecordKind::Folder { .. } | RecordKind::File { .. } => {}
        }
    }
    for (id, text) in &contents.notes {
        check(id, text);
    }
    if let Some(text) = &contents.project_notes {
        check(&contents.manifest.id, text);
    }
}
