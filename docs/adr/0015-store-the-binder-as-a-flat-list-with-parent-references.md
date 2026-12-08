# 15. Store the binder as a flat list with parent references

- Status: accepted
- Date: 2026-12-07

## Context

The manifest is the only file that holds the order and the tree of the binder, so two devices that reorder scenes both change it. TOML can express a tree only with nested tables, which are hard to read and hard to merge.

## Decision

Store the binder as an array of tables. Each table names its parent. The position in the array is the order among siblings. A move changes the `parent` key of one node. A folder has no text. The Scrivener importer splits a document that has text and children into a folder and a scene. Sections 4 and 13.5 define the rules and the merge.

## Alternatives

- Nested tables with children. A move changes two places, and a merge needs a tree merge.
- One manifest file for each folder. This adds more files that can conflict and more places that can disagree.
- A text in each folder. Each node would have a file, and the manifest would hold only IDs and parents. A folder that has text is a new concept for the writer.
- A `title` key for each scene in the manifest. A rename would change two files, and the two could disagree after a partial sync. The maintainer rejected this option. ADR 0027 adds the title as a comment instead.

## Consequences

A merge works by node ID. A consumer must build the tree from the list and must detect loops. A person who reads the manifest sees a scene title only in a comment (ADR 0027). A reader must not use the comment as a source of the title.
