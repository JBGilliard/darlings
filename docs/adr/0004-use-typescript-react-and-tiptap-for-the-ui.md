# 4. Use TypeScript, React 19, Vite and Tiptap for the UI

- Status: accepted
- Date: 2026-12-07

## Context

The editor is the part of the app that writers use most. It must handle comments and suggested changes. It must paint a keystroke in under 16 ms in a scene of ordinary length.

## Decision

Write the UI in TypeScript with `strict` on. Use React 19 for components, Vite as the build tool and Tiptap on ProseMirror for the scene editor.

Components render. Project logic lives in Rust. Each feature has one store for UI state.

## Alternatives

- CodeMirror 6. It suits plain text and code. A plain-text mode can be added later for writers who want it.
- Lexical. It is newer, and ProseMirror has more proven work on comments and tracked changes.
- Svelte or Solid instead of React. They are smaller, but React has more contributors and more editor integrations.

## Consequences

ProseMirror has a mature model for comments and tracked changes. The editor document and the Markdown scene file are two models. A converter must map one to the other without loss. Tests in the format and core crates cover this conversion. The UI depends on the React and Tiptap release cycles.
