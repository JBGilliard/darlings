import type { NodeView } from "../api";
import { useInterface } from "../stores/interface";
import { useProject } from "../stores/project";

/** Goes into a folder, or to the editor for a scene. */
export function openNode(node: NodeView): void {
  void useProject.getState().select(node.id);
  if (node.kind === "scene") useInterface.getState().setView("write");
}
