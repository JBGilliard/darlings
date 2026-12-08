import {
  type DragEvent,
  type KeyboardEvent,
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { MANUSCRIPT, type NodeView } from "../api";
import { useProject } from "../stores/project";
import { type DropPlace, destination, type Row, visibleRows } from "../tree";

/** The height of a row in pixels. The binder draws only the rows that are in view, so this is fixed. */
const ROW_HEIGHT = 28;
const OVERSCAN = 12;

interface DropMark {
  over: string;
  place: DropPlace;
}

function placeFor(event: DragEvent<HTMLElement>, node: NodeView): DropPlace {
  const box = event.currentTarget.getBoundingClientRect();
  const fraction = (event.clientY - box.top) / box.height;
  if (node.kind === "folder")
    return fraction < 0.25 ? "before" : fraction > 0.75 ? "after" : "inside";
  return fraction < 0.5 ? "before" : "after";
}

/** The tree of scenes and folders, with the graveyard below it. */
export function Binder() {
  const overview = useProject((state) => state.overview);
  const selected = useProject((state) => state.selected);
  const expanded = useProject((state) => state.expanded);
  const renaming = useProject((state) => state.renaming);
  const dragging = useRef<string | null>(null);
  const [mark, setMark] = useState<DropMark | null>(null);
  const [graveyardOpen, setGraveyardOpen] = useState(false);
  const tree = useRef<HTMLDivElement>(null);
  const [view, setView] = useState({ top: 0, height: 600 });

  const nodes = overview?.nodes;
  const rows = useMemo(() => (nodes ? visibleRows(nodes, expanded) : []), [nodes, expanded]);

  const measure = useCallback(() => {
    const element = tree.current;
    if (element) setView({ top: element.scrollTop, height: element.clientHeight });
  }, []);

  useLayoutEffect(() => {
    const element = tree.current;
    if (!element) return;
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, [measure]);

  // Keeps the selected row in view when it changes from the keyboard or from another part of the window.
  useEffect(() => {
    const element = tree.current;
    const at = rows.findIndex((row) => row.node.id === selected);
    if (!element || at < 0) return;
    const top = at * ROW_HEIGHT;
    if (top < element.scrollTop) element.scrollTop = top;
    else if (top + ROW_HEIGHT > element.scrollTop + element.clientHeight) {
      element.scrollTop = top + ROW_HEIGHT - element.clientHeight;
    }
  }, [selected, rows]);

  if (!overview) return null;
  const first = Math.max(0, Math.floor(view.top / ROW_HEIGHT) - OVERSCAN);
  const last = Math.min(rows.length, Math.ceil((view.top + view.height) / ROW_HEIGHT) + OVERSCAN);
  const store = useProject.getState();

  const dropOn = (event: DragEvent<HTMLElement>, over: string, place: DropPlace) => {
    event.preventDefault();
    const moving = dragging.current;
    dragging.current = null;
    setMark(null);
    if (!moving) return;
    const target = destination(overview.nodes, moving, over, place);
    if (target) void store.move(moving, target);
  };

  const overRow = (event: DragEvent<HTMLElement>, node: NodeView) => {
    const moving = dragging.current;
    if (!moving) return;
    const place = placeFor(event, node);
    if (!destination(overview.nodes, moving, node.id, place)) return;
    event.preventDefault();
    if (mark?.over !== node.id || mark.place !== place) setMark({ over: node.id, place });
  };

  const onKey = (event: KeyboardEvent<HTMLElement>, index: number) => {
    const row = rows[index];
    if (!row || renaming) return;
    const go = (target: Row | undefined) => {
      if (!target) return;
      event.preventDefault();
      void store.select(target.node.id);
      requestAnimationFrame(() =>
        tree.current?.querySelector<HTMLElement>(`[data-id="${target.node.id}"]`)?.focus(),
      );
    };
    switch (event.key) {
      case "ArrowDown":
        go(rows[index + 1]);
        break;
      case "ArrowUp":
        go(rows[index - 1]);
        break;
      case "ArrowRight":
        if (row.node.kind === "folder" && !row.open) store.toggle(row.node.id);
        break;
      case "ArrowLeft":
        if (row.open) store.toggle(row.node.id);
        break;
      case "F2":
        event.preventDefault();
        store.startRenaming(row.node.id);
        break;
      case "Delete":
        event.preventDefault();
        void store.cut(row.node.id);
        break;
      default:
    }
  };

  return (
    <nav className="binder" aria-label="Binder">
      <header>
        <h2>{overview.title}</h2>
        <span className="binder-actions">
          <button
            type="button"
            className="quiet"
            title="New scene (Ctrl+N)"
            onClick={() => void store.add("scene")}
          >
            + Scene
          </button>
          <button
            type="button"
            className="quiet"
            title="New folder (Ctrl+Shift+N)"
            onClick={() => void store.add("folder")}
          >
            + Folder
          </button>
        </span>
      </header>

      <div
        ref={tree}
        className="tree"
        role="tree"
        style={{
          paddingTop: first * ROW_HEIGHT,
          paddingBottom: (rows.length - last) * ROW_HEIGHT + 32,
        }}
        onScroll={measure}
        onDragOver={(event) => {
          if (dragging.current && event.target === event.currentTarget) event.preventDefault();
        }}
        onDrop={(event) => {
          if (event.target !== event.currentTarget) return;
          event.preventDefault();
          const moving = dragging.current;
          dragging.current = null;
          setMark(null);
          if (moving) void store.move(moving, { parent: MANUSCRIPT, index: null });
        }}
      >
        {rows.slice(first, last).map((row, offset) => {
          const index = first + offset;
          return (
            <div
              key={row.node.id}
              data-id={row.node.id}
              role="treeitem"
              aria-selected={selected === row.node.id}
              aria-expanded={row.node.kind === "folder" ? row.open : undefined}
              tabIndex={selected === row.node.id || (selected === null && index === 0) ? 0 : -1}
              draggable={renaming !== row.node.id}
              className={[
                "row",
                row.node.kind,
                selected === row.node.id ? "selected" : "",
                mark?.over === row.node.id ? `drop-${mark.place}` : "",
              ].join(" ")}
              style={{ paddingLeft: `${0.5 + row.depth * 1.1}rem` }}
              onClick={() => {
                if (row.node.kind === "folder") store.toggle(row.node.id);
                void store.select(row.node.id);
              }}
              onDoubleClick={() => store.startRenaming(row.node.id)}
              onKeyDown={(event) => onKey(event, index)}
              onDragStart={(event) => {
                dragging.current = row.node.id;
                event.dataTransfer.effectAllowed = "move";
                event.dataTransfer.setData("text/plain", row.node.title);
              }}
              onDragEnd={() => {
                dragging.current = null;
                setMark(null);
              }}
              onDragOver={(event) => overRow(event, row.node)}
              onDragLeave={() => setMark(null)}
              onDrop={(event) => dropOn(event, row.node.id, placeFor(event, row.node))}
            >
              <span className="twist" aria-hidden="true">
                {row.node.kind === "folder" ? (row.open ? "▾" : "▸") : ""}
              </span>
              {renaming === row.node.id ? (
                <RenameInput node={row.node} />
              ) : (
                <span className="title">{row.node.title}</span>
              )}
              <span className="words">{row.node.words.toLocaleString()}</span>
              <button
                type="button"
                className="quiet cut"
                title="Move to the graveyard (Delete)"
                onClick={(event) => {
                  event.stopPropagation();
                  void store.cut(row.node.id);
                }}
              >
                ×
              </button>
            </div>
          );
        })}
        {rows.length === 0 && (
          <p className="empty">No scenes yet. Press Ctrl+N to write the first one.</p>
        )}
      </div>

      <section className="graveyard">
        <button
          type="button"
          className="graveyard-toggle"
          aria-expanded={graveyardOpen}
          onClick={() => setGraveyardOpen(!graveyardOpen)}
        >
          {graveyardOpen ? "▾" : "▸"} Graveyard ({overview.graveyard.length})
        </button>
        {graveyardOpen && (
          <ul>
            {overview.graveyard.map((record) => (
              <li key={record.id}>
                <span className="record-title">{record.title}</span>
                {record.restorable && (
                  <button
                    type="button"
                    className="quiet"
                    onClick={() => void store.restore(record.id)}
                  >
                    Restore
                  </button>
                )}
              </li>
            ))}
            {overview.graveyard.length === 0 && <li className="empty">Nothing was cut.</li>}
          </ul>
        )}
      </section>
    </nav>
  );
}

function RenameInput({ node }: { node: NodeView }) {
  const done = useRef(false);
  const field = useRef<HTMLInputElement>(null);
  useEffect(() => {
    field.current?.focus();
    field.current?.select();
  }, []);
  const finish = (title: string | null) => {
    if (done.current) return;
    done.current = true;
    const store = useProject.getState();
    if (title === null) store.startRenaming(null);
    else void store.rename(node.id, title);
  };
  return (
    <input
      className="rename"
      defaultValue={node.title}
      aria-label="Title"
      ref={field}
      onClick={(event) => event.stopPropagation()}
      onDoubleClick={(event) => event.stopPropagation()}
      onKeyDown={(event) => {
        event.stopPropagation();
        if (event.key === "Enter") finish(event.currentTarget.value);
        else if (event.key === "Escape") finish(null);
      }}
      onBlur={(event) => finish(event.currentTarget.value)}
    />
  );
}
