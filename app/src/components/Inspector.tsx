import { useEffect, useState } from "react";
import { api, type DefinitionKind, type DefinitionView, type NodeView } from "../api";
import { useProject } from "../stores/project";

/** The details of the selected scene or folder. */
export function Inspector() {
  const overview = useProject((state) => state.overview);
  const selected = useProject((state) => state.selected);
  const node = overview?.nodes.find((candidate) => candidate.id === selected);
  if (!overview || !node) {
    return (
      <aside className="inspector" aria-label="Inspector">
        <p className="empty">Select a scene to see its details.</p>
      </aside>
    );
  }
  return (
    <aside className="inspector" aria-label="Inspector">
      <Details key={node.id} node={node} />
    </aside>
  );
}

function nameOf(definitions: DefinitionView[], key: string | null): string {
  return definitions.find((definition) => definition.key === key)?.name ?? key ?? "";
}

function Details({ node }: { node: NodeView }) {
  const overview = useProject((state) => state.overview);
  const [synopsis, setSynopsis] = useState(node.synopsis);
  const [label, setLabel] = useState("");
  const [status, setStatus] = useState("");
  const [keyword, setKeyword] = useState("");
  const [notes, setNotes] = useState<string | null>(null);

  useEffect(() => {
    setLabel(nameOf(overview?.labels ?? [], node.label));
    setStatus(nameOf(overview?.statuses ?? [], node.status));
  }, [overview?.labels, overview?.statuses, node.label, node.status]);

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

  if (!overview) return null;
  const store = useProject.getState();

  const attributes = (
    change: Partial<{
      synopsis: string;
      label: string | null;
      status: string | null;
      keywords: string[];
    }>,
  ) =>
    store.updateAttributes(node.id, {
      synopsis: node.synopsis,
      label: node.label,
      status: node.status,
      keywords: node.keywords,
      ...change,
    });

  /** The key of a definition with this name. A name that does not exist yet is defined. */
  const keyFor = async (kind: DefinitionKind, definitions: DefinitionView[], name: string) => {
    const trimmed = name.trim();
    if (trimmed === "") return null;
    const known = definitions.find(
      (definition) => definition.name.toLowerCase() === trimmed.toLowerCase(),
    );
    return known ? known.key : store.define(kind, trimmed);
  };

  return (
    <div className="details">
      <h2>{node.title}</h2>

      <label htmlFor="synopsis">Synopsis</label>
      <textarea
        id="synopsis"
        rows={4}
        value={synopsis}
        onChange={(event) => setSynopsis(event.target.value)}
        onBlur={() => synopsis !== node.synopsis && void attributes({ synopsis })}
      />

      <label htmlFor="label">Label</label>
      <input
        id="label"
        list="labels"
        value={label}
        onChange={(event) => setLabel(event.target.value)}
        onBlur={async () => {
          const key = await keyFor("label", overview.labels, label);
          if (key !== node.label) await attributes({ label: key });
        }}
      />
      <datalist id="labels">
        {overview.labels.map((definition) => (
          <option key={definition.key} value={definition.name} />
        ))}
      </datalist>

      <label htmlFor="status">Status</label>
      <input
        id="status"
        list="statuses"
        value={status}
        onChange={(event) => setStatus(event.target.value)}
        onBlur={async () => {
          const key = await keyFor("status", overview.statuses, status);
          if (key !== node.status) await attributes({ status: key });
        }}
      />
      <datalist id="statuses">
        {overview.statuses.map((definition) => (
          <option key={definition.key} value={definition.name} />
        ))}
      </datalist>

      <label htmlFor="keyword">Keywords</label>
      <ul className="chips">
        {node.keywords.map((key) => (
          <li key={key}>
            {nameOf(overview.keywords, key)}
            <button
              type="button"
              className="quiet"
              aria-label={`Remove ${nameOf(overview.keywords, key)}`}
              onClick={() =>
                void attributes({ keywords: node.keywords.filter((other) => other !== key) })
              }
            >
              ×
            </button>
          </li>
        ))}
      </ul>
      <input
        id="keyword"
        list="keywords"
        value={keyword}
        placeholder="Add a keyword"
        onChange={(event) => setKeyword(event.target.value)}
        onKeyDown={async (event) => {
          if (event.key !== "Enter") return;
          event.preventDefault();
          const key = await keyFor("keyword", overview.keywords, keyword);
          setKeyword("");
          if (key && !node.keywords.includes(key))
            await attributes({ keywords: [...node.keywords, key] });
        }}
      />
      <datalist id="keywords">
        {overview.keywords.map((definition) => (
          <option key={definition.key} value={definition.name} />
        ))}
      </datalist>

      <label htmlFor="notes">Notes</label>
      <textarea
        id="notes"
        rows={8}
        value={notes ?? ""}
        disabled={notes === null}
        onChange={(event) => setNotes(event.target.value)}
        onBlur={() => notes !== null && void store.setNotes(node.id, notes)}
      />
    </div>
  );
}
