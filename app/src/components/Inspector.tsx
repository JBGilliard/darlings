import { useEffect, useState } from "react";
import { api, type NodeView } from "../api";
import { useProject } from "../stores/project";
import { DefinitionField, KeywordsField, SynopsisField } from "./fields";

/** The details of the selected scene or folder. */
export function Inspector() {
  const node = useProject((state) =>
    state.overview?.nodes.find((entry) => entry.id === state.selected),
  );
  return (
    <aside className="inspector" aria-label="Inspector">
      {node ? (
        <Details key={node.id} node={node} />
      ) : (
        <p className="empty">Select a scene to see its details.</p>
      )}
    </aside>
  );
}

function Details({ node }: { node: NodeView }) {
  const [notes, setNotes] = useState<string | null>(null);

  useEffect(() => {
    let current = true;
    api
      .notes(node.id)
      .then((text) => current && setNotes(text))
      .catch(() => current && setNotes(""));
    return () => {
      current = false;
    };
  }, [node.id]);

  return (
    <div className="details">
      <h2>{node.title}</h2>

      <label htmlFor="synopsis">Synopsis</label>
      <SynopsisField node={node} id="synopsis" label="Synopsis" rows={4} />

      <label htmlFor="label">Label</label>
      <DefinitionField node={node} id="label" label="Label" kind="label" />

      <label htmlFor="status">Status</label>
      <DefinitionField node={node} id="status" label="Status" kind="status" />

      <label htmlFor="keywords-field">Keywords</label>
      <KeywordsField node={node} id="keywords-field" label="Keywords" />

      <label htmlFor="notes">Notes</label>
      <textarea
        id="notes"
        rows={8}
        value={notes ?? ""}
        disabled={notes === null}
        onChange={(event) => setNotes(event.target.value)}
        onBlur={() => notes !== null && void useProject.getState().setNotes(node.id, notes)}
      />
    </div>
  );
}
