# 7. Use TOML for the manifest

- Status: accepted
- Date: 2026-12-07

## Context

Each project has one manifest. It holds the format version, the project metadata, the binder order, and the definitions of labels, statuses and keywords. People can read and edit it. The binder order must be exact and must merge well when two machines change it.

## Decision

Name the manifest `darlings.toml`. Use TOML. Write the binder as an array of tables, one table for each node. Use the `toml` crate through `darlings-format`.

## Alternatives

- YAML. It is common, but its type rules surprise users. For example, an unquoted `no` is a boolean.
- JSON. It has no comments and is hard to edit by hand.
- XML, as the Scrivener `.scrivx` file uses. It is verbose and hard to read.

## Consequences

TOML is strict, has comments and has a good Rust library. Deep nesting is awkward in TOML, so the specification stores the binder as a flat list of nodes that point to their parents.
