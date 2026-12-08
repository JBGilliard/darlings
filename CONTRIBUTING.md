# Contributing to Darlings

Thank you for your interest in Darlings. This guide explains how to set up the repository. It also explains how a change moves from an issue to a merge.

Follow the [code of conduct](CODE_OF_CONDUCT.md) in all project spaces.

## Set up

Install these tools:

- [rustup](https://rustup.rs/)
- [just](https://github.com/casey/just)
- [Node.js](https://nodejs.org/) and [pnpm](https://pnpm.io/)
- [GitHub CLI](https://cli.github.com/)

Then run:

```
just setup
```

`just setup` installs the Rust toolchain from `rust-toolchain.toml`, the Rust tools and the JavaScript dependencies.

These recipes are available:

| Command | Action |
|---|---|
| `just setup` | Install toolchains and dependencies. |
| `just check` | Run every check that CI runs. |
| `just fmt` | Format Rust and TypeScript. |
| `just test` | Run the Rust and UI tests. |
| `just dev` | Run the app with hot reload. |
| `just build` | Make a release build for the current platform. |

A recipe skips the steps for a part that does not exist yet. For example, the Rust steps do not run until `Cargo.toml` exists.

## Find a first issue

Open the issues with the label [`good first issue`](https://github.com/JBGilliard/darlings/labels/good%20first%20issue). Each of these issues names the files to change and the test to write.

If you want to work on an issue, write a comment on it first. The maintainer will confirm that nobody else works on it.

## Workflow

Every change starts from an issue. If no issue exists, create one with the matching template.

1. Fork the repository and clone your fork.
2. Create a branch from `main`. Name it `<type>/<issue-number>-<short-slug>`, for example `feat/14-scrivener-binder`.
3. Read the code that you will change, its callers and its tests.
4. If you fix a bug, first write a test that fails because of the bug. Then fix the bug.
5. Make small commits. Each commit must build and pass the tests.
6. Run `just check`. Fix every failure.
7. Read your own diff as a stranger would. Remove debug output, dead code and unrelated changes.
8. Open a pull request with the template.

The maintainer merges the pull request by squash.

Do not bypass a check. This includes `--no-verify`, `#[allow(...)]`, `@ts-ignore`, `biome-ignore` and skipped tests. If a bypass is unavoidable, explain the reason in a comment next to the code and in the pull request.

Keep a pull request to one purpose. Aim for fewer than 400 changed lines. Do not include fixtures, snapshots and lock files in the count. Split a larger change into a stack of pull requests.

## Product principles

The principles in the [README](README.md) are fixed. If your change needs to break one of them, stop and ask in the issue first.

Ask in the issue before you do any of these things:

- Change the format specification so that old projects stop working.
- Add a dependency with a copyleft or an unusual license.
- Add network access.
- Remove behavior that users can see.

## Test data

Fixtures must be synthetic or licensed. Never add text from a real manuscript to `fixtures/` without written permission from its author. Generate synthetic text instead.

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org/). Write the subject in the imperative mood. Start it in lowercase after the type. Do not end it with a period. Keep it to 72 characters or fewer.

Types: `feat`, `fix`, `perf`, `refactor`, `test`, `docs`, `build`, `ci`, `chore`.

Scopes: `format`, `core`, `import`, `export`, `cli`, `app`, `ui`, `spec`, `repo`.

Write the body in Simplified Technical English (see below). Wrap it at 72 characters. Explain why the change is necessary.

Sign off every commit with `git commit -s`. The sign-off states that you have the right to submit the change under the project license, as the [Developer Certificate of Origin](https://developercertificate.org/) describes.

```
feat(import): read binder order from Scrivener 3 projects

The importer used the folder order on disk. Scrivener stores the
binder order in the .scrivx file. Users saw their scenes in the
wrong order after import.

Closes #14

Signed-off-by: Name <name@example.com>
```

## Pull requests

The pull request title becomes the commit subject after the squash. It follows the same rules as a commit subject.

Use the template. It has these sections:

- Summary
- Changes
- Reason
- Alternatives
- Test procedure
- Risks

Leave out a section only if it does not apply. If you add a dependency, write one line that gives the reason for it and the reason for this crate or package.

## Writing standard

Pull requests, issues, commit bodies, changelog entries and instructional documents use [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/). These are the rules that matter most:

1. Use one word for one meaning. Use the terms in the glossary below.
2. Write procedural sentences with 20 words or fewer. Write descriptive sentences with 25 words or fewer.
3. Give one instruction in each sentence. Put a condition before its instruction.
4. Use the imperative and the active voice for instructions.
5. Use only the imperative, the infinitive, and the simple present, past and future tenses. Do not use perfect or progressive tenses.
6. Do not remove articles or verbs to make a sentence shorter.
7. Use three nouns or fewer in a noun cluster.
8. Write one topic in each paragraph, with six sentences or fewer.
9. Use a vertical list for steps and for more than three items.
10. Put a warning first. State the risk, then the instruction.

In all text, use plain words. Do not use emoji, exclamation marks, em dashes or en dashes. Do not use filler words or marketing words. Write headings in sentence case.

### Glossary

| Term | Meaning |
|---|---|
| project | A Darlings folder with a `darlings.toml` manifest. |
| manifest | `darlings.toml`: format version, metadata, binder order. |
| binder | The ordered tree of folders and scenes. |
| scene | One Markdown file. The smallest unit that a writer moves. |
| folder | A binder node that holds scenes or folders, for example a chapter or a part. |
| draft | A named line of history. |
| snapshot | One saved point in history. |
| compile | Turn the binder into an output file. |
| preset | A saved compile configuration. |
| graveyard | The place for cut scenes and passages. Darlings never deletes it automatically. |
| research | Material in the project that is not part of the manuscript. |

## Code

- Rust libraries return typed errors with `thiserror`. Do not use `unwrap()` or `expect()` outside tests, unless the `expect` message states a proven invariant.
- Public Rust items carry rustdoc that states what the item does, its contract and its errors.
- TypeScript is strict. Do not use `any`. Do not use a non-null assertion without a comment that proves it.
- Components render. Project logic lives in Rust.
- A comment states intent, a contract, an invariant or a reason. A comment does not restate the code.
- Write `TODO` only with an issue number, for example `// TODO(#42): handle Scrivener 2 projects`.
- Only the `darlings-format` crate knows the paths inside a project.
- Every write to a project is atomic: write a temporary file in the same directory, flush it to disk, then rename it.

## Questions

Ask questions in [Discussions](https://github.com/JBGilliard/darlings/discussions). Use issues for bugs and requests.
