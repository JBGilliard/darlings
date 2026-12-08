//! The Tauri shell of Darlings. Each command is a thin call into
//! `darlings-core`.

mod commands;

use std::sync::Mutex;

use darlings_core::Session;

/// The state that the commands share: the open project, if any.
#[derive(Default)]
pub struct AppState {
    session: Mutex<Option<Session>>,
}

/// Starts the application.
///
/// # Panics
///
/// Panics if Tauri cannot start, which leaves the program with nothing to show.
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::startup_project,
            commands::recent_projects,
            commands::forget_project,
            commands::create_project,
            commands::open_project,
            commands::close_project,
            commands::overview,
            commands::scene,
            commands::save_scene,
            commands::add_scene,
            commands::add_folder,
            commands::rename_node,
            commands::move_node,
            commands::cut_node,
            commands::restore_node,
            commands::update_attributes,
            commands::notes,
            commands::set_notes,
            commands::set_targets,
            commands::define,
        ])
        .run(tauri::generate_context!())
        .expect("the Tauri application starts");
}
