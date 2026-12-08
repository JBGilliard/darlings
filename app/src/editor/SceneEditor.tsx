import { type Editor, EditorContent, useEditor } from "@tiptap/react";
import { BubbleMenu } from "@tiptap/react/menus";
import StarterKit from "@tiptap/starter-kit";
import { useEffect, useState } from "react";
import { api, errorMessage } from "../api";
import { useInterface } from "../stores/interface";
import { useProject } from "../stores/project";
import { countWords } from "../words";
import { Find, FootnoteDefinition, FootnoteReference, RawBlock, RawInline } from "./extensions";
import { FindBar } from "./FindBar";
import { insertFootnote } from "./footnote";
import { type DocNode, parseMarkdown, serializeMarkdown } from "./markdown";

const extensions = [
  StarterKit.configure({
    code: false,
    codeBlock: false,
    link: false,
    underline: false,
    heading: { levels: [1, 2, 3, 4, 5, 6] },
  }),
  FootnoteReference,
  FootnoteDefinition,
  RawBlock,
  RawInline,
  Find,
];

function wordsIn(editor: Editor): number {
  return countWords(editor.state.doc.textBetween(0, editor.state.doc.content.size, " ", " "));
}

/** Loads the text of a scene and shows it in the editor. */
export function SceneEditor({ id, embedded = false }: { id: string; embedded?: boolean }) {
  const [doc, setDoc] = useState<DocNode | null>(null);
  const [failure, setFailure] = useState<string | null>(null);

  useEffect(() => {
    let current = true;
    setDoc(null);
    setFailure(null);
    api
      .scene(id)
      .then((scene) => current && setDoc(parseMarkdown(scene.body)))
      .catch((error) => current && setFailure(errorMessage(error)));
    return () => {
      current = false;
    };
  }, [id]);

  if (failure) return <p className="editor-message">{failure}</p>;
  if (!doc) return <div className="editor-loading" />;
  return <Writer key={id} id={id} doc={doc} embedded={embedded} />;
}

/**
 * The editor of one scene. In the combined view the editor is embedded: it does
 * not take focus when it opens, and the find bar is not part of it.
 */
export function Writer({
  id,
  doc,
  embedded = false,
}: {
  id: string;
  doc: DocNode;
  embedded?: boolean;
}) {
  const find = useInterface((state) => state.find);

  // Declared before the editor, so that it runs first when the editor goes away:
  // the pending change is read while the editor still exists.
  useEffect(
    () => () => {
      void useProject.getState().flush();
    },
    [],
  );

  const editor = useEditor({
    extensions,
    content: doc,
    editorProps: {
      attributes: { class: "prose", spellcheck: "true", "aria-label": "Scene text" },
      handleKeyDown: (view, event) => {
        if ((event.ctrlKey || event.metaKey) && event.altKey && event.code === "KeyF") {
          event.preventDefault();
          insertFootnote(view);
          return true;
        }
        return false;
      },
    },
    onFocus: ({ editor: focused }) => {
      if (!embedded) return;
      const project = useProject.getState();
      if (project.selected !== id) {
        void project.select(id).then(() => project.setLiveWords(wordsIn(focused)));
      }
    },
    onUpdate: ({ editor: updated }) => {
      useProject
        .getState()
        .changed(id, () => serializeMarkdown(updated.getJSON() as DocNode), wordsIn(updated));
    },
  });

  useEffect(() => {
    if (!editor || embedded) return;
    useProject.getState().setLiveWords(wordsIn(editor));
    if (!useProject.getState().renaming) editor.commands.focus("end");
  }, [editor, embedded]);

  if (!editor) return null;
  return (
    <div className={embedded ? "editor embedded" : "editor"}>
      {find && !embedded && <FindBar editor={editor} />}
      <BubbleMenu editor={editor} className="bubble" options={{ placement: "top" }}>
        <button
          type="button"
          title="Bold (Ctrl+B)"
          className={editor.isActive("bold") ? "on" : ""}
          onClick={() => editor.chain().focus().toggleBold().run()}
        >
          <b>B</b>
        </button>
        <button
          type="button"
          title="Italic (Ctrl+I)"
          className={editor.isActive("italic") ? "on" : ""}
          onClick={() => editor.chain().focus().toggleItalic().run()}
        >
          <i>I</i>
        </button>
        <button
          type="button"
          title="Heading"
          className={editor.isActive("heading") ? "on" : ""}
          onClick={() => editor.chain().focus().toggleHeading({ level: 2 }).run()}
        >
          H
        </button>
        <button
          type="button"
          title="Quote"
          className={editor.isActive("blockquote") ? "on" : ""}
          onClick={() => editor.chain().focus().toggleBlockquote().run()}
        >
          “
        </button>
        <button
          type="button"
          title="List"
          className={editor.isActive("bulletList") ? "on" : ""}
          onClick={() => editor.chain().focus().toggleBulletList().run()}
        >
          •
        </button>
        <button
          type="button"
          title="Footnote (Ctrl+Alt+F)"
          onClick={() => insertFootnote(editor.view)}
        >
          ¹
        </button>
      </BubbleMenu>
      <EditorContent editor={editor} />
    </div>
  );
}
