import { beforeEach, describe, expect, it, vi } from "vitest";
import { MANUSCRIPT, type NodeView, type Overview } from "../api";

const api = vi.hoisted(() => ({
  moveNode: vi.fn(),
  saveScene: vi.fn(),
  define: vi.fn(),
  updateAttributes: vi.fn(),
}));

vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  api,
}));

import { useProject } from "./project";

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

function overview(nodes: NodeView[]): Overview {
  return {
    id: "project",
    title: "Book",
    root: "/book",
    targets: { words: null, session_words: null },
    totals: { manuscript: 0, session: 0 },
    nodes,
    graveyard: [],
    labels: [],
    statuses: [],
    keywords: [],
    problems: [],
  };
}

const nodes = [node("a", MANUSCRIPT), node("b", MANUSCRIPT), node("c", MANUSCRIPT)];

const order = () =>
  useProject
    .getState()
    .overview?.nodes.filter((entry) => entry.parent === MANUSCRIPT)
    .map((entry) => entry.id);

beforeEach(() => {
  vi.resetAllMocks();
  useProject.setState({ overview: overview(nodes), selected: "a", notice: null });
});

describe("move", () => {
  it("shows the new order before the Rust side answers", async () => {
    let answer: (value: Overview) => void = () => undefined;
    api.moveNode.mockReturnValue(new Promise<Overview>((resolve) => (answer = resolve)));

    const moving = useProject.getState().move("c", { parent: MANUSCRIPT, index: 0 });
    expect(order()).toEqual(["c", "a", "b"]);

    answer(overview([node("c", MANUSCRIPT), node("a", MANUSCRIPT), node("b", MANUSCRIPT)]));
    await moving;
    expect(api.moveNode).toHaveBeenCalledWith("c", MANUSCRIPT, 0);
    expect(order()).toEqual(["c", "a", "b"]);
  });

  it("goes back to the earlier order and shows a notice when the move fails", async () => {
    api.moveNode.mockRejectedValue({ code: "io", message: "disk full" });

    await useProject.getState().move("c", { parent: MANUSCRIPT, index: 0 });

    expect(order()).toEqual(["a", "b", "c"]);
    expect(useProject.getState().notice).toBe("disk full");
  });
});

describe("step", () => {
  it("selects the next scene in reading order", async () => {
    await useProject.getState().step(1);
    expect(useProject.getState().selected).toBe("b");
  });

  it("stays on the last scene", async () => {
    useProject.setState({ selected: "c" });
    await useProject.getState().step(1);
    expect(useProject.getState().selected).toBe("c");
  });
});

describe("changed", () => {
  it("writes the text of the scene after the quiet time", async () => {
    vi.useFakeTimers();
    api.saveScene.mockResolvedValue({
      changed: true,
      scene_words: 2,
      manuscript_words: 2,
      session_words: 2,
    });

    useProject.getState().changed("a", () => "two words", 2);
    expect(useProject.getState().saveState).toBe("unsaved");
    await vi.advanceTimersByTimeAsync(1000);

    expect(api.saveScene).toHaveBeenCalledWith("a", "two words");
    expect(useProject.getState().saveState).toBe("saved");
    expect(useProject.getState().overview?.nodes.find((entry) => entry.id === "a")?.words).toBe(2);
    vi.useRealTimers();
  });
});

describe("setDefinition", () => {
  it("defines a label that is new and sets its key on the node", async () => {
    const defined = { ...overview(nodes), labels: [{ key: "mara", name: "Mara", color: null }] };
    api.define.mockResolvedValue(["mara", defined]);
    api.updateAttributes.mockResolvedValue(defined);

    await useProject.getState().setDefinition("a", "label", " Mara ");

    expect(api.define).toHaveBeenCalledWith("label", "Mara");
    expect(api.updateAttributes).toHaveBeenCalledWith("a", {
      synopsis: "",
      label: "mara",
      status: null,
      keywords: [],
    });
  });

  it("uses the key of a label that exists, ignoring case", async () => {
    const known = { ...overview(nodes), labels: [{ key: "mara", name: "Mara", color: null }] };
    useProject.setState({ overview: known });
    api.updateAttributes.mockResolvedValue(known);

    await useProject.getState().setDefinition("a", "label", "MARA");

    expect(api.define).not.toHaveBeenCalled();
    expect(api.updateAttributes).toHaveBeenCalledWith(
      "a",
      expect.objectContaining({ label: "mara" }),
    );
  });

  it("clears the status when the name is empty", async () => {
    useProject.setState({
      overview: overview([{ ...node("a", MANUSCRIPT), status: "draft" }, node("b", MANUSCRIPT)]),
    });
    api.updateAttributes.mockResolvedValue(overview(nodes));

    await useProject.getState().setDefinition("a", "status", "  ");

    expect(api.updateAttributes).toHaveBeenCalledWith(
      "a",
      expect.objectContaining({ status: null }),
    );
  });
});
