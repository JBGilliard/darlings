/** The nodes of the scene format that Tiptap does not have, and the search in a scene. */

import { Plugin, PluginKey, TextSelection } from "@tiptap/pm/state";
import { Decoration, DecorationSet, type EditorView } from "@tiptap/pm/view";
import { Extension, mergeAttributes, Node } from "@tiptap/react";

/** A mark such as [^1] in the text. */
export const FootnoteReference = Node.create({
  name: "footnoteReference",
  group: "inline",
  inline: true,
  atom: true,
  selectable: true,
  addAttributes() {
    return { label: { default: "1" } };
  },
  parseHTML() {
    return [{ tag: "sup[data-footnote-reference]" }];
  },
  renderHTML({ node, HTMLAttributes }) {
    return [
      "sup",
      mergeAttributes(HTMLAttributes, {
        "data-footnote-reference": "",
        class: "footnote-reference",
      }),
      String(node.attrs.label),
    ];
  },
});

/** The text of a note, at the end of the scene. */
export const FootnoteDefinition = Node.create({
  name: "footnoteDefinition",
  group: "block",
  content: "inline*",
  defining: true,
  addAttributes() {
    return { label: { default: "1" } };
  },
  parseHTML() {
    return [{ tag: "p[data-footnote-definition]" }];
  },
  renderHTML({ node, HTMLAttributes }) {
    return [
      "p",
      mergeAttributes(HTMLAttributes, {
        "data-footnote-definition": "",
        "data-label": String(node.attrs.label),
        class: "footnote-definition",
      }),
      0,
    ];
  },
});

/**
 * Markdown that the editor cannot edit, such as a table. The text goes back to
 * the file as it was.
 */
export const RawBlock = Node.create({
  name: "rawBlock",
  group: "block",
  atom: true,
  selectable: true,
  addAttributes() {
    return { text: { default: "" } };
  },
  parseHTML() {
    return [{ tag: "pre[data-raw-block]" }];
  },
  renderHTML({ node, HTMLAttributes }) {
    return [
      "pre",
      mergeAttributes(HTMLAttributes, { "data-raw-block": "" }),
      String(node.attrs.text),
    ];
  },
  addNodeView() {
    return ({ node }) => {
      const dom = document.createElement("pre");
      dom.className = "raw-block";
      dom.contentEditable = "false";
      dom.textContent = String(node.attrs.text);
      return { dom };
    };
  },
});

/** Inline Markdown that the editor cannot edit, such as a link or a comment. */
export const RawInline = Node.create({
  name: "rawInline",
  group: "inline",
  inline: true,
  atom: true,
  selectable: true,
  addAttributes() {
    return { text: { default: "" } };
  },
  parseHTML() {
    return [{ tag: "span[data-raw-inline]" }];
  },
  renderHTML({ node, HTMLAttributes }) {
    return [
      "span",
      mergeAttributes(HTMLAttributes, { "data-raw-inline": "", class: "raw-inline" }),
      String(node.attrs.text),
    ];
  },
});

// ---- find in a scene

interface Range {
  from: number;
  to: number;
}

export interface FindState {
  query: string;
  matches: Range[];
  current: number;
  decorations: DecorationSet;
}

const findKey = new PluginKey<FindState>("find");

const NO_MATCH: Omit<FindState, "query"> = {
  matches: [],
  current: 0,
  decorations: DecorationSet.empty,
};

function search(doc: Parameters<typeof DecorationSet.create>[0], query: string): Range[] {
  const matches: Range[] = [];
  if (query === "") return matches;
  const needle = query.toLowerCase();
  doc.descendants((node, position) => {
    if (!node.isText || !node.text) return;
    const text = node.text.toLowerCase();
    for (let at = text.indexOf(needle); at >= 0; at = text.indexOf(needle, at + needle.length)) {
      matches.push({ from: position + at, to: position + at + needle.length });
    }
  });
  return matches;
}

function paint(doc: Parameters<typeof DecorationSet.create>[0], matches: Range[], current: number) {
  return DecorationSet.create(
    doc,
    matches.map((match, index) =>
      Decoration.inline(match.from, match.to, {
        class: index === current ? "find-match find-current" : "find-match",
      }),
    ),
  );
}

export const Find = Extension.create({
  name: "find",
  addProseMirrorPlugins() {
    return [
      new Plugin<FindState>({
        key: findKey,
        state: {
          init: () => ({ query: "", ...NO_MATCH }),
          apply(transaction, state) {
            const command = transaction.getMeta(findKey) as
              | { query: string }
              | { move: number }
              | undefined;
            if (command && "query" in command) {
              const matches = search(transaction.doc, command.query);
              return {
                query: command.query,
                matches,
                current: 0,
                decorations: paint(transaction.doc, matches, 0),
              };
            }
            if (command && "move" in command && state.matches.length > 0) {
              const total = state.matches.length;
              const current = (((state.current + command.move) % total) + total) % total;
              return {
                ...state,
                current,
                decorations: paint(transaction.doc, state.matches, current),
              };
            }
            if (transaction.docChanged && state.query !== "") {
              const matches = search(transaction.doc, state.query);
              const current = Math.min(state.current, Math.max(matches.length - 1, 0));
              return {
                ...state,
                matches,
                current,
                decorations: paint(transaction.doc, matches, current),
              };
            }
            return state;
          },
        },
        props: {
          decorations: (state) => findKey.getState(state)?.decorations ?? DecorationSet.empty,
        },
      }),
    ];
  },
});

export function findState(view: EditorView): FindState | undefined {
  return findKey.getState(view.state);
}

/** Searches the scene for a text, ignoring case, and shows the first match. */
export function find(view: EditorView, query: string): void {
  view.dispatch(view.state.tr.setMeta(findKey, { query }));
  reveal(view);
}

/** Goes to the next match, or the previous one for a negative step. */
export function stepFind(view: EditorView, step: 1 | -1): void {
  view.dispatch(view.state.tr.setMeta(findKey, { move: step }));
  reveal(view);
}

function reveal(view: EditorView): void {
  const state = findKey.getState(view.state);
  const match = state?.matches[state.current];
  if (!match) return;
  view.dispatch(
    view.state.tr
      .setSelection(TextSelection.create(view.state.doc, match.from, match.to))
      .scrollIntoView(),
  );
}
