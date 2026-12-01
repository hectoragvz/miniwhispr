//! The "Groq API key" window, where the key is entered or replaced. The
//! page (`key.html`) never sees a saved key, only whether there is one.

use tauri::{AppHandle, WebviewWindow};

use crate::key_store;
use crate::page_window::{self, Page};

const PAGE: Page = Page {
    label: "key",
    html: "key.html",
    title: "Groq API key",
    // `src/key/KeyForm.css` lays out its contents.
    width: 440.0,
};

/// Opens the window, or brings it to the front if it is already open. Call
/// on the main thread.
pub fn open(app: &AppHandle) -> tauri::Result<()> {
    page_window::open(app, &PAGE)
}

// The Keychain commands are async so they run off the main thread: a
// Keychain access prompt must not freeze the app.

/// Whether a key is saved.
#[tauri::command]
pub async fn has_groq_key() -> Result<bool, String> {
    key_store::read().map(|key| key.is_some())
}

/// Saves `key`, replacing any saved one. Saved from the Groq API key
/// window, it also closes it; first-run setup stays open for its next step.
#[tauri::command]
pub async fn save_groq_key(window: WebviewWindow, key: String) -> Result<(), String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("Enter a key".to_string());
    }
    key_store::save(key).inspect_err(|e| log::error!("{e}"))?;
    if window.label() == PAGE.label {
        window.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}
