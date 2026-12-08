import type { NodeView } from "../api";
import { useProject } from "../stores/project";
import { childrenOf, scopeOf } from "../tree";
import { DefinitionField, KeywordsField, SynopsisField } from "./fields";
import { openNode } from "./openNode";
import { ScopeBar } from "./ScopeBar";

/** The scenes and folders of one folder as cards. */
export function Corkboard() {
  const nodes = useProject((state) => state.overview?.nodes);
  const selected = useProject((state) => state.selected);
  if (!nodes) return null;
  const cards = childrenOf(nodes, scopeOf(nodes, selected));

  return (
    <section className="board" aria-label="Corkboard">
      <ScopeBar />
      <div className="cards">
        {cards.map((node) => (
          <Card key={node.id} node={node} selected={node.id === selected} />
        ))}
        {cards.length === 0 && <p className="empty">This folder is empty.</p>}
      </div>
    </section>
  );
}

function Card({ node, selected }: { node: NodeView; selected: boolean }) {
  const labelColor = useProject(
    (state) => state.overview?.labels.find((label) => label.key === node.label)?.color ?? null,
  );
  return (
    <article
      className={`card ${node.kind}${selected ? " selected" : ""}`}
      style={labelColor ? { borderTopColor: labelColor } : undefined}
    >
      <header>
        <h3>
          <button
            type="button"
            className="quiet card-title"
            onClick={() => void useProject.getState().select(node.id)}
          >
            {node.title}
          </button>
        </h3>
        <span className="words">{node.words.toLocaleString()}</span>
      </header>
      <SynopsisField node={node} label={`Synopsis of ${node.title}`} rows={4} />
      <div className="card-fields">
        <DefinitionField node={node} label={`Label of ${node.title}`} kind="label" />
        <DefinitionField node={node} label={`Status of ${node.title}`} kind="status" />
      </div>
      <KeywordsField node={node} label={`Keywords of ${node.title}`} />
      <button type="button" className="quiet open" onClick={() => openNode(node)}>
        {node.kind === "folder" ? "Open folder" : "Write"}
      </button>
    </article>
  );
}
