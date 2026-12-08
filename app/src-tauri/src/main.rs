//! The entry point of the desktop app.

// Hides the console window of a release build on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    darlings_app_lib::run();
}
