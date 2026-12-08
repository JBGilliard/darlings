/** What the writer has switched on in the window. */

import { create } from "zustand";

export type View = "write" | "corkboard" | "outliner" | "combined";

interface InterfaceState {
  view: View;
  inspector: boolean;
  focus: boolean;
  help: boolean;
  find: boolean;
  setView: (view: View) => void;
  toggleInspector: () => void;
  toggleFocus: () => void;
  setHelp: (open: boolean) => void;
  setFind: (open: boolean) => void;
}

export const useInterface = create<InterfaceState>((set) => ({
  view: "write",
  inspector: false,
  focus: false,
  help: false,
  find: false,
  setView: (view) => set({ view }),
  toggleInspector: () => set((state) => ({ inspector: !state.inspector })),
  toggleFocus: () => set((state) => ({ focus: !state.focus })),
  setHelp: (help) => set({ help }),
  setFind: (find) => set({ find }),
}));
