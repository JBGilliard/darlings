/** Pure functions over the flat list of binder nodes that the Rust side sends. */

import { MANUSCRIPT, type NodeView } from "./api";

export interface Row {
  node: NodeView;
  depth: number;
  open: boolean;
  hasChildren: boolean;
}

export type DropPlace = "before" | "inside" | "after";

export interface Destination {
  parent: string;
  /** The place among the siblings, not counting the moved node. `null` is last. */
  index: number | null;
}

export function childrenOf(nodes: NodeView[], parent: string): NodeView[] {
  return nodes.filter((node) => node.parent === parent);
}

/** The rows of the binder that the user sees, from the top of the manuscript. */
export function visibleRows(nodes: NodeView[], expanded: ReadonlySet<string>): Row[] {
  const byParent = new Map<string, NodeView[]>();
  for (const node of nodes) {
    const list = byParent.get(node.parent);
    if (list) list.push(node);
    else byParent.set(node.parent, [node]);
  }
  const rows: Row[] = [];
  const walk = (parent: string, depth: number) => {
    for (const node of byParent.get(parent) ?? []) {
      const children = byParent.get(node.id) ?? [];
      const open = node.kind === "folder" && expanded.has(node.id);
      rows.push({ node, depth, open, hasChildren: children.length > 0 });
      if (open) walk(node.id, depth + 1);
    }
  };
  walk(MANUSCRIPT, 0);
  return rows;
}

/** The folders and scenes of the manuscript in reading order, each folder before its children. */
export function readingOrder(nodes: NodeView[]): NodeView[] {
  const byParent = new Map<string, NodeView[]>();
  for (const node of nodes) {
    const list = byParent.get(node.parent);
    if (list) list.push(node);
    else byParent.set(node.parent, [node]);
  }
  const ordered: NodeView[] = [];
  const walk = (parent: string) => {
    for (const node of byParent.get(parent) ?? []) {
      if (node.kind === "scene") ordered.push(node);
      else if (node.kind === "folder") {
        ordered.push(node);
        walk(node.id);
      }
    }
  };
  walk(MANUSCRIPT);
  return ordered;
}

/** The scenes of the manuscript in reading order. */
export function sceneOrder(nodes: NodeView[]): string[] {
  return readingOrder(nodes)
    .filter((node) => node.kind === "scene")
    .map((node) => node.id);
}

/** True if `id` is `ancestor` or lies below it. */
export function isWithin(nodes: NodeView[], id: string, ancestor: string): boolean {
  const parents = new Map(nodes.map((node) => [node.id, node.parent]));
  let current: string | undefined = id;
  for (let steps = 0; current !== undefined && steps <= nodes.length; steps += 1) {
    if (current === ancestor) return true;
    current = parents.get(current);
  }
  return false;
}

/**
 * Where a node goes when it is dropped on another node, or `null` if the drop
 * is not allowed: a node cannot go into itself or into its own descendants.
 */
export function destination(
  nodes: NodeView[],
  moving: string,
  over: string,
  place: DropPlace,
): Destination | null {
  const target = nodes.find((node) => node.id === over);
  if (!target || isWithin(nodes, over, moving)) return null;
  if (place === "inside") {
    return target.kind === "folder" ? { parent: target.id, index: null } : null;
  }
  const siblings = childrenOf(nodes, target.parent).filter((node) => node.id !== moving);
  const position = siblings.findIndex((node) => node.id === over);
  return { parent: target.parent, index: place === "before" ? position : position + 1 };
}

/** The position of a new node that follows the selected node, or the end of the manuscript. */
export function insertionPoint(nodes: NodeView[], selected: string | null): Destination {
  const current = nodes.find((node) => node.id === selected);
  if (!current) return { parent: MANUSCRIPT, index: null };
  const siblings = childrenOf(nodes, current.parent);
  return {
    parent: current.parent,
    index: siblings.findIndex((node) => node.id === current.id) + 1,
  };
}

/** Words of a node and its descendants are computed by the Rust side; the folder total is on the node. */
export function wordsOf(nodes: NodeView[], id: string | null): number {
  return nodes.find((node) => node.id === id)?.words ?? 0;
}

/**
 * The binder after a move, as the Rust side will answer it. The window shows
 * this at once, and replaces it with the answer when that arrives. Only the
 * order of the nodes with one parent matters, so the moved node goes in front
 * of the sibling that it must precede, or after the last sibling.
 */
export function applyMove(nodes: NodeView[], moving: string, to: Destination): NodeView[] {
  const node = nodes.find((candidate) => candidate.id === moving);
  if (!node) return nodes;
  const rest = nodes.filter((candidate) => candidate.id !== moving);
  const moved = { ...node, parent: to.parent };
  const siblings = rest.filter((candidate) => candidate.parent === to.parent);
  const before = to.index === null ? undefined : siblings[to.index];
  if (before) {
    const at = rest.indexOf(before);
    return [...rest.slice(0, at), moved, ...rest.slice(at)];
  }
  const lastSibling = siblings[siblings.length - 1];
  const at = lastSibling ? rest.indexOf(lastSibling) + 1 : rest.length;
  return [...rest.slice(0, at), moved, ...rest.slice(at)];
}

/**
 * The folder whose children the corkboard and the outliner show: the selected
 * folder, the folder of the selected scene, or the manuscript.
 */
export function scopeOf(nodes: NodeView[], selected: string | null): string {
  const current = nodes.find((node) => node.id === selected);
  if (!current) return MANUSCRIPT;
  return current.kind === "folder" ? current.id : current.parent;
}
