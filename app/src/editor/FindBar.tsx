import type { Editor } from "@tiptap/react";
import { useEffect, useRef, useState } from "react";
import { useInterface } from "../stores/interface";
import { find, findState, stepFind } from "./extensions";

/** Searches the text of the scene that is open. */
export function FindBar({ editor }: { editor: Editor }) {
  const input = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState("");
  const [, refresh] = useState(0);

  useEffect(() => {
    input.current?.focus();
    input.current?.select();
    return () => find(editor.view, "");
  }, [editor]);

  const state = findState(editor.view);
  const total = state?.matches.length ?? 0;

  const close = () => {
    useInterface.getState().setFind(false);
    editor.commands.focus();
  };

  return (
    <search className="find-bar">
      <input
        ref={input}
        value={query}
        placeholder="Find in this scene"
        aria-label="Find in this scene"
        onChange={(event) => {
          setQuery(event.target.value);
          find(editor.view, event.target.value);
          refresh((count) => count + 1);
        }}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            event.preventDefault();
            close();
          } else if (event.key === "Enter") {
            event.preventDefault();
            stepFind(editor.view, event.shiftKey ? -1 : 1);
            refresh((count) => count + 1);
          }
        }}
      />
      <span className="find-count">
        {query === "" ? "" : total === 0 ? "No match" : `${(state?.current ?? 0) + 1} of ${total}`}
      </span>
      <button
        type="button"
        title="Previous (Shift+Enter)"
        onClick={() => {
          stepFind(editor.view, -1);
          refresh((count) => count + 1);
        }}
      >
        ↑
      </button>
      <button
        type="button"
        title="Next (Enter)"
        onClick={() => {
          stepFind(editor.view, 1);
          refresh((count) => count + 1);
        }}
      >
        ↓
      </button>
      <button type="button" title="Close (Esc)" onClick={close}>
        ×
      </button>
    </search>
  );
}
