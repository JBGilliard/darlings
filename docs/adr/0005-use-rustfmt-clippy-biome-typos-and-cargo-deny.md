# 5. Use rustfmt, clippy, Biome, typos and cargo-deny

- Status: accepted
- Date: 2026-12-07

## Context

Contributors from many backgrounds will submit changes. Style arguments and avoidable defects waste review time. The project must also keep the licenses of its dependencies compatible with its own licenses.

## Decision

Use these tools. `just check` runs all of them, and CI runs `just check`:

- `rustfmt` formats Rust.
- `clippy` lints Rust. Warnings are errors.
- Biome formats and lints TypeScript, JSON and CSS.
- `typos` finds spelling errors in code and prose.
- `cargo-deny` checks licenses, advisories, bans and sources of Rust dependencies.

## Alternatives

- ESLint and Prettier. Two tools and many plugins. Biome is one tool with one configuration.
- `cspell`. It needs a dictionary of project terms. `typos` finds known misspellings and has few false positives.
- `cargo-audit`. `cargo-deny` includes advisory checks and also checks licenses.

## Consequences

One command gives the same result on a laptop and in CI. The `cargo-deny` license list is strict. A change to the list needs the maintainer's approval.
