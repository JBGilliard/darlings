import { useInterface, type View } from "../stores/interface";

const VIEWS: [View, string, string][] = [
  ["write", "Write", "Ctrl+1"],
  ["corkboard", "Corkboard", "Ctrl+2"],
  ["outliner", "Outliner", "Ctrl+3"],
  ["combined", "Combined", "Ctrl+4"],
];

/** Switches between the editor, the corkboard, the outliner and the combined view. */
export function ViewTabs() {
  const view = useInterface((state) => state.view);
  return (
    <div className="tabs" role="tablist" aria-label="View">
      {VIEWS.map(([name, text, keys]) => (
        <button
          key={name}
          type="button"
          role="tab"
          aria-selected={view === name}
          title={`${text} (${keys})`}
          className={`tab${view === name ? " on" : ""}`}
          onClick={() => useInterface.getState().setView(name)}
        >
          {text}
        </button>
      ))}
    </div>
  );
}
