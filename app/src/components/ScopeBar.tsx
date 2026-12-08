import { MANUSCRIPT } from "../api";
import { useProject } from "../stores/project";
import { scopeOf } from "../tree";

/** The folder that the corkboard or the outliner shows, with a way up. */
export function ScopeBar() {
  const overview = useProject((state) => state.overview);
  const selected = useProject((state) => state.selected);
  if (!overview) return null;
  const scope = scopeOf(overview.nodes, selected);
  const folder = overview.nodes.find((node) => node.id === scope);
  return (
    <div className="scope">
      {folder && (
        <button
          type="button"
          className="quiet"
          onClick={() =>
            void useProject.getState().select(folder.parent === MANUSCRIPT ? null : folder.parent)
          }
        >
          ↑ Up
        </button>
      )}
      <h2>{folder ? folder.title : overview.title}</h2>
    </div>
  );
}
