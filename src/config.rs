use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// Linear gain, where 1.0 is the calibrated playback level.
pub const MAX_VOLUME: f32 = 2.0;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct Tuning {
    pub tone: f32,
    pub pitch: f32,
    pub width: f32,
    pub smoothing: bool,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            tone: 0.0,
            pitch: 0.0,
            width: 0.45,
            smoothing: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
#[serde(default)]
pub struct Playback {
    pub volume: f32,
    pub keyboard: bool,
    pub releases: bool,
    pub mouse: bool,
    pub scroll: bool,
    pub click_style: usize,
    pub scroll_style: usize,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            volume: 0.35,
            keyboard: true,
            releases: true,
            mouse: true,
            scroll: true,
            click_style: 0,
            scroll_style: 0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub active_pack: String,
    pub mouse_pack: String,
    pub mouse_volume: Option<f32>,
    pub mouse_profiles: BTreeMap<String, Tuning>,
    pub sound_enabled: bool,
    pub muted: bool,
    // Older versions saved a guessed output_device even in automatic mode.
    // Only a deliberate selection in the new UI should pin an endpoint.
    pub output_override: Option<String>,
    pub autostart: Option<bool>,
    pub start_minimized: bool,
    pub playback: Playback,
    pub profiles: BTreeMap<String, Tuning>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            active_pack: crate::packs::DEFAULT_PACK.to_owned(),
            mouse_pack: crate::packs::DEFAULT_MOUSE_PACK.to_owned(),
            mouse_volume: None,
            mouse_profiles: BTreeMap::new(),
            sound_enabled: true,
            muted: false,
            output_override: None,
            autostart: None,
            start_minimized: false,
            playback: Playback::default(),
            profiles: BTreeMap::new(),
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
    pub fn tuning(&self) -> Tuning {
        self.profiles
            .get(&self.active_pack)
            .copied()
            .unwrap_or_default()
    }

    pub fn mouse_tuning(&self) -> Tuning {
        self.mouse_profiles
            .get(&self.mouse_pack)
            .copied()
            .unwrap_or_default()
    }

    pub fn mouse_gain(&self) -> f32 {
        self.mouse_volume.unwrap_or(self.playback.volume)
    }

    pub fn load() -> Self {
        let text = fs::read_to_string(config_path()).unwrap_or_default();
        Self::from_toml(&text)
    }

    fn from_toml(text: &str) -> Self {
        let mut config: Self = toml::from_str(text).unwrap_or_default();
        fn bounded(value: f32, min: f32, max: f32, fallback: f32) -> f32 {
            if value.is_finite() {
                value.clamp(min, max)
            } else {
                fallback
            }
        }
        let playback = &mut config.playback;
        playback.volume = bounded(playback.volume, 0., MAX_VOLUME, Playback::default().volume);
        if playback.click_style >= 6 {
            playback.click_style = 0;
        }
        if playback.scroll_style >= 6 {
            playback.scroll_style = 0;
        }
        // Older configs had one shared volume. Copy it once before the controls diverge.
        config.mouse_volume = Some(bounded(
            config.mouse_volume.unwrap_or(playback.volume),
            0.,
            MAX_VOLUME,
            playback.volume,
        ));
        for tuning in config
            .profiles
            .values_mut()
            .chain(config.mouse_profiles.values_mut())
        {
            tuning.pitch = bounded(tuning.pitch, -12., 12., 0.);
            tuning.tone = bounded(tuning.tone, -100., 100., 0.);
            tuning.width = bounded(tuning.width, 0., 1., 0.45);
        }
        config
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
    fn boosted_volume_survives_reload_and_stays_in_bounds() {
        for gain in [0.0, 0.35, 1.0, 1.5, MAX_VOLUME] {
            let mut config = Config::default();
            config.playback.volume = gain;
            let saved = toml::to_string(&config).unwrap();
            assert_eq!(Config::from_toml(&saved).playback.volume, gain);
        }
        for (value, expected) in [("-1.0", 0.), ("100.0", MAX_VOLUME), ("nan", 0.35)] {
            let text = format!("[playback]\nvolume = {value}");
            assert_eq!(Config::from_toml(&text).playback.volume, expected);
        }
    }

    #[test]
    fn fresh_settings_choose_independent_sounds() {
        let config = Config::from_toml("");
        assert_eq!(config.active_pack, "ember");
        assert_eq!(config.mouse_pack, "custard");
    }

    #[test]
    fn keyboard_and_mouse_settings_survive_migration_and_reload() {
        let mut config = Config::from_toml("[playback]\nvolume = 1.5");
        assert_eq!(config.mouse_gain(), 1.5);
        config.playback.volume = 0.75;
        assert_eq!(config.mouse_gain(), 1.5);
        config.active_pack = "bamboo".into();
        config.mouse_pack = "fx-glass_001".into();
        config
            .profiles
            .entry(config.active_pack.clone())
            .or_default()
            .pitch = 3.;
        config
            .mouse_profiles
            .entry(config.mouse_pack.clone())
            .or_default()
            .pitch = -4.;
        let mut saved = Config::from_toml(&toml::to_string_pretty(&config).unwrap());
        assert_eq!(saved.active_pack, "bamboo");
        assert_eq!(saved.mouse_pack, "fx-glass_001");
        assert_eq!(saved.playback.volume, 0.75);
        assert_eq!(saved.mouse_gain(), 1.5);
        assert_eq!(saved.tuning().pitch, 3.);
        assert_eq!(saved.mouse_tuning().pitch, -4.);
        saved.mouse_pack.clone_from(&saved.active_pack);
        assert_eq!(saved.mouse_tuning(), Tuning::default());
        assert_eq!(
            Config::from_toml("mouse_volume = 4.0").mouse_gain(),
            MAX_VOLUME
        );
    }

    #[test]
    fn profiles_retain_tuning_and_share_volume() {
        let mut config = Config::default();
        config.playback.volume = 0.72;
        config.profiles.insert(
            "velvet".into(),
            Tuning {
                pitch: 4.,
                smoothing: false,
                ..Tuning::default()
            },
        );
        let mut saved: Config = toml::from_str(&toml::to_string(&config).unwrap()).unwrap();
        assert_eq!(saved.tuning(), Tuning::default());
        saved.active_pack = "velvet".into();
        assert_eq!(saved.tuning().pitch, 4.);
        assert!(!saved.tuning().smoothing);
        assert_eq!(saved.playback.volume, 0.72);
    }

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
