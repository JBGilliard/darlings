/** Writes the text of a scene soon after the user stops typing. */

import type { SaveOutcome } from "./api";

export type SaveState = "saved" | "unsaved" | "saving" | "failed";

interface Pending {
  id: string;
  read: () => string;
}

/** A change with its text, read when the write was started. */
interface Job {
  id: string;
  text: string;
}

export interface AutosaveOptions {
  write: (id: string, text: string) => Promise<SaveOutcome>;
  onState: (state: SaveState, error?: unknown) => void;
  onSaved: (id: string, outcome: SaveOutcome) => void;
  /** The quiet time after the last change, in milliseconds. */
  delay?: number;
}

/**
 * Collects changes of one scene at a time. A change of scene writes the earlier
 * scene first. Writes never overlap, so the last text always wins.
 */
export class Autosave {
  private pending: Pending | null = null;
  private timer: ReturnType<typeof setTimeout> | null = null;
  private tail: Promise<void> = Promise.resolve();
  private failed = false;
  private readonly delay: number;

  constructor(private readonly options: AutosaveOptions) {
    this.delay = options.delay ?? 1000;
  }

  /** Records that a scene changed. `read` gives the text when the write starts. */
  schedule(id: string, read: () => string): void {
    if (this.pending && this.pending.id !== id) {
      this.start();
    }
    this.pending = { id, read };
    this.options.onState("unsaved");
    if (this.timer) clearTimeout(this.timer);
    this.timer = setTimeout(() => this.start(), this.delay);
  }

  /** Writes the pending change now. Resolves when every write has ended. */
  flush(): Promise<void> {
    this.start();
    return this.tail;
  }

  private start(): void {
    if (this.timer) {
      clearTimeout(this.timer);
      this.timer = null;
    }
    const pending = this.pending;
    if (!pending) return;
    this.pending = null;
    // Read now: an editor can be gone before an earlier write ends.
    const job = { id: pending.id, text: pending.read() };
    this.tail = this.tail.then(() => this.run(job));
  }

  private async run(job: Job): Promise<void> {
    this.options.onState("saving");
    try {
      const outcome = await this.options.write(job.id, job.text);
      this.failed = false;
      this.options.onSaved(job.id, outcome);
      if (!this.pending) this.options.onState("saved");
    } catch (error) {
      this.failed = true;
      this.options.onState("failed", error);
      // The text stays in the editor. Try again with the next change or flush.
      if (!this.pending) this.pending = { id: job.id, read: () => job.text };
    }
  }

  /** True after a failed write, until a write works. */
  get hasFailed(): boolean {
    return this.failed;
  }
}
