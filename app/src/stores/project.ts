/** The open project: the binder, the selection and the state of saving. */

import { create } from "zustand";
import {
  type Attributes,
  api,
  type DefinitionKind,
  errorMessage,
  MANUSCRIPT,
  type NodeView,
  type Overview,
} from "../api";
import { Autosave, type SaveState } from "../autosave";
import { type Destination, insertionPoint, sceneOrder } from "../tree";

interface ProjectState {
  overview: Overview | null;
  selected: string | null;
  expanded: ReadonlySet<string>;
  saveState: SaveState;
  /** The words of the selected scene as the editor holds them now. */
  liveWords: number | null;
  /** The node that the binder is renaming. */
  renaming: string | null;
  notice: string | null;

  open: (path: string) => Promise<boolean>;
  create: (parent: string, title: string) => Promise<boolean>;
  close: () => Promise<void>;
  select: (id: string | null) => Promise<void>;
  step: (direction: 1 | -1) => Promise<void>;
  toggle: (id: string) => void;
  startRenaming: (id: string | null) => void;
  add: (kind: "scene" | "folder") => Promise<void>;
  rename: (id: string, title: string) => Promise<void>;
  move: (id: string, destination: Destination) => Promise<void>;
  cut: (id: string) => Promise<void>;
  restore: (id: string) => Promise<void>;
  updateAttributes: (id: string, input: Attributes) => Promise<void>;
  define: (kind: DefinitionKind, name: string) => Promise<string | null>;
  setTargets: (words: number | null, sessionWords: number | null) => Promise<void>;
  setNotes: (id: string, text: string) => Promise<void>;
  /** Called by the editor after a change of its text. */
  changed: (id: string, read: () => string, words: number) => void;
  setLiveWords: (words: number | null) => void;
  flush: () => Promise<void>;
  dismissNotice: () => void;
}

/** Adds a change of words to a scene and to the folders above it. */
function withWords(nodes: NodeView[], id: string, words: number): NodeView[] {
  const target = nodes.find((node) => node.id === id);
  if (!target || target.words === words) return nodes;
  const change = words - target.words;
  const above = new Set<string>([id]);
  const parents = new Map(nodes.map((node) => [node.id, node.parent]));
  for (let parent = parents.get(id); parent !== undefined; parent = parents.get(parent)) {
    above.add(parent);
  }
  return nodes.map((node) => (above.has(node.id) ? { ...node, words: node.words + change } : node));
}

export const useProject = create<ProjectState>((set, get) => {
  const autosave = new Autosave({
    write: (id, text) => api.saveScene(id, text),
    onState: (saveState, error) =>
      set({
        saveState,
        ...(error ? { notice: `The scene was not saved. ${errorMessage(error)}` } : {}),
      }),
    onSaved: (id, outcome) =>
      set((state) => {
        if (!state.overview) return {};
        return {
          overview: {
            ...state.overview,
            totals: { manuscript: outcome.manuscript_words, session: outcome.session_words },
            nodes: withWords(state.overview.nodes, id, outcome.scene_words),
          },
        };
      }),
  });

  const fail = (error: unknown) => set({ notice: errorMessage(error) });

  /** Runs a call that gives a new overview. */
  const apply = async (call: () => Promise<Overview>) => {
    try {
      set({ overview: await call() });
    } catch (error) {
      fail(error);
    }
  };

  const start = (overview: Overview) => {
    const first = sceneOrder(overview.nodes)[0] ?? null;
    const parents = new Map(overview.nodes.map((node) => [node.id, node.parent]));
    const expanded = new Set<string>();
    for (
      let parent = first ? parents.get(first) : undefined;
      parent !== undefined;
      parent = parents.get(parent)
    ) {
      expanded.add(parent);
    }
    set({
      overview,
      selected: first,
      expanded,
      saveState: "saved",
      liveWords: null,
      renaming: null,
      notice: null,
    });
  };

  return {
    overview: null,
    selected: null,
    expanded: new Set(),
    saveState: "saved",
    liveWords: null,
    renaming: null,
    notice: null,

    open: async (path) => {
      try {
        await autosave.flush();
        start(await api.openProject(path));
        return true;
      } catch (error) {
        fail(error);
        return false;
      }
    },

    create: async (parent, title) => {
      try {
        await autosave.flush();
        start(await api.createProject(parent, title));
        return true;
      } catch (error) {
        fail(error);
        return false;
      }
    },

    close: async () => {
      await autosave.flush();
      await api.closeProject().catch(fail);
      set({ overview: null, selected: null, liveWords: null, renaming: null });
    },

    select: async (id) => {
      if (get().selected === id) return;
      await autosave.flush();
      set({ selected: id, liveWords: null });
    },

    step: async (direction) => {
      const { overview, selected } = get();
      if (!overview) return;
      const order = sceneOrder(overview.nodes);
      const at = selected ? order.indexOf(selected) : -1;
      const next = order[at < 0 ? (direction === 1 ? 0 : order.length - 1) : at + direction];
      if (next === undefined) return;
      const parents = new Map(overview.nodes.map((node) => [node.id, node.parent]));
      const expanded = new Set(get().expanded);
      for (let parent = parents.get(next); parent !== undefined; parent = parents.get(parent)) {
        expanded.add(parent);
      }
      set({ expanded });
      await get().select(next);
    },

    toggle: (id) =>
      set((state) => {
        const expanded = new Set(state.expanded);
        if (!expanded.delete(id)) expanded.add(id);
        return { expanded };
      }),

    startRenaming: (renaming) => set({ renaming }),

    add: async (kind) => {
      const { overview, selected } = get();
      if (!overview) return;
      const where = insertionPoint(overview.nodes, selected);
      // A new node goes inside a selected folder, which is more useful than after it.
      const selectedNode = overview.nodes.find((node) => node.id === selected);
      const inside: Destination =
        selectedNode?.kind === "folder" ? { parent: selectedNode.id, index: null } : where;
      try {
        await autosave.flush();
        const title = kind === "scene" ? "Untitled scene" : "Untitled folder";
        const [id, next] =
          kind === "scene"
            ? await api.addScene(title, inside.parent, inside.index)
            : await api.addFolder(title, inside.parent, inside.index);
        const expanded = new Set(get().expanded);
        if (inside.parent !== MANUSCRIPT) expanded.add(inside.parent);
        set({ overview: next, selected: id, expanded, renaming: id, liveWords: null });
      } catch (error) {
        fail(error);
      }
    },

    rename: async (id, title) => {
      set({ renaming: null });
      const current = get().overview?.nodes.find((node) => node.id === id);
      if (!current || current.title === title.trim() || title.trim() === "") return;
      await apply(() => api.renameNode(id, title.trim()));
    },

    move: async (id, destination) => {
      await autosave.flush();
      await apply(() => api.moveNode(id, destination.parent, destination.index));
      if (destination.parent !== MANUSCRIPT) {
        set((state) => ({ expanded: new Set(state.expanded).add(destination.parent) }));
      }
    },

    cut: async (id) => {
      await autosave.flush();
      const { overview, selected } = get();
      if (!overview) return;
      const order = sceneOrder(overview.nodes);
      await apply(() => api.cutNode(id));
      const after = get().overview;
      if (after && selected && !after.nodes.some((node) => node.id === selected)) {
        const at = order.indexOf(selected);
        const remaining = sceneOrder(after.nodes);
        set({
          selected: remaining[Math.min(Math.max(at, 0), remaining.length - 1)] ?? null,
          liveWords: null,
        });
      }
    },

    restore: async (id) => {
      await apply(() => api.restoreNode(id));
    },

    updateAttributes: async (id, input) => {
      await apply(() => api.updateAttributes(id, input));
    },

    define: async (kind, name) => {
      try {
        const [key, overview] = await api.define(kind, name);
        set({ overview });
        return key;
      } catch (error) {
        fail(error);
        return null;
      }
    },

    setTargets: async (words, sessionWords) => {
      await apply(() => api.setTargets(words, sessionWords));
    },

    changed: (id, read, words) => {
      set({ liveWords: words });
      autosave.schedule(id, read);
    },

    setNotes: async (id, text) => {
      await apply(() => api.setNotes(id, text));
    },

    setLiveWords: (liveWords) => set({ liveWords }),

    flush: () => autosave.flush(),

    dismissNotice: () => set({ notice: null }),
  };
});
