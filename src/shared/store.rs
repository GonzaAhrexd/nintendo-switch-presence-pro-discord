use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
pub enum System {
    Switch1,
    #[default]
    Switch2,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub favorites: Vec<String>,
    pub system: System,
    pub dark_mode: bool,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            favorites: Vec::new(),
            system: System::default(),
            dark_mode: true,
        }
    }
}

fn path() -> PathBuf {
    dirs::config_dir()
        .unwrap()
        .join("nintendo-switch-presence-pro")
        .join("store.json")
}

impl Store {
    pub fn load() -> Self {
        fs::read_to_string(path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let p = path();
        let _ = fs::create_dir_all(p.parent().unwrap());
        let _ = fs::write(p, serde_json::to_string_pretty(self).unwrap());
    }
}
