import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { SaveOutcome } from "./api";
import { Autosave, type SaveState } from "./autosave";

const outcome: SaveOutcome = {
  changed: true,
  scene_words: 1,
  manuscript_words: 1,
  session_words: 1,
};

function setup(
  write = vi.fn<(id: string, text: string) => Promise<SaveOutcome>>(async () => outcome),
) {
  const states: SaveState[] = [];
  const saved: string[] = [];
  const autosave = new Autosave({
    write,
    onState: (state) => states.push(state),
    onSaved: (id) => saved.push(id),
    delay: 1000,
  });
  return { autosave, write, states, saved };
}

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

describe("Autosave", () => {
  it("writes one second after the last change", async () => {
    const { autosave, write } = setup();
    autosave.schedule("a", () => "one");
    await vi.advanceTimersByTimeAsync(900);
    autosave.schedule("a", () => "two");
    await vi.advanceTimersByTimeAsync(900);
    expect(write).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(200);
    expect(write).toHaveBeenCalledExactlyOnceWith("a", "two");
  });

  it("writes at once when asked to flush", async () => {
    const { autosave, write, states } = setup();
    autosave.schedule("a", () => "text");
    await autosave.flush();
    expect(write).toHaveBeenCalledWith("a", "text");
    expect(states.at(-1)).toBe("saved");
  });

  it("reads the text when the write starts, not when the write runs", async () => {
    let release: () => void = () => {};
    const gate = new Promise<void>((resolve) => {
      release = resolve;
    });
    const write = vi
      .fn<(id: string, text: string) => Promise<SaveOutcome>>()
      .mockImplementationOnce(async () => {
        await gate;
        return outcome;
      })
      .mockResolvedValue(outcome);
    const { autosave } = setup(write);
    autosave.schedule("a", () => "first");
    const first = autosave.flush();
    let text = "second";
    autosave.schedule("b", () => text);
    const second = autosave.flush();
    text = "gone";
    release();
    await Promise.all([first, second]);
    expect(write).toHaveBeenLastCalledWith("b", "second");
  });

  it("writes the earlier scene before the next one", async () => {
    const { autosave, write } = setup();
    autosave.schedule("a", () => "first");
    autosave.schedule("b", () => "second");
    await autosave.flush();
    expect(write.mock.calls).toEqual([
      ["a", "first"],
      ["b", "second"],
    ]);
  });

  it("does nothing when nothing changed", async () => {
    const { autosave, write, states } = setup();
    await autosave.flush();
    expect(write).not.toHaveBeenCalled();
    expect(states).toEqual([]);
  });

  it("keeps the change after a failed write and writes it again on the next flush", async () => {
    const write = vi
      .fn<(id: string, text: string) => Promise<SaveOutcome>>()
      .mockRejectedValueOnce(new Error("disk full"))
      .mockResolvedValue(outcome);
    const { autosave, states } = setup(write);
    autosave.schedule("a", () => "text");
    await autosave.flush();
    expect(states.at(-1)).toBe("failed");
    expect(autosave.hasFailed).toBe(true);
    await autosave.flush();
    expect(write).toHaveBeenCalledTimes(2);
    expect(states.at(-1)).toBe("saved");
    expect(autosave.hasFailed).toBe(false);
  });

  it("reads the text when the write starts, not when the change was recorded", async () => {
    const { autosave, write } = setup();
    let text = "early";
    autosave.schedule("a", () => text);
    text = "late";
    await autosave.flush();
    expect(write).toHaveBeenCalledWith("a", "late");
  });
});
