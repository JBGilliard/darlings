/** The calls to the Rust side. No other file talks to Tauri about a project. */

import { invoke } from "@tauri-apps/api/core";

export type NodeKind = "scene" | "folder" | "file";

export interface NodeView {
  id: string;
  kind: NodeKind;
  parent: string;
  title: string;
  words: number;
  synopsis: string;
  label: string | null;
  status: string | null;
  keywords: string[];
  has_notes: boolean;
}

export interface RecordView {
  id: string;
  kind: "scene" | "folder" | "file" | "passage";
  title: string;
  cut_at: string;
  restorable: boolean;
}

export interface DefinitionView {
  key: string;
  name: string;
  color: string | null;
}

export interface Targets {
  words: number | null;
  session_words: number | null;
}

export interface Overview {
  id: string;
  title: string;
  root: string;
  targets: Targets;
  totals: { manuscript: number; session: number };
  nodes: NodeView[];
  graveyard: RecordView[];
  labels: DefinitionView[];
  statuses: DefinitionView[];
  keywords: DefinitionView[];
  problems: { code: string; message: string; path: string | null }[];
}

export interface SaveOutcome {
  changed: boolean;
  scene_words: number;
  manuscript_words: number;
  session_words: number;
}

export interface RecentProject {
  path: string;
  title: string;
}

export interface Attributes {
  synopsis: string;
  label: string | null;
  status: string | null;
  keywords: string[];
}

export type DefinitionKind = "label" | "status" | "keyword";

/** The root nodes of the binder have these IDs as parents. */
export const MANUSCRIPT = "manuscript";
export const RESEARCH = "research";

export interface CommandError {
  code: string;
  message: string;
}

export function errorMessage(error: unknown): string {
  if (typeof error === "object" && error !== null && "message" in error) {
    return String((error as { message: unknown }).message);
  }
  return String(error);
}

export const api = {
  startupProject: () => invoke<string | null>("startup_project"),
  recentProjects: () => invoke<RecentProject[]>("recent_projects"),
  forgetProject: (path: string) => invoke<void>("forget_project", { path }),
  createProject: (parent: string, title: string) =>
    invoke<Overview>("create_project", { parent, title }),
  openProject: (path: string) => invoke<Overview>("open_project", { path }),
  closeProject: () => invoke<void>("close_project"),
  overview: () => invoke<Overview>("overview"),
  scene: (id: string) => invoke<{ id: string; body: string }>("scene", { id }),
  saveScene: (id: string, text: string) => invoke<SaveOutcome>("save_scene", { id, text }),
  addScene: (title: string, parent: string, index: number | null) =>
    invoke<[string, Overview]>("add_scene", { title, parent, index }),
  addFolder: (title: string, parent: string, index: number | null) =>
    invoke<[string, Overview]>("add_folder", { title, parent, index }),
  renameNode: (id: string, title: string) => invoke<Overview>("rename_node", { id, title }),
  moveNode: (id: string, parent: string, index: number | null) =>
    invoke<Overview>("move_node", { id, parent, index }),
  cutNode: (id: string) => invoke<Overview>("cut_node", { id }),
  restoreNode: (id: string) => invoke<Overview>("restore_node", { id }),
  updateAttributes: (id: string, input: Attributes) =>
    invoke<Overview>("update_attributes", { id, input }),
  notes: (id: string) => invoke<string>("notes", { id }),
  setNotes: (id: string, text: string) => invoke<Overview>("set_notes", { id, text }),
  setTargets: (words: number | null, sessionWords: number | null) =>
    invoke<Overview>("set_targets", { words, sessionWords }),
  define: (kind: DefinitionKind, name: string) =>
    invoke<[string, Overview]>("define", { kind, name }),
};
