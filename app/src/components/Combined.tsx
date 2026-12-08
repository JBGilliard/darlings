import { useEffect, useRef, useState } from "react";
import type { NodeView } from "../api";
import { SceneEditor } from "../editor/SceneEditor";
import { useProject } from "../stores/project";
import { readingOrder } from "../tree";

/** How far from the visible part of the page a scene opens, in pixels. */
const OPEN_MARGIN = 1500;
const HEIGHT_PER_WORD = 3.4;
const HEIGHT_OF_TITLE = 100;

/** The height of each scene when it was last open, so the page does not jump. */
const measuredHeights = new Map<string, number>();

/**
 * The whole manuscript in one scroll. Each scene has its own editor, which
 * opens only near the visible part of the page. A change saves to the file of
 * its own scene.
 */
export function Combined() {
  const nodes = useProject((state) => state.overview?.nodes);
  const selected = useProject((state) => state.selected);
  const page = useRef<HTMLElement>(null);

  // Scroll to a scene that the writer picked in the binder. A scene that the
  // writer is typing in is already in view, so the page stays where it is.
  useEffect(() => {
    const section = selected ? page.current?.querySelector(`[data-scene="${selected}"]`) : null;
    if (section && !section.contains(document.activeElement)) {
      section.scrollIntoView({ block: "start" });
    }
  }, [selected]);

  if (!nodes) return null;
  const entries = readingOrder(nodes);

  return (
    <section className="combined" aria-label="Combined view" ref={page}>
      {entries.map((node) =>
        node.kind === "folder" ? (
          <h2 key={node.id} className="combined-folder">
            {node.title}
          </h2>
        ) : (
          <CombinedScene key={node.id} node={node} />
        ),
      )}
      {entries.length === 0 && <p className="empty">The manuscript is empty.</p>}
    </section>
  );
}

function CombinedScene({ node }: { node: NodeView }) {
  const section = useRef<HTMLElement>(null);
  const [open, setOpen] = useState(false);

  useEffect(() => {
    const element = section.current;
    const scroller = element?.closest(".stage");
    if (!element || !scroller) return;
    const observer = new IntersectionObserver(
      ([entry]) => {
        if (!entry) return;
        if (!entry.isIntersecting) measuredHeights.set(node.id, element.offsetHeight);
        setOpen(entry.isIntersecting);
      },
      { root: scroller, rootMargin: `${OPEN_MARGIN}px 0px` },
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, [node.id]);

  const height = measuredHeights.get(node.id) ?? HEIGHT_OF_TITLE + node.words * HEIGHT_PER_WORD;
  return (
    <article
      ref={section}
      className="combined-scene"
      data-scene={node.id}
      style={open ? undefined : { minHeight: height }}
    >
      <h3 className="combined-title">{node.title}</h3>
      {open && <SceneEditor id={node.id} embedded />}
    </article>
  );
}
