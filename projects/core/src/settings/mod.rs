//! The settings file: where it lives, reading it at start and writing it on every change.

use std::path::PathBuf;
use std::sync::Mutex;

use anyhow::{Context, Result};
use dp_protocol::controller::ControllerId;
use dp_protocol::settings::{AppSettings, ControllerSettings, Settings};

pub struct Store {
    path: PathBuf,
    data: Mutex<Settings>,
}

impl Store {
    pub fn default_path() -> PathBuf {
        dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("DualPleasure").join("settings.json")
    }

    /// Reads the file; a missing or broken one gives defaults (a broken one is kept aside).
    pub fn load(path: PathBuf) -> Self {
        let data = match std::fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str(&text) {
                Ok(settings) => settings,
                Err(err) => {
                    tracing::warn!(%err, "settings file is broken; starting from defaults");
                    let _ = std::fs::rename(&path, path.with_extension("json.broken"));
                    Settings::default()
                }
            },
            Err(_) => Settings::default(),
        };
        Self { path, data: Mutex::new(data) }
    }

    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    pub fn snapshot(&self) -> Settings {
        self.data.lock().expect("settings").clone()
    }

    pub fn controller(&self, id: &ControllerId) -> ControllerSettings {
        self.data.lock().expect("settings").controllers.get(id).cloned().unwrap_or_default()
    }

    pub async fn set_controller(&self, id: ControllerId, settings: ControllerSettings) -> Result<()> {
        self.data.lock().expect("settings").controllers.insert(id, settings);
        self.save().await
    }

    pub async fn set_app(&self, app: AppSettings) -> Result<()> {
        self.data.lock().expect("settings").app = app;
        self.save().await
    }

    async fn save(&self) -> Result<()> {
        let text = serde_json::to_string_pretty(&self.snapshot())?;
        if let Some(dir) = self.path.parent() {
            tokio::fs::create_dir_all(dir).await.context("creating the settings folder")?;
        }
        let tmp = self.path.with_extension("json.tmp");
        tokio::fs::write(&tmp, text).await.context("writing settings")?;
        tokio::fs::rename(&tmp, &self.path).await.context("replacing settings")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn round_trip_and_broken_file() {
        let dir = std::env::temp_dir().join(format!("dp-settings-{}", std::process::id()));
        let path = dir.join("settings.json");
        let _ = std::fs::remove_dir_all(&dir);

        let store = Store::load(path.clone());
        let id = ControllerId("aa:bb:cc:dd:ee:ff".into());
        let mut s = ControllerSettings::default();
        s.rumble.intensity = 150;
        store.set_controller(id.clone(), s.clone()).await.unwrap();
        assert_eq!(Store::load(path.clone()).controller(&id), s);

        std::fs::write(&path, "{ nope").unwrap();
        assert_eq!(Store::load(path.clone()).snapshot(), Settings::default());
        assert!(path.with_extension("json.broken").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
