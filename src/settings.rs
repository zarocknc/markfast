//! Settings the app remembers between runs, in one readable JSON file.
//!
//! Every field has a default, so a settings file from an older version still
//! loads, and a corrupt one falls back to the defaults with a warning rather
//! than costing the user their window place.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Everything the app writes to disk about itself.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Settings {
    /// The window's last size and position, restored on the next launch.
    #[serde(default)]
    pub window: WindowGeometry,
    /// The folder the last open dialog started in.
    #[serde(default)]
    pub last_open_dir: Option<PathBuf>,
    /// The selected theme's id; empty or "system" follows the OS.
    #[serde(default)]
    pub theme: String,
}

/// The three fields [`fastframe_shell::window::Geometry`] keeps, in the
/// settings' own format (the type itself does not serialize).
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
pub struct WindowGeometry {
    #[serde(default)]
    pub size: Option<[f32; 2]>,
    #[serde(default)]
    pub position: Option<[f32; 2]>,
    #[serde(default)]
    pub maximized: bool,
}

impl WindowGeometry {
    /// The shell's type, for the viewport builder.
    #[must_use]
    pub fn geometry(self) -> fastframe_shell::window::Geometry {
        fastframe_shell::window::Geometry {
            size: self.size,
            position: self.position,
            maximized: self.maximized,
        }
    }
}

impl Settings {
    /// Loads the settings file, or the defaults when there is none or it is
    /// unreadable. A file edited in Notepad can start with a byte order mark;
    /// that is tolerated.
    #[must_use]
    pub fn load(path: Option<&Path>) -> Self {
        let Some(path) = path else {
            return Self::default();
        };
        let Ok(bytes) = std::fs::read(path) else {
            return Self::default();
        };
        let text = String::from_utf8_lossy(&bytes);
        let text = text.strip_prefix('\u{FEFF}').unwrap_or(&text);
        match serde_json::from_str(text) {
            Ok(settings) => settings,
            Err(error) => {
                log::warn!("{} unreadable, using defaults: {error}", path.display());
                Self::default()
            }
        }
    }

    /// The settings as JSON, for the file writer.
    #[must_use]
    pub fn encode(&self) -> Option<String> {
        serde_json::to_string_pretty(self).ok()
    }
}
