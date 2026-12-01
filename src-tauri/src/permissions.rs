//! The Permissions probe: what first-run setup and the menu show, and what a
//! Dictation needs. Reads the Microphone and Accessibility permissions and
//! whether macOS's "Select the previous input source" shortcut is on
//! Ctrl + Space, all live from macOS.

use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use block2::RcBlock;
use objc2::runtime::Bool;
use objc2_application_services::{
    AXIsProcessTrusted, AXIsProcessTrustedWithOptions, kAXTrustedCheckOptionPrompt,
};
use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaType, AVMediaTypeAudio};
use objc2_core_foundation::{CFBoolean, CFDictionary};
use serde::Deserialize;

use crate::dictation;

const MICROPHONE_SETTINGS: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone";
const ACCESSIBILITY_SETTINGS: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";
const KEYBOARD_SETTINGS: &str = "x-apple.systempreferences:com.apple.Keyboard-Settings.extension";

/// The real [`dictation::Permissions`]: asks macOS at every Dictation.
pub struct MacPermissions;

impl dictation::Permissions for MacPermissions {
    fn all_granted(&self) -> bool {
        let microphone = microphone_granted();
        let accessibility = accessibility_granted();
        if !microphone {
            log::warn!("The Microphone permission is missing");
        }
        if !accessibility {
            log::warn!("The Accessibility permission is missing");
        }
        microphone && accessibility
    }
}

/// AVFoundation's name for audio, which its permission calls take.
fn audio() -> &'static AVMediaType {
    // SAFETY: reading a constant AVFoundation defines.
    unsafe { AVMediaTypeAudio }.expect("AVFoundation defines the audio media type")
}

/// What the user has answered about the microphone, if anything.
fn microphone_status() -> AVAuthorizationStatus {
    // SAFETY: asking for the status of a media type has no preconditions.
    unsafe { AVCaptureDevice::authorizationStatusForMediaType(audio()) }
}

/// Whether Miniwhispr may hear the microphone.
pub fn microphone_granted() -> bool {
    microphone_status() == AVAuthorizationStatus::Authorized
}

/// Gets the Microphone permission granted. The first time, macOS asks with
/// its own prompt; once the user has answered, only System Settings can
/// change it, so that pane opens instead.
pub fn ask_for_microphone() {
    if microphone_status() != AVAuthorizationStatus::NotDetermined {
        open_settings(MICROPHONE_SETTINGS);
        return;
    }
    let answered = RcBlock::new(|granted: Bool| {
        log::info!(
            "Microphone permission answered: granted {}",
            granted.as_bool()
        );
    });
    // SAFETY: macOS copies the block, so it lives as long as macOS needs it.
    unsafe { AVCaptureDevice::requestAccessForMediaType_completionHandler(audio(), &answered) };
}

/// Whether Miniwhispr may watch and press keys (Ctrl + Space, the Cmd + V
/// of an Insertion).
pub fn accessibility_granted() -> bool {
    // SAFETY: takes no arguments and has no preconditions.
    unsafe { AXIsProcessTrusted() }
}

/// Whether this run has already shown macOS's Accessibility prompt.
static ASKED_FOR_ACCESSIBILITY: AtomicBool = AtomicBool::new(false);

/// Gets the Accessibility permission granted. The first time in a run,
/// macOS's prompt adds Miniwhispr to the list in System Settings and offers
/// to open it; after that, System Settings opens at that list directly.
pub fn ask_for_accessibility() {
    if ASKED_FOR_ACCESSIBILITY.swap(true, Ordering::Relaxed) {
        open_settings(ACCESSIBILITY_SETTINGS);
        return;
    }
    // SAFETY: reading a constant macOS defines.
    let prompt = unsafe { kAXTrustedCheckOptionPrompt };
    let options = CFDictionary::from_slices(&[prompt], &[CFBoolean::new(true)]);
    // SAFETY: the options dictionary has the key and value types macOS expects.
    unsafe { AXIsProcessTrustedWithOptions(Some(options.as_opaque())) };
}

/// Whether macOS's "Select the previous input source" shortcut is on
/// Ctrl + Space, where it would fight Miniwhispr for the keys. If the
/// settings cannot be read, it says so, as a conflict is likely.
pub fn input_source_shortcut_conflicts() -> bool {
    let settings = Command::new("defaults")
        .args(["export", "com.apple.symbolichotkeys", "-"])
        .output()
        .map_err(|e| e.to_string())
        .and_then(|output| previous_input_source_on_ctrl_space(&output.stdout));
    settings.unwrap_or_else(|e| {
        log::error!("Could not read the keyboard shortcut settings: {e}");
        true
    })
}

/// Opens Keyboard in System Settings, where "Select the previous input
/// source" is turned off (Keyboard Shortcuts…, then Input Sources).
pub fn open_keyboard_settings() {
    open_settings(KEYBOARD_SETTINGS);
}

/// Opens System Settings at `pane`, one of its `x-apple.systempreferences:`
/// URLs.
fn open_settings(pane: &str) {
    if let Err(e) = Command::new("open").arg(pane).status() {
        log::error!("Could not open System Settings: {e}");
    }
}

/// Whether "Select the previous input source" is turned on for Ctrl + Space,
/// given macOS's keyboard shortcut settings as a plist
/// (`defaults export com.apple.symbolichotkeys -`).
fn previous_input_source_on_ctrl_space(settings: &[u8]) -> Result<bool, String> {
    let settings: Settings = plist::from_bytes(settings).map_err(|e| e.to_string())?;
    // Shortcuts never changed are missing, and macOS's default for this one
    // is on, on Ctrl + Space.
    let Some(shortcut) = settings.shortcuts.previous_input_source else {
        return Ok(true);
    };
    let keys = shortcut.value.map(|value| value.parameters);
    let on_ctrl_space = match keys.as_deref() {
        Some([_, key_code, modifiers, ..]) => {
            *key_code == SPACE_KEY_CODE && modifiers & ANY_MODIFIER == CONTROL
        }
        _ => true,
    };
    Ok(shortcut.enabled && on_ctrl_space)
}

/// The Space key's key code, as macOS stores it with a shortcut.
const SPACE_KEY_CODE: u64 = 49;
/// The modifier flags macOS stores with a shortcut: Control, and Control,
/// Option, Shift or Command.
const CONTROL: u64 = 0x4_0000;
const ANY_MODIFIER: u64 = 0x2_0000 | 0x4_0000 | 0x8_0000 | 0x10_0000;

/// The parts of macOS's keyboard shortcut settings the check reads.
#[derive(Deserialize)]
struct Settings {
    #[serde(rename = "AppleSymbolicHotKeys", default)]
    shortcuts: Shortcuts,
}

#[derive(Deserialize, Default)]
struct Shortcuts {
    /// macOS numbers its shortcuts; 60 is "Select the previous input source".
    #[serde(rename = "60")]
    previous_input_source: Option<Shortcut>,
}

/// One macOS shortcut: whether it is on, and its keys.
#[derive(Deserialize)]
struct Shortcut {
    enabled: bool,
    value: Option<ShortcutKeys>,
}

/// The keys of a macOS shortcut.
#[derive(Deserialize)]
struct ShortcutKeys {
    /// The character, the key code and the modifier flags.
    parameters: Vec<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Keyboard shortcut settings holding only "Select the previous input
    /// source" (macOS's shortcut 60), as `defaults export` prints them.
    fn settings_with_shortcut_60(enabled: bool, modifiers: u32) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>AppleSymbolicHotKeys</key>
	<dict>
		<key>60</key>
		<dict>
			<key>enabled</key>
			<{enabled}/>
			<key>value</key>
			<dict>
				<key>parameters</key>
				<array>
					<integer>32</integer>
					<integer>49</integer>
					<integer>{modifiers}</integer>
				</array>
				<key>type</key>
				<string>standard</string>
			</dict>
		</dict>
	</dict>
</dict>
</plist>"#
        )
    }

    const CONTROL: u32 = 262_144;
    const CONTROL_OPTION: u32 = 786_432;

    #[test]
    fn enabled_on_ctrl_space_conflicts() {
        let settings = settings_with_shortcut_60(true, CONTROL);

        assert_eq!(
            previous_input_source_on_ctrl_space(settings.as_bytes()),
            Ok(true)
        );
    }

    #[test]
    fn turned_off_does_not_conflict() {
        let settings = settings_with_shortcut_60(false, CONTROL);

        assert_eq!(
            previous_input_source_on_ctrl_space(settings.as_bytes()),
            Ok(false)
        );
    }

    #[test]
    fn moved_to_another_key_does_not_conflict() {
        let settings = settings_with_shortcut_60(true, CONTROL_OPTION);

        assert_eq!(
            previous_input_source_on_ctrl_space(settings.as_bytes()),
            Ok(false)
        );
    }

    #[test]
    fn never_changed_conflicts_as_macos_turns_it_on_by_default() {
        let settings = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict/>
</plist>"#;

        assert_eq!(
            previous_input_source_on_ctrl_space(settings.as_bytes()),
            Ok(true)
        );
    }
}
