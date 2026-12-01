use std::thread;
use std::time::Duration;

use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Wry};

use crate::voice_commands::VOICE_COMMANDS;
use crate::{driver, key_window, launch_at_login, permissions};

const COPY_LAST_DICTATION: &str = "copy-last-dictation";
const MICROPHONE: &str = "microphone";
const ACCESSIBILITY: &str = "accessibility";
const GROQ_API_KEY: &str = "groq-api-key";
const LAUNCH_AT_LOGIN: &str = "launch-at-login";
const QUIT: &str = "quit";

/// Puts the Miniwhispr icon and its menu in the macOS menu bar. Returns the
/// "Copy last dictation" item, which starts disabled.
pub fn create(app: &AppHandle) -> tauri::Result<MenuItem<Wry>> {
    let copy_last_dictation = MenuItem::with_id(
        app,
        COPY_LAST_DICTATION,
        "Copy last dictation",
        false,
        None::<&str>,
    )?;
    let voice_commands = Submenu::new(app, "Voice Commands", true)?;
    for entry in voice_command_entries() {
        // Disabled: the entries are a reference, there is nothing to click.
        voice_commands.append(&MenuItem::new(app, entry, false, None::<&str>)?)?;
    }
    let microphone = MenuItem::with_id(app, MICROPHONE, "", false, None::<&str>)?;
    let accessibility = MenuItem::with_id(app, ACCESSIBILITY, "", false, None::<&str>)?;
    watch_permissions(microphone.clone(), accessibility.clone());
    let groq_api_key = MenuItem::with_id(app, GROQ_API_KEY, "Groq API key…", true, None::<&str>)?;
    let launch_at_login_item = CheckMenuItem::with_id(
        app,
        LAUNCH_AT_LOGIN,
        "Launch at login",
        true,
        launch_at_login::is_enabled(),
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, QUIT, "Quit Miniwhispr", true, Some("CmdOrCtrl+Q"))?;
    let menu = Menu::with_items(
        app,
        &[
            &copy_last_dictation,
            &PredefinedMenuItem::separator(app)?,
            &voice_commands,
            &PredefinedMenuItem::separator(app)?,
            &microphone,
            &accessibility,
            &PredefinedMenuItem::separator(app)?,
            &groq_api_key,
            &launch_at_login_item,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;

    TrayIconBuilder::with_id("main")
        .icon(Image::from_bytes(include_bytes!("../icons/tray.png"))?)
        .icon_as_template(true)
        .tooltip("Miniwhispr")
        .menu(&menu)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            COPY_LAST_DICTATION => driver::copy_last_dictation(app),
            // Only clickable while the permission is missing.
            MICROPHONE => permissions::ask_for_microphone(),
            ACCESSIBILITY => permissions::ask_for_accessibility(),
            GROQ_API_KEY => {
                if let Err(e) = key_window::open(app) {
                    log::error!("Could not open the Groq API key window: {e}");
                }
            }
            LAUNCH_AT_LOGIN => {
                let wanted = !launch_at_login::is_enabled();
                if let Err(e) = launch_at_login::set_enabled(wanted) {
                    log::error!("Could not change Launch at login: {e}");
                }
                // The click already flipped the check mark; show what macOS actually did.
                if let Err(e) = launch_at_login_item.set_checked(launch_at_login::is_enabled()) {
                    log::error!("Could not update the Launch at login check mark: {e}");
                }
            }
            QUIT => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(copy_last_dictation)
}

/// Keeps the Microphone and Accessibility items showing whether each
/// permission is granted, checking every second, so a change in System
/// Settings shows up without restarting. A missing one can be clicked to fix.
fn watch_permissions(microphone: MenuItem<Wry>, accessibility: MenuItem<Wry>) {
    let items = [
        (
            microphone,
            "Microphone",
            permissions::microphone_granted as fn() -> bool,
        ),
        (
            accessibility,
            "Accessibility",
            permissions::accessibility_granted,
        ),
    ];
    thread::Builder::new()
        .name("permissions".into())
        .spawn(move || {
            let mut shown = [None; 2];
            loop {
                for ((item, name, granted), shown) in items.iter().zip(&mut shown) {
                    let granted = granted();
                    if *shown != Some(granted) {
                        *shown = Some(granted);
                        let updated = item
                            .set_text(permission_entry(name, granted))
                            .and_then(|()| item.set_enabled(!granted));
                        if let Err(e) = updated {
                            log::error!("Could not update the {name} menu item: {e}");
                        }
                    }
                }
                thread::sleep(Duration::from_secs(1));
            }
        })
        .expect("could not start the permissions thread");
}

/// The menu line for the permission `name`. "…" marks a missing one, which
/// opens macOS's prompt or System Settings when clicked.
fn permission_entry(name: &str, granted: bool) -> String {
    if granted {
        format!("{name}: Granted")
    } else {
        format!("{name}: Not granted…")
    }
}

/// One read-only line per Voice Command: both phrases and what it does.
pub fn voice_command_entries() -> Vec<String> {
    VOICE_COMMANDS
        .iter()
        .map(|command| {
            format!(
                "“{}” / “{}”: {}",
                command.english, command.spanish, command.effect
            )
        })
        .collect()
}
