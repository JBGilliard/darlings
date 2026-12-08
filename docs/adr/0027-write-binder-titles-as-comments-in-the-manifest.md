# 27. Write binder titles as comments in the manifest

- Status: accepted
- Date: 2026-12-07

## Context

A binder node of the kind scene has only an ID in the manifest. File names carry no order. A person who has no Darlings application and opens the manifest sees a list of ULIDs. This breaks the first principle: a person must be able to read the structure of the book.

The title of a scene has one source, the front matter of its scene file (ADR 0015). A second stored copy of the title can disagree with the first after a partial sync.

## Decision

A manifest writer writes the title of each binder node as a TOML comment on the line of its `id` key. A reader ignores comments and never takes a title from them. The front matter stays the only source of the title of a scene. The `title` key stays the only source for a folder and for a research file. The merge of the manifest ignores differences in comments, and the writer creates new comments from the current titles. Section 4.6 defines the rules.

## Alternatives

- A `title` key for each scene in the manifest. The maintainer rejected this option. A rename changes two files, and the two can disagree.
- No titles in the manifest. The structure is not readable without the application.

## Consequences

A rename of a scene changes the manifest comment on the next write of the manifest. A comment can be out of date for a short time, and this is not an error. The manifest writer must keep comments, so it needs a TOML library that edits a document without dropping them.
