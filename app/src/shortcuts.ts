import { useInterface } from "./stores/interface";
import { useProject } from "./stores/project";

/** True if the key was pressed with Ctrl, or Cmd on a Mac, and nothing else but Shift. */
function chord(event: KeyboardEvent, key: string, shift = false): boolean {
  return (
    (event.ctrlKey || event.metaKey) &&
    !event.altKey &&
    event.shiftKey === shift &&
    event.key.toLowerCase() === key
  );
}

/** Leaves the field that has focus, so that it saves what the writer typed. */
function leaveField(): void {
  const active = document.activeElement;
  if (active instanceof HTMLInputElement || active instanceof HTMLTextAreaElement) active.blur();
}

/**
 * Handles the shortcuts of the window. Returns true if the event was a shortcut
 * and has been handled.
 */
export function handleShortcut(event: KeyboardEvent): boolean {
  const project = useProject.getState();
  const view = useInterface.getState();
  if (!project.overview) return false;

  if (chord(event, "n")) {
    void project.add("scene");
  } else if (chord(event, "n", true)) {
    void project.add("folder");
  } else if (chord(event, "f")) {
    view.setFind(true);
  } else if (chord(event, "f", true)) {
    view.toggleFocus();
  } else if (chord(event, "]")) {
    leaveField();
    void project.step(1);
  } else if (chord(event, "[")) {
    leaveField();
    void project.step(-1);
  } else if (chord(event, "1")) {
    view.setView("write");
  } else if (chord(event, "2")) {
    view.setView("corkboard");
  } else if (chord(event, "3")) {
    view.setView("outliner");
  } else if (chord(event, "4")) {
    view.setView("combined");
  } else if (chord(event, "\\")) {
    view.toggleInspector();
  } else if (chord(event, "/")) {
    view.setHelp(!view.help);
  } else if (event.key === "Escape" && view.focus) {
    view.toggleFocus();
  } else {
    return false;
  }
  event.preventDefault();
  return true;
}
