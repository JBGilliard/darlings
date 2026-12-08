# 12. Use just as the task runner

- Status: accepted
- Date: 2026-12-07

## Context

The project has Rust and TypeScript parts. Contributors need one way to run the same commands that CI runs. The commands must work on Mac, Windows and Linux.

## Decision

Use `just`. Define all project commands in the `justfile`: `setup`, `check`, `fmt`, `test`, `dev` and `build`. CI runs `just check`. A recipe skips the steps for a part of the repository that does not exist yet.

## Alternatives

- `make`. It is not common on Windows and its syntax is hard to read.
- `cargo xtask`. It needs a Rust crate for the task code and does not run JavaScript tasks well.
- npm scripts. They need Node.js for Rust-only work.

## Consequences

Contributors must install `just`. Recipes avoid shell features that differ between `sh` and PowerShell, so that they run on every platform.
