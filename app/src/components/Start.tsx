import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState } from "react";
import { api, type RecentProject } from "../api";
import { useProject } from "../stores/project";

/** The first screen: create a project, open a folder, or pick a recent project. */
export function Start() {
  const [recent, setRecent] = useState<RecentProject[]>([]);
  const [creating, setCreating] = useState(false);
  const [title, setTitle] = useState("");
  const notice = useProject((state) => state.notice);
  const titleField = useRef<HTMLInputElement>(null);

  useEffect(() => {
    api
      .recentProjects()
      .then(setRecent)
      .catch(() => setRecent([]));
  }, []);

  const choose = async (): Promise<string | null> => {
    const picked = await open({ directory: true, multiple: false });
    return typeof picked === "string" ? picked : null;
  };

  const openFolder = async () => {
    const path = await choose();
    if (path) await useProject.getState().open(path);
  };

  const createProject = async () => {
    const parent = await choose();
    if (parent && title.trim() !== "") await useProject.getState().create(parent, title.trim());
  };

  const forget = async (path: string) => {
    await api.forgetProject(path);
    setRecent(await api.recentProjects());
  };

  return (
    <main className="start">
      <h1>Darlings</h1>
      <p className="tagline">Kill your darlings. We keep the bodies.</p>

      {creating ? (
        <form
          className="start-form"
          onSubmit={(event) => {
            event.preventDefault();
            void createProject();
          }}
        >
          <label htmlFor="new-title">Title of the book</label>
          <input
            id="new-title"
            value={title}
            ref={titleField}
            onChange={(event) => setTitle(event.target.value)}
          />
          <div className="start-actions">
            <button type="submit" className="primary" disabled={title.trim() === ""}>
              Choose a folder
            </button>
            <button type="button" onClick={() => setCreating(false)}>
              Back
            </button>
          </div>
          <p className="hint">The project gets its own folder inside the folder that you choose.</p>
        </form>
      ) : (
        <div className="start-actions">
          <button type="button" className="primary" onClick={() => setCreating(true)}>
            New project
          </button>
          <button type="button" onClick={() => void openFolder()}>
            Open a folder
          </button>
        </div>
      )}

      {notice && (
        <p className="start-error" role="alert">
          {notice}
        </p>
      )}

      {recent.length > 0 && !creating && (
        <section className="recent" aria-label="Recent projects">
          <h2>Recent</h2>
          <ul>
            {recent.map((project) => (
              <li key={project.path}>
                <button
                  type="button"
                  className="recent-open"
                  onClick={() => void useProject.getState().open(project.path)}
                >
                  <span className="recent-title">{project.title}</span>
                  <span className="recent-path">{project.path}</span>
                </button>
                <button
                  type="button"
                  className="quiet"
                  title="Remove from the list"
                  onClick={() => void forget(project.path)}
                >
                  ×
                </button>
              </li>
            ))}
          </ul>
        </section>
      )}
    </main>
  );
}
