import { useEffect } from "react";
import { useInterface } from "../stores/interface";

export const SHORTCUTS: [keys: string, action: string][] = [
  ["Ctrl+N", "New scene"],
  ["Ctrl+Shift+N", "New folder"],
  ["F2", "Rename the selected item in the binder"],
  ["Delete", "Move the selected item to the graveyard"],
  ["Ctrl+F", "Find in this scene"],
  ["Ctrl+1 / 2 / 3 / 4", "Write, corkboard, outliner, combined"],
  ["Ctrl+]", "Next scene"],
  ["Ctrl+[", "Previous scene"],
  ["Ctrl+Shift+F", "Focus mode"],
  ["Ctrl+\\", "Show or hide the inspector"],
  ["Ctrl+B / Ctrl+I", "Bold, italic"],
  ["Ctrl+Alt+F", "Add a footnote"],
  ["Ctrl+/", "Show this list"],
];

function closeHelp() {
  useInterface.getState().setHelp(false);
}

/** The list of keyboard shortcuts. On a Mac, Ctrl is Cmd. */
export function Help() {
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => event.key === "Escape" && closeHelp();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  return (
    <div className="overlay">
      <button type="button" className="backdrop" aria-label="Close the list" onClick={closeHelp} />
      <dialog open className="help" aria-label="Keyboard shortcuts">
        <h2>Keyboard shortcuts</h2>
        <dl>
          {SHORTCUTS.map(([keys, action]) => (
            <div key={keys}>
              <dt>{keys}</dt>
              <dd>{action}</dd>
            </div>
          ))}
        </dl>
        <button type="button" onClick={closeHelp}>
          Close
        </button>
      </dialog>
    </div>
  );
}
