import { useProject } from "../stores/project";
import { childrenOf, scopeOf } from "../tree";
import { DefinitionField, KeywordsField, SynopsisField } from "./fields";
import { openNode } from "./openNode";
import { ScopeBar } from "./ScopeBar";

/** The scenes and folders of one folder as a table. */
export function Outliner() {
  const nodes = useProject((state) => state.overview?.nodes);
  const selected = useProject((state) => state.selected);
  if (!nodes) return null;
  const rows = childrenOf(nodes, scopeOf(nodes, selected));

  return (
    <section className="outline" aria-label="Outliner">
      <ScopeBar />
      <table>
        <thead>
          <tr>
            <th>Title</th>
            <th>Synopsis</th>
            <th>Label</th>
            <th>Status</th>
            <th>Keywords</th>
            <th className="number">Words</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((node) => (
            <tr
              key={node.id}
              className={node.id === selected ? "selected" : ""}
              onClick={() => void useProject.getState().select(node.id)}
            >
              <td>
                <button
                  type="button"
                  className="quiet outline-title"
                  onClick={() => openNode(node)}
                >
                  {node.title}
                </button>
              </td>
              <td>
                <SynopsisField node={node} label={`Synopsis of ${node.title}`} rows={2} />
              </td>
              <td>
                <DefinitionField node={node} label={`Label of ${node.title}`} kind="label" />
              </td>
              <td>
                <DefinitionField node={node} label={`Status of ${node.title}`} kind="status" />
              </td>
              <td>
                <KeywordsField node={node} label={`Keywords of ${node.title}`} />
              </td>
              <td className="number">{node.words.toLocaleString()}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {rows.length === 0 && <p className="empty">This folder is empty.</p>}
    </section>
  );
}
