# 2. Use Rust for the core

- Status: accepted
- Date: 2026-12-07

## Context

Darlings treats a manuscript as source code. The core reads and writes project files, builds an index, keeps history and compiles output. The core must be fast at 500,000 words. It must run on Mac, Windows and Linux, and later on mobile. The command line, the desktop app and the importers must share it.

## Decision

Write the core in Rust, edition 2024. Use a Cargo workspace. Put `#![forbid(unsafe_code)]` in every crate. Use `thiserror` for typed errors in libraries.

Each crate owns one decision. Only `darlings-format` knows the layout of a project on disk.

## Alternatives

- C++. It is fast, but memory errors can lose text. It has no standard package manager.
- Go. It is simple, but it has no equivalent of the Rust libraries that this project uses, for example Typst.
- TypeScript only. One language for the whole project is attractive. The performance budget and the file safety rules are harder to meet in a garbage-collected runtime inside a web view.

## Consequences

Contributors must know Rust. The same core serves the command line, the app and future mobile apps. The compiler removes whole classes of memory errors. Build times are longer than in other languages.
