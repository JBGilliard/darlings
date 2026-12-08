import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect } from "react";
import { api } from "./api";
import { Binder } from "./components/Binder";
import { Combined } from "./components/Combined";
import { Corkboard } from "./components/Corkboard";
import { Suggestions } from "./components/fields";
import { Help } from "./components/Help";
import { Inspector } from "./components/Inspector";
import { Outliner } from "./components/Outliner";
import { Start } from "./components/Start";
import { StatusBar } from "./components/StatusBar";
import { ViewTabs } from "./components/ViewTabs";
import { SceneEditor } from "./editor/SceneEditor";
import { handleShortcut } from "./shortcuts";
import { useInterface } from "./stores/interface";
import { useProject } from "./stores/project";

export function App() {
  const title = useProject((state) => state.overview?.title);
  const selected = useProject((state) => state.selected);
  const kind = useProject(
    (state) => state.overview?.nodes.find((node) => node.id === state.selected)?.kind,
  );
  const notice = useProject((state) => state.notice);
  const { inspector, focus, help, view } = useInterface();

  useEffect(() => {
    api
      .startupProject()
      .then((path) => {
        if (path) void useProject.getState().open(path);
      })
      .catch(() => undefined);
  }, []);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => void handleShortcut(event);
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  // Nothing may be lost on close: the last change is written before the window goes.
  useEffect(() => {
    const window = getCurrentWindow();
    const unlisten = window.onCloseRequested(async (event) => {
      event.preventDefault();
      await useProject.getState().flush();
      await window.destroy();
    });
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, []);

  useEffect(() => {
    void getCurrentWindow().setTitle(title ? `${title} - Darlings` : "Darlings");
  }, [title]);

  if (!title) return <Start />;

  return (
    <div
      className={`workspace${focus ? " focus" : ""}${inspector && !focus ? " with-inspector" : ""}`}
    >
      {!focus && <Binder />}
      <main className="stage">
        {!focus && <ViewTabs />}
        {view === "corkboard" ? (
          <Corkboard />
        ) : view === "outliner" ? (
          <Outliner />
        ) : view === "combined" ? (
          <Combined />
        ) : selected && kind === "scene" ? (
          <SceneEditor id={selected} />
        ) : (
          <p className="editor-message">
            {selected
              ? "A folder holds scenes. Select a scene to write."
              : "Select or add a scene to start writing."}
          </p>
        )}
      </main>
      <Suggestions />
      {inspector && !focus && <Inspector />}
      <StatusBar />
      {help && <Help />}
      {notice && (
        <div className="notice" role="alert">
          <span>{notice}</span>
          <button
            type="button"
            className="quiet"
            onClick={() => useProject.getState().dismissNotice()}
          >
            Dismiss
          </button>
        </div>
      )}
    </div>
  );
}
