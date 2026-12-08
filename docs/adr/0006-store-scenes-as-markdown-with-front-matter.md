# 6. Store scenes as Markdown with YAML front matter

- Status: accepted
- Date: 2026-12-07

## Context

A person with no Darlings install must be able to read every word of a project. Any folder sync service must be safe. Other tools, such as text editors, Git hosts, Pandoc and Typst, must be able to work on the text. Writers need comments and suggested changes in the text.

## Decision

Store each scene as one Markdown file (CommonMark) with YAML front matter. Use CriticMarkup for comments and suggested changes. The format specification in `spec/format.md` defines the exact syntax.

## Alternatives

- SQLite, as the Kindling app uses. It is fast and transactional. One file holds the whole project, so a sync service can corrupt it, and no other tool can read it.
- Djot. Its syntax is cleaner, but few tools support it.
- JSON or a custom XML. Machines read them well. Writers cannot.
- RTF or .docx. These formats are what Scrivener and Word use. They are hard to diff and hard to merge.

## Consequences

Every scene is a plain file. Git diffs are readable. Two machines that edit different scenes do not conflict. A converter between Markdown and the editor model is necessary (see ADR 0004). Markdown has no native comment syntax, so the project depends on the CriticMarkup convention.
