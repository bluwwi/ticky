use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub active_pack: String,
    pub sound_enabled: bool,
    pub muted: bool,
    // Older versions saved a guessed output_device even in automatic mode.
    // Only a deliberate selection in the new UI should pin an endpoint.
    pub output_override: Option<String>,
    pub autostart: Option<bool>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            active_pack: crate::packs::DEFAULT_PACK.to_owned(),
            sound_enabled: true,
            muted: false,
            output_override: None,
            autostart: None,
        }
    }
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Ticky").join("config.toml")
}

impl Config {
    pub fn load() -> Self {
        fs::read_to_string(config_path())
            .ok()
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Could not create {parent:?}: {e}"))?;
        }
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, text).map_err(|e| format!("Could not write {tmp:?}: {e}"))?;
        fs::rename(&tmp, &path).map_err(|e| format!("Could not save {path:?}: {e}"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_output_does_not_pin_a_guessed_device() {
        let config: Config = toml::from_str("output_device = 'Speakers'\nmuted = true").unwrap();
        assert_eq!(config.output_override, None);
        assert!(config.muted);
    }

    #[test]
    fn output_choice_survives_saving_other_settings() {
        for choice in [None, Some("Headphones".to_owned())] {
            let config = Config {
                muted: true,
                output_override: choice.clone(),
                ..Config::default()
            };
            let saved = toml::to_string(&config).unwrap();
            assert_eq!(
                toml::from_str::<Config>(&saved).unwrap().output_override,
                choice
            );
        }
    }
}
