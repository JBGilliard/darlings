import { TextSelection } from "@tiptap/pm/state";
import type { EditorView } from "@tiptap/pm/view";

/**
 * Puts a numbered footnote reference at the cursor and an empty note at the end
 * of the scene, and moves the cursor into the note.
 */
export function insertFootnote(view: EditorView): void {
  const { state } = view;
  const reference = state.schema.nodes.footnoteReference;
  const definition = state.schema.nodes.footnoteDefinition;
  if (!reference || !definition) return;

  let highest = 0;
  state.doc.descendants((node) => {
    if (node.type === reference || node.type === definition) {
      const number = Number.parseInt(String(node.attrs.label), 10);
      if (Number.isFinite(number)) highest = Math.max(highest, number);
    }
  });
  const label = String(highest + 1);

  const transaction = state.tr.replaceSelectionWith(reference.create({ label }), false);
  transaction.insert(transaction.doc.content.size, definition.create({ label }));
  transaction.setSelection(TextSelection.create(transaction.doc, transaction.doc.content.size - 1));
  view.dispatch(transaction.scrollIntoView());
  view.focus();
}
