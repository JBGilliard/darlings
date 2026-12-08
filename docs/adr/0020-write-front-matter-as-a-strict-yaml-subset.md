# 20. Write front matter as a strict YAML subset

- Status: proposed
- Date: 2026-12-07

## Context

Each scene file has front matter. YAML 1.1 treats some unquoted words as other types, for example `no` as a boolean. Two devices that write the same data in different forms cause diffs and conflicts that have no cause.

## Decision

A producer writes a small subset of YAML 1.2: quoted strings, integers and booleans, one key on each line, a fixed order, and no key that has the default value. A consumer accepts all YAML 1.2 with the core schema. Section 5.3 defines the subset.

## Alternatives

- Use TOML front matter. One language would serve the manifest and the scenes. YAML front matter is the common form that other tools read.
- Let a producer write any YAML. This causes changes that have no cause.

## Consequences

The output of a producer is the same on every device. A consumer needs a full YAML parser, and a producer needs only a small writer.
