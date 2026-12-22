//! The user's chosen networks and hotkey, stored as JSON.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::{env, fs, io};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub network_a: Option<String>,
    pub network_b: Option<String>,
    pub hotkey: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            network_a: None,
            network_b: None,
            hotkey: "Ctrl+Alt+KeyW".into(),
        }
    }
}

impl Config {
    pub fn default_path() -> Option<PathBuf> {
        let base = if cfg!(windows) {
            PathBuf::from(env::var_os("APPDATA")?)
        } else {
            PathBuf::from(env::var_os("HOME")?).join(".config")
        };
        Some(base.join("wifi-swap").join("config.json"))
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        match fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|e| format!("{} is not valid: {e}", path.display())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("Could not read {}: {e}", path.display())),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let write = || -> io::Result<()> {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            fs::write(path, serde_json::to_string_pretty(self)?)
        };
        write().map_err(|e| format!("Could not save {}: {e}", path.display()))
    }

    /// Both networks, once both are chosen.
    pub fn pair(&self) -> Option<(&str, &str)> {
        Some((self.network_a.as_deref()?, self.network_b.as_deref()?))
    }

    pub fn set_a(&mut self, name: &str) {
        assign(&mut self.network_a, &mut self.network_b, name);
    }

    pub fn set_b(&mut self, name: &str) {
        assign(&mut self.network_b, &mut self.network_a, name);
    }
}

/// Put `name` in `slot`; if the other slot already has it, exchange the two.
fn assign(slot: &mut Option<String>, other: &mut Option<String>, name: &str) {
    if other.as_deref() == Some(name) {
        *other = slot.take();
    }
    *slot = Some(name.into());
}
