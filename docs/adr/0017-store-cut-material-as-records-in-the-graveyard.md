# 17. Store cut material as records in the graveyard

- Status: proposed
- Date: 2026-12-07

## Context

The product promise is that a writer can cut without fear. A cut scene must be easy to find and must go back to its place. A cut folder has no file. A cut passage is only part of a scene.

## Decision

Keep each cut node and each cut passage as a record: a Markdown file in `graveyard/`. A cut scene keeps its ID and its front matter, and gets a `cut` table with the parent, the sibling before it and the time. A cut folder is a record without text. A cut passage is a record with new ID and the context around the cut. Section 10 defines the rules.

## Alternatives

- Keep cut nodes in the manifest with a flag. The files stay in the section folder. A person cannot see which files are cut, and the manifest grows with each cut.
- Rely on the history only. A writer cannot browse the history as a list of scenes, and a deleted history loses the cut material.

## Consequences

A cut changes up to three files. The format defines the state after an operation that stops early, and a consumer handles it. A folder record holds only the metadata of the folder, and the rest is in the history.
