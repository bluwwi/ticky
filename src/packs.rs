use serde::Deserialize;
use std::path::{Path, PathBuf};

// IDs stay stable when a device's display name changes.
pub const DEFAULT_PACK: &str = "ember";
pub const DEFAULT_MOUSE_PACK: &str = "custard";

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Sounds {
    #[serde(default)]
    pub key_down: Vec<String>,
    #[serde(default)]
    pub key_up: Vec<String>,
    #[serde(default)]
    pub space: Vec<String>,
    #[serde(default)]
    pub enter: Vec<String>,
    #[serde(default)]
    pub backspace: Vec<String>,
    #[serde(default)]
    pub mouse_left: Vec<String>,
    #[serde(default)]
    pub mouse_right: Vec<String>,
    #[serde(default)]
    pub mouse_middle: Vec<String>,
    #[serde(default)]
    pub mouse_back: Vec<String>,
    #[serde(default)]
    pub mouse_forward: Vec<String>,
    #[serde(default)]
    pub mouse_wheel_up: Vec<String>,
    #[serde(default)]
    pub mouse_wheel_down: Vec<String>,
    #[serde(default)]
    pub mouse_wheel_left: Vec<String>,
    #[serde(default)]
    pub mouse_wheel_right: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct PackManifest {
    pub id: String,
    pub name: String,
    pub keyboard_name: Option<String>,
    pub bank: Option<String>,
    #[serde(default)]
    pub sounds: Sounds,
}

impl PackManifest {
    pub fn keyboard_label(&self) -> &str {
        self.keyboard_name.as_deref().unwrap_or(&self.name)
    }
}

#[derive(Clone, Debug)]
pub struct Pack {
    pub manifest: PackManifest,
    pub dir: PathBuf,
}

pub fn packs_dir() -> PathBuf {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("assets").join("packs"));
            candidates.push(dir.join("packs"));
        }
    }
    candidates.push(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("packs"),
    );

    candidates
        .into_iter()
        .find(|path| path.is_dir())
        .unwrap_or_else(|| PathBuf::from("assets").join("packs"))
}

#[derive(Deserialize)]
struct Library {
    clips: Vec<Effect>,
}

#[derive(Deserialize)]
struct Effect {
    id: String,
    name: String,
    keyboard_name: Option<String>,
}

fn load_effects(dir: PathBuf) -> Vec<Pack> {
    let Ok(text) = std::fs::read_to_string(dir.join("library.toml")) else {
        return Vec::new();
    };
    let Ok(library) = toml::from_str::<Library>(&text) else {
        return Vec::new();
    };
    library
        .clips
        .into_iter()
        .filter_map(|clip| {
            let file = format!("{}.wav", clip.id);
            if !dir.join(&file).is_file() {
                return None;
            }
            Some(Pack {
                dir: dir.clone(),
                manifest: PackManifest {
                    id: format!("fx-{}", clip.id),
                    name: clip.name,
                    keyboard_name: clip.keyboard_name,
                    sounds: Sounds {
                        key_down: vec![file.clone()],
                        key_up: vec![file],
                        ..Sounds::default()
                    },
                    ..PackManifest::default()
                },
            })
        })
        .collect()
}

pub fn load_packs() -> Vec<Pack> {
    let mut packs = Vec::new();
    let root = packs_dir();
    let Ok(entries) = std::fs::read_dir(&root) else {
        return packs;
    };

    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let manifest_path = dir.join("pack.toml");
        let Ok(text) = std::fs::read_to_string(&manifest_path) else {
            continue;
        };
        match toml::from_str::<PackManifest>(&text) {
            Ok(manifest) => packs.push(Pack { manifest, dir }),
            Err(err) => eprintln!("Ignoring {}: {err}", manifest_path.display()),
        }
    }

    // Show the default keyboard first, followed by the remaining banks.
    packs.sort_by_key(|pack| {
        (
            pack.manifest.id != DEFAULT_PACK,
            pack.manifest.name.to_lowercase(),
        )
    });
    packs.extend(load_effects(root.join("effects")));
    packs
}
