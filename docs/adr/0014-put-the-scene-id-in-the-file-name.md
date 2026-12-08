# 14. Put the scene ID in the file name

- Status: accepted
- Date: 2026-12-07

## Context

Links and the binder use IDs and not file names. A consumer must find the file of a node when it opens a project. A project of 500,000 words can have several hundred scene files. Some sync services keep a file in the cloud until a program reads it, so a read of every file at open is slow.

## Decision

Name each scene file `<slug>-<ULID>.md`. A consumer finds the file of a node from the folder contents and the ID. The slug is only a hint for a person. The `id` in the front matter is the authority.

## Alternatives

- Name the file only with the ID. A rename never changes a file name, but a person cannot read the folder.
- Store the file name in the manifest. A rename then changes two files, and they can disagree after a partial sync.
- Read the front matter of every file at open. This is slow when files are not on the disk.

## Consequences

A rename is one file operation. File names are long. Two files with the same ID show a rename conflict or a copy, and the specification handles both cases (section 13.3).
