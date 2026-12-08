# 13. Use a flat folder for each binder section

- Status: accepted
- Date: 2026-12-07

## Context

The binder is a tree. A writer moves chapters often. A sync service copies the project folder, and two devices can change it at the same time. Path length is limited on Windows. The manifest already holds the order of the binder.

## Decision

Store all scene files of a section in one flat folder: `manuscript/` and `research/`. Only the manifest holds the tree. A move in the binder changes the manifest and no scene file. Specification section 4 gives the details.

## Alternatives

Mirror the binder with folders on disk. A person then sees the tree in a file manager. A move of a chapter becomes a move of many files. The path can pass the Windows limit. The parent of a scene has two sources that can differ. The order is still not visible, because the order is in the manifest.

## Consequences

A person who looks at the folder sees a flat list of files, sorted by title. The manifest shows the tree with the title of each node as a comment (ADR 0027). A later command can export a read-only tree of folders.
