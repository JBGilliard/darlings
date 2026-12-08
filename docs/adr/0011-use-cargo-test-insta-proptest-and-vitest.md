# 11. Use cargo test, insta, proptest and Vitest

- Status: accepted
- Date: 2026-12-07

## Context

The project must never lose text. The format must round-trip. Importers must keep every word of a source project. Tests must find the cases that the authors did not think of.

## Decision

Use these tools:

- `cargo test` runs Rust tests.
- `insta` stores snapshots of text output, for example the result of an import.
- `proptest` generates random valid projects. The property test states that a project that is written and then read is equal to the original.
- Vitest runs UI tests.

Fixtures are synthetic or licensed. No manuscript of a real person enters `fixtures/` without written permission.

## Alternatives

- `quickcheck`. It has less control over how it reduces a case that fails.
- Jest. Vitest uses the Vite configuration, so it needs no second build setup.

## Consequences

A snapshot change needs a review of the snapshot diff. Property tests run longer than example tests. Contributors must learn `insta` and `proptest`.
