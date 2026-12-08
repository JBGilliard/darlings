import { describe, expect, it } from "vitest";
import { MANUSCRIPT, type NodeView } from "./api";
import {
  applyMove,
  destination,
  insertionPoint,
  isWithin,
  readingOrder,
  sceneOrder,
  scopeOf,
  visibleRows,
} from "./tree";

function node(id: string, parent: string, kind: NodeView["kind"] = "scene"): NodeView {
  return {
    id,
    kind,
    parent,
    title: id,
    words: 0,
    synopsis: "",
    label: null,
    status: null,
    keywords: [],
    has_notes: false,
  };
}

// part
//   one
//   two
// three
const nodes = [
  node("part", MANUSCRIPT, "folder"),
  node("one", "part"),
  node("two", "part"),
  node("three", MANUSCRIPT),
];

describe("visibleRows", () => {
  it("hides the children of a closed folder", () => {
    expect(visibleRows(nodes, new Set()).map((row) => row.node.id)).toEqual(["part", "three"]);
  });

  it("shows the children of an open folder, one level deeper", () => {
    const rows = visibleRows(nodes, new Set(["part"]));
    expect(rows.map((row) => [row.node.id, row.depth])).toEqual([
      ["part", 0],
      ["one", 1],
      ["two", 1],
      ["three", 0],
    ]);
  });
});

describe("readingOrder", () => {
  it("lists each folder before the scenes inside it", () => {
    expect(readingOrder(nodes).map((entry) => entry.id)).toEqual(["part", "one", "two", "three"]);
  });

  it("leaves out research", () => {
    const withResearch = [...nodes, node("notes", "research")];
    expect(readingOrder(withResearch).map((entry) => entry.id)).not.toContain("notes");
  });
});

describe("sceneOrder", () => {
  it("reads the scenes in the order of the binder, ignoring closed folders", () => {
    expect(sceneOrder(nodes)).toEqual(["one", "two", "three"]);
  });
});

describe("isWithin", () => {
  it("is true for the node itself and for its descendants", () => {
    expect(isWithin(nodes, "part", "part")).toBe(true);
    expect(isWithin(nodes, "two", "part")).toBe(true);
    expect(isWithin(nodes, "three", "part")).toBe(false);
  });
});

describe("destination", () => {
  it("puts a node before a sibling", () => {
    expect(destination(nodes, "three", "two", "before")).toEqual({ parent: "part", index: 1 });
  });

  it("puts a node after a sibling", () => {
    expect(destination(nodes, "three", "two", "after")).toEqual({ parent: "part", index: 2 });
  });

  it("does not count the moved node among the siblings", () => {
    expect(destination(nodes, "one", "two", "after")).toEqual({ parent: "part", index: 1 });
    expect(destination(nodes, "one", "two", "before")).toEqual({ parent: "part", index: 0 });
  });

  it("puts a node at the end of a folder", () => {
    expect(destination(nodes, "three", "part", "inside")).toEqual({ parent: "part", index: null });
  });

  it("does not put a node inside a scene", () => {
    expect(destination(nodes, "three", "one", "inside")).toBeNull();
  });

  it("does not put a folder inside itself", () => {
    expect(destination(nodes, "part", "one", "after")).toBeNull();
    expect(destination(nodes, "part", "part", "inside")).toBeNull();
  });
});

describe("insertionPoint", () => {
  it("follows the selected node", () => {
    expect(insertionPoint(nodes, "one")).toEqual({ parent: "part", index: 1 });
  });

  it("goes to the end of the manuscript when nothing is selected", () => {
    expect(insertionPoint(nodes, null)).toEqual({ parent: MANUSCRIPT, index: null });
  });
});

describe("applyMove", () => {
  const order = (list: NodeView[], parent: string) =>
    list.filter((entry) => entry.parent === parent).map((entry) => entry.id);

  it("moves a node in front of a sibling", () => {
    const moved = applyMove(nodes, "three", { parent: "part", index: 1 });
    expect(order(moved, "part")).toEqual(["one", "three", "two"]);
    expect(order(moved, MANUSCRIPT)).toEqual(["part"]);
  });

  it("moves a node to the end of a folder", () => {
    const moved = applyMove(nodes, "three", { parent: "part", index: null });
    expect(order(moved, "part")).toEqual(["one", "two", "three"]);
  });

  it("moves a node into an empty folder", () => {
    const withEmpty = [...nodes, node("empty", MANUSCRIPT, "folder")];
    const moved = applyMove(withEmpty, "one", { parent: "empty", index: null });
    expect(order(moved, "empty")).toEqual(["one"]);
    expect(order(moved, "part")).toEqual(["two"]);
  });

  it("counts the siblings without the moved node", () => {
    const moved = applyMove(nodes, "one", { parent: "part", index: 1 });
    expect(order(moved, "part")).toEqual(["two", "one"]);
  });

  it("leaves the nodes alone when the node does not exist", () => {
    expect(applyMove(nodes, "missing", { parent: "part", index: 0 })).toBe(nodes);
  });
});

describe("scopeOf", () => {
  it("is the selected folder", () => {
    expect(scopeOf(nodes, "part")).toBe("part");
  });

  it("is the folder of the selected scene", () => {
    expect(scopeOf(nodes, "one")).toBe("part");
    expect(scopeOf(nodes, "three")).toBe(MANUSCRIPT);
  });

  it("is the manuscript when nothing is selected", () => {
    expect(scopeOf(nodes, null)).toBe(MANUSCRIPT);
  });
});
