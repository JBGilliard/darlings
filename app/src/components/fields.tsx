import { useEffect, useState } from "react";
import type { DefinitionView, NodeView } from "../api";
import { useProject } from "../stores/project";

/** The name that the user sees for the key of a label, a status or a keyword. */
export function nameOf(definitions: DefinitionView[], key: string | null): string {
  return definitions.find((definition) => definition.key === key)?.name ?? key ?? "";
}

/** The suggestions of the label, status and keyword fields. Render once in the window. */
export function Suggestions() {
  const overview = useProject((state) => state.overview);
  if (!overview) return null;
  return (
    <>
      <datalist id="labels">
        {overview.labels.map((definition) => (
          <option key={definition.key} value={definition.name} />
        ))}
      </datalist>
      <datalist id="statuses">
        {overview.statuses.map((definition) => (
          <option key={definition.key} value={definition.name} />
        ))}
      </datalist>
      <datalist id="keywords">
        {overview.keywords.map((definition) => (
          <option key={definition.key} value={definition.name} />
        ))}
      </datalist>
    </>
  );
}

/**
 * A text that the writer edits and that goes to the project when the field loses
 * focus. The text of the project replaces the draft whenever it changes.
 */
function useDraft(saved: string): [string, (text: string) => void] {
  const [draft, setDraft] = useState(saved);
  useEffect(() => setDraft(saved), [saved]);
  return [draft, setDraft];
}

interface FieldProps {
  node: NodeView;
  id?: string;
  label: string;
}

export function SynopsisField({ node, id, label, rows = 3 }: FieldProps & { rows?: number }) {
  const [draft, setDraft] = useDraft(node.synopsis);
  return (
    <textarea
      id={id}
      aria-label={label}
      rows={rows}
      value={draft}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={() =>
        draft !== node.synopsis && void useProject.getState().setSynopsis(node.id, draft)
      }
    />
  );
}

export function DefinitionField({
  node,
  id,
  label,
  kind,
}: FieldProps & { kind: "label" | "status" }) {
  const overview = useProject((state) => state.overview);
  const definitions = (kind === "label" ? overview?.labels : overview?.statuses) ?? [];
  const saved = nameOf(definitions, kind === "label" ? node.label : node.status);
  const [draft, setDraft] = useDraft(saved);
  return (
    <input
      id={id}
      aria-label={label}
      list={kind === "label" ? "labels" : "statuses"}
      value={draft}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={() =>
        draft.trim() !== saved && void useProject.getState().setDefinition(node.id, kind, draft)
      }
    />
  );
}

/** Keywords as a list that is separated by commas. */
export function KeywordsField({ node, id, label }: FieldProps) {
  const overview = useProject((state) => state.overview);
  const saved = node.keywords.map((key) => nameOf(overview?.keywords ?? [], key)).join(", ");
  const [draft, setDraft] = useDraft(saved);
  return (
    <input
      id={id}
      aria-label={label}
      list="keywords"
      value={draft}
      placeholder="Separate with commas"
      onChange={(event) => setDraft(event.target.value)}
      onBlur={() => {
        const names = draft
          .split(",")
          .map((name) => name.trim())
          .filter((name) => name !== "");
        if (names.join(", ") !== saved) void useProject.getState().setKeywords(node.id, names);
      }}
    />
  );
}
