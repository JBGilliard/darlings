# 22. Detect conflict copies by ID and merge three ways

- Status: proposed
- Date: 2026-12-07

## Context

Sync services use different names for conflict copies, and a service can change its pattern. Some services do not document it. A conflict copy must never be ignored or deleted without the user.

## Decision

Detect a conflict copy by five rules. Two rules use known name patterns. The other rules use the ID. They find three cases. One case is a name with a node ID in an unexpected form. One case is two files with the same ID. One case is an `id` in the front matter that another file has. Merge a scene with a three-way merge by block. If both sides changed the same blocks, keep both versions in the file, each with a comment. Store the copy in the history before it is removed, and remove it only after the user confirms. Sections 13.3 to 13.5 define the rules.

## Alternatives

- Match only the known patterns. A new pattern would be missed.
- Let the newest file win. This loses the text of the other file.
- Write conflict markers in the text. The text is no longer valid Markdown for other tools.

## Consequences

A merge never loses text, and a user must remove one of two versions by hand if the changes overlap. The text of a conflict stays in the file as ordinary comments.
