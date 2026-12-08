# 8. Keep history in Git through git2

- Status: accepted
- Date: 2026-12-07

## Context

Writers lose work. History must be automatic and must hold every version of every scene. A writer must be able to compare two drafts and restore one scene. Some writers keep their project in their own Git repository.

## Decision

Keep history in Git, through the `git2` crate. Store the Git directory under `.darlings/` and not in `.git`. A user repository in the same folder is not affected. The glossary maps Git to writer terms: a draft is a branch and a snapshot is a commit.

The format specification defines the exact location and the rules for the history directory.

## Alternatives

- A CRDT such as Automerge or Loro. A CRDT allows live merge across devices. It adds complexity and its history is hard to inspect. Phase 4 will revisit this with its own ADR.
- A custom snapshot format. It needs new code for storage, compare and restore, and no other tool can read it.
- Use the user repository. This would conflict with the user's own commits and settings.

## Consequences

History is durable and every Git tool can read it. The `libgit2` library is a native dependency. A project that is copied without the `.darlings/` folder loses its history but not its text.
