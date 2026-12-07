use crate::models::{Preset, PresetKind, PresetPreferences, ZapretEngine};
use crate::{json_storage, paths, settings};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

pub fn discover_presets() -> Result<Vec<Preset>, String> {
    let mut presets = Vec::new();
    for root in preset_roots()? {
        if root.exists() {
            visit_classic_dir(&root, &root, &mut presets)?;
        }
    }
    visit_zapret2_presets(&paths::resources_zapret2_dir(), &mut presets)?;

    let preferences = load_preferences()?;
    for preset in &mut presets {
        if let Some(preference) = preferences.get(&preset.id) {
            preset.favorite = preference.favorite;
            preset.hidden = preference.hidden;
        }
    }
    presets.sort_by(|left, right| {
        right
            .favorite
            .cmp(&left.favorite)
            .then_with(|| left.hidden.cmp(&right.hidden))
            .then_with(|| {
                left.relative_path
                    .to_lowercase()
                    .cmp(&right.relative_path.to_lowercase())
            })
    });
    Ok(presets)
}

fn preset_roots() -> Result<Vec<PathBuf>, String> {
    let mut roots = vec![paths::resources_zapret_dir()];
    if let Ok(settings) = settings::load_settings() {
        for root in settings.custom_preset_roots {
            let path = PathBuf::from(root);
            if !roots
                .iter()
                .any(|existing| same_path_loose(existing, &path))
            {
                roots.push(path);
            }
        }
    }
    Ok(roots)
}

pub fn find_preset(preset_id: &str) -> Result<Preset, String> {
    discover_presets()?
        .into_iter()
        .find(|preset| preset.id == preset_id)
        .ok_or_else(|| "Preset not found".into())
}

pub fn set_favorite(preset_id: String, favorite: bool) -> Result<Vec<Preset>, String> {
    update_preference(preset_id, |preference| preference.favorite = favorite)?;
    discover_presets()
}

pub fn set_hidden(preset_id: String, hidden: bool) -> Result<Vec<Preset>, String> {
    update_preference(preset_id, |preference| preference.hidden = hidden)?;
    discover_presets()
}

fn update_preference(
    preset_id: String,
    update: impl FnOnce(&mut PresetPreferences),
) -> Result<(), String> {
    let mut preferences = load_preferences()?;
    let preference = preferences.entry(preset_id).or_default();
    update(preference);
    save_preferences(&preferences)
}

fn load_preferences() -> Result<HashMap<String, PresetPreferences>, String> {
    paths::ensure_data_layout().map_err(|error| error.to_string())?;
    let path = paths::preset_preferences_path();
    if !path.exists() {
        save_preferences(&HashMap::new())?;
        return Ok(HashMap::new());
    }

    let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
    match json_storage::parse(&text) {
        Ok(preferences) => {
            if text.starts_with('\u{feff}') {
                save_preferences(&preferences)?;
            }
            Ok(preferences)
        }
        Err(error) => {
            let backup = json_storage::backup_invalid(&path)?;
            let preferences = HashMap::new();
            save_preferences(&preferences)?;
            eprintln!(
                "Stored preset preferences were reset after a JSON error ({error}); backup: {}",
                backup.display()
            );
            Ok(preferences)
        }
    }
}

fn save_preferences(preferences: &HashMap<String, PresetPreferences>) -> Result<(), String> {
    paths::ensure_data_layout().map_err(|error| error.to_string())?;
    let text = serde_json::to_string_pretty(preferences).map_err(|error| error.to_string())?;
    json_storage::write_atomic(&paths::preset_preferences_path(), text.as_bytes())
}

fn visit_classic_dir(root: &Path, dir: &Path, presets: &mut Vec<Preset>) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if path.is_dir() {
            if root == paths::resources_zapret_dir() && path == root.join("flowseal") {
                let current = path.join(crate::flowseal::CLASSIC_VERSION);
                if current.is_dir() {
                    visit_classic_dir(root, &current, presets)?;
                }
            } else if !is_service_dir(&path) {
                visit_classic_dir(root, &path, presets)?;
            }
            continue;
        }

        if let Some(kind) = preset_kind(root, &path) {
            let relative = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let name = path
                .file_stem()
                .and_then(|name| name.to_str())
                .unwrap_or("Preset")
                .to_string();
            presets.push(Preset {
                id: stable_id(ZapretEngine::Classic, &classic_identity_path(&path)),
                name,
                path: path.to_string_lossy().to_string(),
                relative_path: relative,
                engine: ZapretEngine::Classic,
                kind,
                preset_version: crate::flowseal::is_bundled_classic(&path)
                    .then(|| format!("flowseal/{}", crate::flowseal::CLASSIC_VERSION)),
                favorite: false,
                hidden: false,
            });
        }
    }
    Ok(())
}

fn visit_zapret2_presets(root: &Path, presets: &mut Vec<Preset>) -> Result<(), String> {
    let preset_dir = root.join("presets");
    if !preset_dir.exists() {
        return Ok(());
    }

    let manifest =
        std::fs::read_to_string(root.join("manifest.json")).map_err(|error| error.to_string())?;
    let manifest: serde_json::Value =
        serde_json::from_str(&manifest).map_err(|error| error.to_string())?;
    let files = manifest["presetFiles"]
        .as_array()
        .ok_or("Missing Flowseal preset file list")?;
    for file in files {
        let file = file.as_str().ok_or("Invalid Flowseal preset filename")?;
        let filename = Path::new(file);
        if filename.file_name() != Some(filename.as_os_str())
            || filename.extension().and_then(|ext| ext.to_str()) != Some("txt")
        {
            return Err(format!("Invalid Flowseal preset filename: {file}"));
        }
        let path = preset_dir.join(file);
        if !path.is_file() {
            return Err(format!("Missing Flowseal preset file: {file}"));
        }
        let name = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("Preset")
            .to_string();
        presets.push(Preset {
            id: stable_id(ZapretEngine::Zapret2, &path),
            name,
            path: path.to_string_lossy().to_string(),
            relative_path: format!(
                "zapret2/presets/{}",
                path.file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or_default()
            ),
            engine: ZapretEngine::Zapret2,
            kind: PresetKind::Config,
            preset_version: Some(format!("Flowseal {}", crate::flowseal::ZAPRET2_VERSION)),
            favorite: false,
            hidden: false,
        });
    }
    Ok(())
}

fn preset_kind(root: &Path, path: &Path) -> Option<PresetKind> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    let kind = match ext.as_str() {
        "bat" => PresetKind::Bat,
        "cmd" => PresetKind::Cmd,
        _ => return None,
    };

    if is_service_script(path) || !looks_like_zapret_preset(root, path) {
        return None;
    }

    Some(kind)
}

fn looks_like_zapret_preset(root: &Path, path: &Path) -> bool {
    let Ok(relative) = path.strip_prefix(root) else {
        return false;
    };
    if relative
        .components()
        .any(|component| is_service_component(&component.as_os_str().to_string_lossy()))
    {
        return false;
    }

    if looks_like_named_preset(relative) {
        return true;
    }

    has_winws_hint(path)
}

fn looks_like_named_preset(relative: &Path) -> bool {
    let relative_text = relative
        .to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase();
    let stem = relative
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    relative_text.contains("/pre-configs/")
        || stem == "general"
        || stem.starts_with("general ")
        || stem.starts_with("general_")
        || stem.starts_with("general-")
        || stem.starts_with("discord")
        || stem.starts_with("youtube")
        || stem.starts_with("ultimate")
        || stem.starts_with("russia")
        || stem.starts_with("ubisoft")
        || stem.starts_with("preset")
        || stem.starts_with("aggressive")
        || stem.starts_with("gaming")
        || stem.starts_with("minimal")
        || stem.starts_with("smart")
        || stem.starts_with("stealth")
        || stem.starts_with("zapret")
}

fn has_winws_hint(path: &Path) -> bool {
    std::fs::read(path)
        .map(|content| contains_ascii_case_insensitive(&content, b"winws.exe"))
        .unwrap_or(false)
}

fn contains_ascii_case_insensitive(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() {
        return false;
    }

    haystack.windows(needle.len()).any(|window| {
        window
            .iter()
            .zip(needle)
            .all(|(left, right)| left.eq_ignore_ascii_case(right))
    })
}

fn is_service_dir(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(is_service_component)
        .unwrap_or(false)
}

fn is_service_component(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        ".git" | "bin" | "blockcheck" | "cygwin" | "docs" | "lists" | "utils"
    )
}

fn is_service_script(path: &Path) -> bool {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    matches!(
        file_name.as_str(),
        "service.bat"
            | "service.cmd"
            | "blockcheck.cmd"
            | "blockcheck.bat"
            | "switch_game_mode.cmd"
            | "switch_game_mode.bat"
            | "cygwin-admin.cmd"
            | "cygwin-admin.bat"
    )
}

fn stable_id(engine: ZapretEngine, path: &Path) -> String {
    let mut hasher = DefaultHasher::new();
    if engine == ZapretEngine::Zapret2 {
        engine.hash(&mut hasher);
    }
    path.to_string_lossy().to_lowercase().hash(&mut hasher);
    format!("preset-{:x}", hasher.finish())
}

/// Keep bundled Flowseal preset IDs stable when only the upstream version
/// directory changes.  Existing installations generated their IDs with
/// `flowseal/1.10.2`, so that path remains the permanent identity namespace.
/// The real path stored in `Preset::path` is left untouched.
fn classic_identity_path(path: &Path) -> PathBuf {
    let mut identity = PathBuf::new();
    let mut after_flowseal = false;

    for component in path.components() {
        let value = component.as_os_str();
        if after_flowseal {
            let is_version = value.to_str().is_some_and(|value| {
                !value.is_empty()
                    && value.chars().all(|character| {
                        character.is_ascii_digit() || matches!(character, '.' | '-' | '_')
                    })
            });
            identity.push(if is_version {
                std::ffi::OsStr::new("1.10.2")
            } else {
                value
            });
            after_flowseal = false;
            continue;
        }

        identity.push(value);
        after_flowseal = value
            .to_str()
            .is_some_and(|value| value.eq_ignore_ascii_case("flowseal"));
    }

    identity
}

fn same_path_loose(left: &Path, right: &Path) -> bool {
    left.to_string_lossy()
        .trim_end_matches(['\\', '/'])
        .eq_ignore_ascii_case(right.to_string_lossy().trim_end_matches(['\\', '/']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_flowseal_ids_survive_version_directory_updates() {
        let old = Path::new(r"C:\ZUI\resources\zapret\flowseal\1.10.2\general.bat");
        let new = Path::new(r"C:\ZUI\resources\zapret\flowseal\1.10.4\general.bat");

        assert_eq!(
            stable_id(ZapretEngine::Classic, old),
            stable_id(ZapretEngine::Classic, &classic_identity_path(new))
        );
    }

    #[test]
    fn custom_flowseal_directory_without_a_version_keeps_its_filename() {
        let path = Path::new(r"C:\presets\flowseal\general.bat");
        assert_eq!(classic_identity_path(path), path);
    }

    #[test]
    fn discovers_presets_for_both_engines() {
        let presets = discover_presets().expect("preset discovery");
        assert!(presets
            .iter()
            .any(|preset| preset.engine == ZapretEngine::Classic));
        assert!(presets
            .iter()
            .any(|preset| preset.engine == ZapretEngine::Zapret2));
    }

    #[test]
    fn zapret2_presets_are_config_files() {
        let presets = discover_presets().expect("preset discovery");
        let zapret2: Vec<&Preset> = presets
            .iter()
            .filter(|preset| preset.engine == ZapretEngine::Zapret2)
            .collect();
        let manifest: serde_json::Value = serde_json::from_slice(
            &std::fs::read(paths::resources_zapret2_dir().join("manifest.json"))
                .expect("Zapret 2 manifest"),
        )
        .expect("valid Zapret 2 manifest");
        let expected = manifest["presetCount"]
            .as_u64()
            .expect("manifest presetCount") as usize;
        assert_eq!(zapret2.len(), expected);
        assert!(zapret2
            .iter()
            .all(|preset| matches!(preset.kind, PresetKind::Config)));
        assert!(zapret2
            .iter()
            .all(|preset| preset.name.starts_with("Flowseal general")));
    }
}
