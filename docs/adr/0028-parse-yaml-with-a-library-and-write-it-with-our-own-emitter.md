# 28. Parse YAML with a library and write it with our own emitter

- Status: proposed
- Date: 2026-12-08

## Context

The format crate reads and writes two languages. The manifest is TOML. Scene files have YAML front matter (ADR 0020).

A reader must accept all YAML 1.2 with the core schema. It must report the line and the column of an error. A writer must produce one fixed form on every device, so that two devices make the same bytes for the same data.

The manifest must keep its comments, because the title of each scene is a comment (ADR 0027).

## Decision

Read TOML and write TOML with `toml_edit`. The crate edits a document and keeps the comments.

Read YAML with `yaml-rust2`. The crate gives a YAML 1.2 parse with the core schema and the position of each error.

Write YAML with an emitter in `darlings-format`. The emitter writes only the subset of section 5.3: quoted strings, integers, booleans, flow lists and one level of mapping. A YAML library that emits YAML chooses its own quotes, line breaks and key styles. Such a library cannot give the fixed form that section 5.3 requires.

The writer keeps keys that this version does not define. It stores them as a `Value` and writes them back in their original order.

## Alternatives

- Use `serde_yaml` or a fork of it for both directions. The output form depends on the library and can change in a new release. The main crate is archived.
- Use `toml` and `toml_edit` only, and use TOML front matter. ADR 0020 rejected this option.
- Write a YAML parser. This costs more than the problem needs, and a new parser has more defects than a parser that many projects use.

## Consequences

The emitter is a small module with its own tests. A property test writes a project, reads it and compares the result, so the emitter and the parser must agree.

A change to the subset needs a change to the emitter, to section 5.3 and to the format version.
