//! A small, native-looking window around one of Miniwhispr's pages (the
//! Groq API key window, first-run setup). It opens hidden, and the page fits
//! the height to its content before showing it (see [`fit_window`]).

use objc2_app_kit::NSApplication;
use objc2_foundation::MainThreadMarker;
use tauri::{AppHandle, LogicalSize, Manager, WebviewUrl, WebviewWindow, WindowEvent};

/// A first guess at the height, until the page fits it.
const FIRST_HEIGHT: f64 = 160.0;

/// Which page a window shows, and how.
pub struct Page {
    /// The window's Tauri label, unique to it.
    pub label: &'static str,
    /// The page, one of the HTML entry points in `vite.config.ts`.
    pub html: &'static str,
    /// The title bar text.
    pub title: &'static str,
    /// Logical width; the page's stylesheet lays out its contents in it.
    pub width: f64,
}

/// Opens the window, or brings it to the front if it is already open. Call
/// on the main thread.
pub fn open(app: &AppHandle, page: &Page) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(page.label) {
        return window.set_focus();
    }
    let window =
        tauri::WebviewWindowBuilder::new(app, page.label, WebviewUrl::App(page.html.into()))
            .title(page.title)
            .inner_size(page.width, FIRST_HEIGHT)
            .resizable(false)
            .minimizable(false)
            .maximizable(false)
            .visible(false)
            .build()?;
    window.on_window_event(|event| {
        // Opening the window made Miniwhispr the active app. With the window
        // gone, hand focus back to the app that had it.
        if let WindowEvent::Destroyed = event
            && let Some(mtm) = MainThreadMarker::new()
        {
            NSApplication::sharedApplication(mtm).deactivate();
        }
    });
    Ok(())
}

/// The calling page has laid itself out: it is `content_height` tall, and
/// the window shows `visible_height` of it. Fits the window to the content,
/// so nothing is cut off whatever the title bar takes. The first time, also
/// centres and shows it; later, as the content changes, only the height
/// follows.
#[tauri::command]
pub async fn fit_window(
    window: WebviewWindow,
    content_height: f64,
    visible_height: f64,
) -> Result<(), String> {
    let fit = || -> tauri::Result<()> {
        let inner = window
            .inner_size()?
            .to_logical::<f64>(window.scale_factor()?);
        let height = inner.height + content_height - visible_height;
        window.set_size(LogicalSize::new(inner.width, height))?;
        if !window.is_visible()? {
            window.center()?;
            window.show()?;
            window.set_focus()?;
        }
        Ok(())
    };
    fit().map_err(|e| {
        log::error!("Could not show the {} window: {e}", window.label());
        e.to_string()
    })
}
