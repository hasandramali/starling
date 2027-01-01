//! Persistent log output and movement tracing, shared by launcher and game startup.
use serde::{Deserialize, Serialize};

/// Logging choices are independent of launcher profiles and touch presets.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub movement_trace: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            movement_trace: false,
        }
    }
}
impl Settings {
    pub fn load(home: &std::path::Path) -> Self {
        std::fs::read(home.join("starling-logging.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }
    pub fn apply(self) {
        crate::logging::configure_output(self.enabled, self.movement_trace);
    }
    /// Persist before changing output, so a failed save leaves the visible state unchanged.
    pub fn save_and_apply(self, home: &std::path::Path) -> std::io::Result<()> {
        std::fs::create_dir_all(home)?;
        let target = home.join("starling-logging.json");
        let temporary = target.with_extension("json.partial");
        std::fs::write(
            &temporary,
            serde_json::to_vec_pretty(&self).map_err(std::io::Error::other)?,
        )?;
        std::fs::rename(temporary, target)?;
        self.apply();
        Ok(())
    }
}
