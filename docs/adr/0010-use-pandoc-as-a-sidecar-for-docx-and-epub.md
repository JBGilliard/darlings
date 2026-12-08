# 10. Use Pandoc as a sidecar for .docx and EPUB

- Status: accepted
- Date: 2026-12-07

## Context

Word is the common format of the trade. Darlings must write .docx and EPUB 3 files, and read .docx files with tracked changes and comments. Native code for both formats takes much time to make.

## Decision

Run Pandoc as a sidecar program for .docx and EPUB until native writers replace it. `darlings-export` starts Pandoc as a separate process. The app does not link to Pandoc.

Pandoc is licensed under GPL-2.0-or-later. A separate process keeps the license boundary clear.

## Alternatives

- Write native .docx and EPUB writers now. This is the end state. It delays the first release.
- Use a Rust crate for .docx. A crate must map tracked changes and comments onto scenes, which is the hard part.
- Use LibreOffice. It is large and hard to run without a user interface.

## Consequences

The installer must include a Pandoc binary for each platform. Output depends on the Pandoc version, so the build pins one version. A native writer will later replace the sidecar, and the preset and compile interfaces must not expose Pandoc.
