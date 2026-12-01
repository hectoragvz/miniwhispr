//! The first-run setup window (`setup.html`): four steps, done in order, each
//! ticked live from the Keychain and macOS. It opens at launch until every
//! step has been done once, then never again; the menu keeps showing the
//! permissions from then on.

use std::fs;
use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::page_window::{self, Page};
use crate::{key_store, permissions};

const PAGE: Page = Page {
    label: "setup",
    html: "setup.html",
    title: "Miniwhispr Setup",
    // `src/setup/Setup.css` lays out its contents.
    width: 480.0,
};
/// Written once every step is done; its presence keeps setup closed.
const DONE_MARKER: &str = "setup-complete";

/// Opens setup, unless every step has been done before. Call on the main
/// thread. A failure is only logged: the app works without setup, and the
/// menu shows what is missing.
pub fn open_unless_done(app: &AppHandle) {
    let opened = done_marker(app).and_then(|marker| {
        if marker.exists() {
            Ok(())
        } else {
            page_window::open(app, &PAGE)
        }
    });
    if let Err(e) = opened {
        log::error!("Could not open first-run setup: {e}");
    }
}

fn done_marker(app: &AppHandle) -> tauri::Result<PathBuf> {
    Ok(app.path().app_data_dir()?.join(DONE_MARKER))
}

/// Which steps are done, as the page shows them.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    groq_key: bool,
    microphone: bool,
    accessibility: bool,
    /// "Select the previous input source" is not on Ctrl + Space.
    ctrl_space_free: bool,
}

/// Which steps are done right now. The page asks every second, so the
/// check marks follow System Settings as it changes. The first time all are
/// done, records it, so setup does not open again. A Keychain that cannot
/// be searched counts as no key, so the other steps still show.
#[tauri::command]
pub async fn setup_status(app: AppHandle) -> Result<Status, String> {
    let status = Status {
        groq_key: key_store::exists().unwrap_or_else(|e| {
            log::error!("{e}");
            false
        }),
        microphone: permissions::microphone_granted(),
        accessibility: permissions::accessibility_granted(),
        ctrl_space_free: !permissions::input_source_shortcut_conflicts(),
    };
    if status.groq_key && status.microphone && status.accessibility && status.ctrl_space_free {
        let marker = done_marker(&app).map_err(|e| e.to_string())?;
        if !marker.exists() {
            if let Some(dir) = marker.parent() {
                fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            fs::write(&marker, "").map_err(|e| e.to_string())?;
            log::info!("First-run setup is complete");
        }
    }
    Ok(status)
}

/// Step two: asks for the Microphone permission.
#[tauri::command]
pub fn allow_microphone() {
    permissions::ask_for_microphone();
}

/// Step three: asks for the Accessibility permission.
#[tauri::command]
pub fn allow_accessibility() {
    permissions::ask_for_accessibility();
}

/// Step four: opens Keyboard settings, to turn off the input-source shortcut.
#[tauri::command]
pub fn open_keyboard_settings() {
    permissions::open_keyboard_settings();
}

/// Done: closes setup.
#[tauri::command]
pub fn close_setup_window(app: AppHandle) -> Result<(), String> {
    match app.get_webview_window(PAGE.label) {
        Some(window) => window.close().map_err(|e| e.to_string()),
        None => Ok(()),
    }
}
