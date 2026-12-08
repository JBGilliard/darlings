import { useEffect, useRef, useState } from "react";
import type { SaveState } from "../autosave";
import { useProject } from "../stores/project";

const SAVE_TEXT: Record<SaveState, string> = {
  saved: "Saved",
  unsaved: "Writing…",
  saving: "Saving…",
  failed: "Not saved",
};

function Progress({
  value,
  target,
  label,
}: {
  value: number;
  target: number | null;
  label: string;
}) {
  if (!target) return null;
  const fraction = Math.min(1, value / target);
  return (
    <span
      className="progress-group"
      title={`${label}: ${value.toLocaleString()} of ${target.toLocaleString()}`}
    >
      <span
        className="progress"
        role="progressbar"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={target}
        aria-valuenow={Math.min(value, target)}
      >
        <span style={{ width: `${fraction * 100}%` }} />
      </span>
    </span>
  );
}

/** Saved state, word counts and targets. */
export function StatusBar() {
  const overview = useProject((state) => state.overview);
  const selected = useProject((state) => state.selected);
  const live = useProject((state) => state.liveWords);
  const saveState = useProject((state) => state.saveState);
  const [editing, setEditing] = useState(false);
  if (!overview) return null;

  const scene = overview.nodes.find((node) => node.id === selected);
  const isScene = scene?.kind === "scene";
  // Between two saves the editor knows more than the project does.
  const gain = isScene && live !== null && scene ? live - scene.words : 0;
  const folder = scene
    ? overview.nodes.find((node) => node.id === scene.parent && node.kind === "folder")
    : undefined;
  const manuscript = overview.totals.manuscript + gain;
  const session = Math.max(0, overview.totals.session + gain);
  const number = (value: number) => value.toLocaleString();

  return (
    <footer className="status">
      <span className={`save save-${saveState}`} aria-live="polite">
        {SAVE_TEXT[saveState]}
      </span>
      <span className="counts">
        {isScene && <span>Scene {number(live ?? scene.words)}</span>}
        {folder && (
          <span>
            {folder.title} {number(folder.words + gain)}
          </span>
        )}
        <button
          type="button"
          className="quiet"
          title="Set targets"
          onClick={() => setEditing(!editing)}
        >
          Book {number(manuscript)}
          {overview.targets.words ? ` / ${number(overview.targets.words)}` : ""}
        </button>
        <Progress value={manuscript} target={overview.targets.words} label="Book target" />
        <button
          type="button"
          className="quiet"
          title="Set targets"
          onClick={() => setEditing(!editing)}
        >
          Today +{number(session)}
          {overview.targets.session_words ? ` / ${number(overview.targets.session_words)}` : ""}
        </button>
        <Progress value={session} target={overview.targets.session_words} label="Session target" />
      </span>
      {editing && <TargetForm onDone={() => setEditing(false)} />}
    </footer>
  );
}

function TargetForm({ onDone }: { onDone: () => void }) {
  const bookField = useRef<HTMLInputElement>(null);
  useEffect(() => bookField.current?.focus(), []);
  const targets = useProject((state) => state.overview?.targets);
  const [book, setBook] = useState(targets?.words?.toString() ?? "");
  const [session, setSession] = useState(targets?.session_words?.toString() ?? "");
  const parse = (text: string) => {
    const value = Number.parseInt(text, 10);
    return Number.isFinite(value) && value > 0 ? value : null;
  };
  return (
    <form
      className="target-form"
      onSubmit={(event) => {
        event.preventDefault();
        void useProject.getState().setTargets(parse(book), parse(session));
        onDone();
      }}
      onKeyDown={(event) => event.key === "Escape" && onDone()}
    >
      <label htmlFor="book-target">Book target in words</label>
      <input
        id="book-target"
        inputMode="numeric"
        value={book}
        onChange={(event) => setBook(event.target.value)}
        ref={bookField}
      />
      <label htmlFor="session-target">Words to write per session</label>
      <input
        id="session-target"
        inputMode="numeric"
        value={session}
        onChange={(event) => setSession(event.target.value)}
      />
      <button type="submit" className="primary">
        Set
      </button>
    </form>
  );
}
