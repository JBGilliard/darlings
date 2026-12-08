# 16. Store notes in a notes folder

- Status: accepted
- Date: 2026-12-07

## Context

A writer attaches long working notes to scenes and folders. Notes change at different times from the text, often on another device. A rename or a move of a scene must not cause extra work. A cut scene must find its notes again when it is restored.

## Decision

Store the notes of a node in `notes/<ULID>.md`. The file has no front matter and has the ID of the node as its name. Any binder node can have notes, including a folder. The notes of the project belong to no node, and they are in `notes/project.md`. Section 7.2 gives the details.

## Alternatives

- Store the notes in the front matter of the scene. This is one file. A long YAML string is hard to edit. An edit to the notes conflicts with an edit to the text.
- Store the notes in a sidecar file next to the scene. A rename and a cut must move two files, and the pair is not atomic.

## Consequences

A person must find a notes file by the ID. Orphan notes can exist and a validator reports them.
