# 19. Allow a fixed set of Markdown extensions

- Status: proposed
- Date: 2026-12-07

## Context

Scenes are Markdown files that many tools can read. The editor must show every construct that the format allows, and a round trip must not change the text. Writers need footnotes, tables and strikethrough. Word and Pandoc have all three.

## Decision

Use CommonMark with four extensions: Pandoc footnotes, pipe tables, strikethrough and CriticMarkup. A producer writes one paragraph on each line and uses one form for each construct. No syntax exists for underline, color, font or alignment. Section 6 defines the rules.

## Alternatives

- Allow every Pandoc extension. The editor would need to support all of them, or lose text.
- Allow only CommonMark. This loses footnotes, which Word and Pandoc map.

## Consequences

Formatting from other tools is lost on import, and the importer reports it. One paragraph on one line makes a merge work by paragraph, but diffs in a plain text editor are wide.
