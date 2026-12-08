# 30. Keep unsupported Markdown as raw nodes in the editor

- Status: accepted
- Date: 2026-12-08

## Context

A scene is a Markdown file. The editor shows a Tiptap document, and the editor schema covers only part of Markdown: paragraphs, headings, quotes, lists, bold, italic, strike, scene breaks, hard breaks and footnotes. A scene can also hold a table, a code block, a link, an image, raw HTML or CriticMarkup comments. Section 6 of the specification allows all of them, and a person can write them in any text editor.

Principle 2 says the app never loses text. If the editor drops a construct that it cannot show, the next autosave deletes the text of the writer.

## Decision

`app/src/editor/markdown.ts` reads Markdown with the `mdast` parser and builds a Tiptap document. A block or an inline span that the schema cannot hold becomes a `rawBlock` or a `rawInline` node. The node stores the source text exactly and shows it as a read-only box. The writer puts this text back into the file as it was.

The writer of Markdown uses one canonical form: one line for each paragraph, `*` for italic, `**` for bold, ATX headings and `* * *` for a scene break. A document that the writer produces reads back as the same document, and a second write gives the same bytes. Property tests with `fast-check` check both rules.

The editor saves a scene only after the writer changed its text. A file that is not in the canonical form stays as it is until the writer edits the scene.

## Alternatives

- Show raw Markdown in a code editor. This hides nothing, but the writer sees Markdown syntax, which breaks the product principle that the writer never needs to know it.
- Add a Tiptap node for each construct. This is a large amount of work for constructs that few scenes use, and each node needs its own round trip rules.
- Store the document as JSON and generate Markdown on export. This breaks principle 1: the files must be plain text that a person can read and edit.

## Consequences

A table or a link appears as source text in the editor, and the writer cannot edit it there. Later changes can replace a raw node with a real node, one construct at a time. The raw text stays valid in the meantime.

CommonMark has no form for two different marks that end at the same place before a letter, such as strike and italic in `~~*a*~~b`. The writer then closes both marks, and a reader may take the closing run as text. The property test does not generate strike together with another mark for this reason.
