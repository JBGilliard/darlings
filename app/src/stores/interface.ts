/** What the writer has switched on in the window. */

import { create } from "zustand";

interface InterfaceState {
  inspector: boolean;
  focus: boolean;
  help: boolean;
  find: boolean;
  toggleInspector: () => void;
  toggleFocus: () => void;
  setHelp: (open: boolean) => void;
  setFind: (open: boolean) => void;
}

export const useInterface = create<InterfaceState>((set) => ({
  inspector: false,
  focus: false,
  help: false,
  find: false,
  toggleInspector: () => set((state) => ({ inspector: !state.inspector })),
  toggleFocus: () => set((state) => ({ focus: !state.focus })),
  setHelp: (help) => set({ help }),
  setFind: (find) => set({ find }),
}));
