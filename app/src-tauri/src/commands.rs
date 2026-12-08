//! The commands that the user interface calls.

use std::path::PathBuf;

use darlings_core::{
    AttributesInput, DefinitionKind, Overview, RecentProject, RecentProjects, SaveOutcome,
    SceneText, Session,
};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::AppState;

/// An error that the user interface can show.
#[derive(Serialize)]
pub struct CommandError {
    code: String,
    message: String,
}

impl From<darlings_core::Error> for CommandError {
    fn from(error: darlings_core::Error) -> Self {
        Self {
            code: error.code().to_owned(),
            message: error.to_string(),
        }
    }
}

impl CommandError {
    fn no_project() -> Self {
        Self {
            code: "no-project".to_owned(),
            message: "no project is open".to_owned(),
        }
    }

    fn state() -> Self {
        Self {
            code: "state".to_owned(),
            message: "the application state is damaged, restart the application".to_owned(),
        }
    }
}

type CommandResult<T> = Result<T, CommandError>;

/// Runs a call on the open session.
fn with_session<T>(
    state: &State<'_, AppState>,
    call: impl FnOnce(&mut Session) -> darlings_core::Result<T>,
) -> CommandResult<T> {
    let mut guard = state.session.lock().map_err(|_| CommandError::state())?;
    let session = guard.as_mut().ok_or_else(CommandError::no_project)?;
    Ok(call(session)?)
}

/// Runs a call on the open session and answers with the new overview.
fn changing(
    state: &State<'_, AppState>,
    call: impl FnOnce(&mut Session) -> darlings_core::Result<()>,
) -> CommandResult<Overview> {
    with_session(state, |session| {
        call(session)?;
        Ok(session.overview())
    })
}

fn recent_file(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|folder| folder.join("recent.json"))
}

fn remember(app: &AppHandle, session: &Session) {
    // The list is a convenience. A failed write must not stop the user.
    if let Some(file) = recent_file(app) {
        let mut list = RecentProjects::load(&file);
        list.remember(&session.root().display().to_string(), session.title());
        let _ = list.save(&file);
    }
}

fn start(
    app: &AppHandle,
    state: &State<'_, AppState>,
    session: Session,
) -> CommandResult<Overview> {
    remember(app, &session);
    let overview = session.overview();
    *state.session.lock().map_err(|_| CommandError::state())? = Some(session);
    Ok(overview)
}

/// The project folder that the program got as an argument, if any.
#[tauri::command]
pub fn startup_project() -> Option<String> {
    std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
        .map(|path| path.display().to_string())
}

#[tauri::command]
pub fn recent_projects(app: AppHandle) -> Vec<RecentProject> {
    recent_file(&app)
        .map(|file| RecentProjects::load(&file).projects().to_vec())
        .unwrap_or_default()
}

#[tauri::command]
pub fn forget_project(app: AppHandle, path: String) {
    if let Some(file) = recent_file(&app) {
        let mut list = RecentProjects::load(&file);
        list.forget(&path);
        let _ = list.save(&file);
    }
}

#[tauri::command]
pub fn create_project(
    app: AppHandle,
    state: State<'_, AppState>,
    parent: String,
    title: String,
) -> CommandResult<Overview> {
    let session = Session::create_in(parent, &title)?;
    start(&app, &state, session)
}

#[tauri::command]
pub fn open_project(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> CommandResult<Overview> {
    let session = Session::open(path)?;
    start(&app, &state, session)
}

#[tauri::command]
pub fn close_project(state: State<'_, AppState>) -> CommandResult<()> {
    *state.session.lock().map_err(|_| CommandError::state())? = None;
    Ok(())
}

#[tauri::command]
pub fn overview(state: State<'_, AppState>) -> CommandResult<Overview> {
    with_session(&state, |session| Ok(session.overview()))
}

#[tauri::command]
pub fn scene(state: State<'_, AppState>, id: String) -> CommandResult<SceneText> {
    with_session(&state, |session| session.scene(&id))
}

#[tauri::command]
pub fn save_scene(
    state: State<'_, AppState>,
    id: String,
    text: String,
) -> CommandResult<SaveOutcome> {
    with_session(&state, |session| session.save_scene(&id, &text))
}

#[tauri::command]
pub fn add_scene(
    state: State<'_, AppState>,
    title: String,
    parent: String,
    index: Option<usize>,
) -> CommandResult<(String, Overview)> {
    with_session(&state, |session| {
        let id = session.add_scene(&title, &parent, index)?;
        Ok((id, session.overview()))
    })
}

#[tauri::command]
pub fn add_folder(
    state: State<'_, AppState>,
    title: String,
    parent: String,
    index: Option<usize>,
) -> CommandResult<(String, Overview)> {
    with_session(&state, |session| {
        let id = session.add_folder(&title, &parent, index)?;
        Ok((id, session.overview()))
    })
}

#[tauri::command]
pub fn rename_node(
    state: State<'_, AppState>,
    id: String,
    title: String,
) -> CommandResult<Overview> {
    changing(&state, |session| session.rename(&id, &title))
}

#[tauri::command]
pub fn move_node(
    state: State<'_, AppState>,
    id: String,
    parent: String,
    index: Option<usize>,
) -> CommandResult<Overview> {
    changing(&state, |session| session.move_node(&id, &parent, index))
}

#[tauri::command]
pub fn cut_node(state: State<'_, AppState>, id: String) -> CommandResult<Overview> {
    changing(&state, |session| session.cut(&id))
}

#[tauri::command]
pub fn restore_node(state: State<'_, AppState>, id: String) -> CommandResult<Overview> {
    changing(&state, |session| session.restore(&id))
}

#[tauri::command]
pub fn update_attributes(
    state: State<'_, AppState>,
    id: String,
    input: AttributesInput,
) -> CommandResult<Overview> {
    changing(&state, |session| session.update_attributes(&id, input))
}

#[tauri::command]
pub fn notes(state: State<'_, AppState>, id: String) -> CommandResult<String> {
    with_session(&state, |session| session.notes(&id))
}

#[tauri::command]
pub fn set_notes(state: State<'_, AppState>, id: String, text: String) -> CommandResult<Overview> {
    changing(&state, |session| session.set_notes(&id, &text))
}

#[tauri::command]
pub fn set_targets(
    state: State<'_, AppState>,
    words: Option<u64>,
    session_words: Option<u64>,
) -> CommandResult<Overview> {
    changing(&state, |session| session.set_targets(words, session_words))
}

#[tauri::command]
pub fn define(
    state: State<'_, AppState>,
    kind: DefinitionKind,
    name: String,
) -> CommandResult<(String, Overview)> {
    with_session(&state, |session| {
        let key = session.define(kind, &name)?;
        Ok((key, session.overview()))
    })
}
