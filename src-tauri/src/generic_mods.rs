use crate::config::{save_config, AppConfig};
use crate::guard;
use serde::Serialize;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalModInfo {
    pub file_name: String,
    pub size_mb: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenericModImportResult {
    pub imported_count: usize,
    pub library_path: String,
    pub steps: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomProfileResult {
    pub profile_name: String,
    pub enabled_mods: usize,
    pub steps: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskUsageReport {
    pub mod_data_gb: f64,
    pub mod_data_location: String,
    pub fmm_library_gb: f64,
    pub fmm_library_path: String,
    pub duplicate_lib_gb: f64,
    pub duplicate_lib_path: String,
}

fn dir_size_gb(path: &Path) -> f64 {
    if !path.exists() {
        return 0.0;
    }
    let mut bytes = 0u64;
    for entry in walkdir::WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            bytes += entry.metadata().map(|m| m.len()).unwrap_or(0);
        }
    }
    ((bytes as f64) / (1024.0 * 1024.0 * 1024.0) * 100.0).round() / 100.0
}

pub fn get_disk_usage(cfg: &AppConfig) -> DiskUsageReport {
    let vault_dir = cfg.quarantine_dir();
    let active_mod_data = Path::new(&cfg.game_dir).join("FIFAModData");

    let (mod_data_gb, mod_data_location) = if !cfg.game_dir.is_empty() && active_mod_data.exists() {
        (dir_size_gb(&active_mod_data), active_mod_data.to_string_lossy().to_string())
    } else if vault_dir.exists() {
        (dir_size_gb(&vault_dir), vault_dir.to_string_lossy().to_string())
    } else {
        (0.0, String::new())
    };

    let (fmm_library_gb, fmm_library_path) = match resolve_fmm_paths(cfg)
        .and_then(|(_, _, fc27_json)| resolve_mod_library_dir(cfg, &fc27_json))
    {
        Ok(lib) => (dir_size_gb(&lib), lib.to_string_lossy().to_string()),
        Err(_) => (0.0, String::new()),
    };

    // Detect if FMM also left a duplicate copy in default `D:\FIFA Mod Manager\Mods\FC27`
    let default_dup = Path::new(r"D:\FIFA Mod Manager\Mods\FC27");
    let same_path = default_dup
        .to_string_lossy()
        .eq_ignore_ascii_case(&fmm_library_path);
    let (duplicate_lib_gb, duplicate_lib_path) = if default_dup.exists() && !same_path {
        let gb = dir_size_gb(default_dup);
        if gb > 0.0 {
            (gb, default_dup.to_string_lossy().to_string())
        } else {
            (0.0, String::new())
        }
    } else {
        (0.0, String::new())
    };

    DiskUsageReport {
        mod_data_gb,
        mod_data_location,
        fmm_library_gb,
        fmm_library_path,
        duplicate_lib_gb,
        duplicate_lib_path,
    }
}

fn resolve_fmm_paths(cfg: &AppConfig) -> Result<(PathBuf, PathBuf, PathBuf), String> {
    if cfg.fmm_exe_path.is_empty() || !Path::new(&cfg.fmm_exe_path).exists() {
        return Err(
            "FIFA Mod Manager.exe is not configured. Set its path in Settings first.".to_string(),
        );
    }
    let fmm_root = Path::new(&cfg.fmm_exe_path)
        .parent()
        .ok_or_else(|| "Invalid FIFA Mod Manager path.".to_string())?
        .to_path_buf();
    let fmm_json = fmm_root.join("FIFA Mod Manager.json");
    let fmm_fc27_json = fmm_root.join("FIFA Mod Manager FC27.json");
    Ok((fmm_root, fmm_json, fmm_fc27_json))
}

fn resolve_mod_library_dir(cfg: &AppConfig, fmm_fc27_json: &Path) -> Result<PathBuf, String> {
    if fmm_fc27_json.exists() {
        if let Ok(raw) = fs::read_to_string(fmm_fc27_json) {
            if let Ok(val) = serde_json::from_str::<Value>(&raw) {
                if let Some(lib_str) = val.get("ModLibraryPath").and_then(|v| v.as_str()) {
                    if !lib_str.trim().is_empty() {
                        let p = PathBuf::from(lib_str);
                        fs::create_dir_all(&p)
                            .map_err(|e| format!("Could not create mod library {}: {e}", p.display()))?;
                        return Ok(p);
                    }
                }
            }
        }
    }
    let fallback = PathBuf::from(&cfg.storage_dir).join("Mods").join("FC27");
    fs::create_dir_all(&fallback)
        .map_err(|e| format!("Could not create fallback mod library: {e}"))?;
    Ok(fallback)
}

pub fn list_library_mods(cfg: &AppConfig) -> Result<Vec<ExternalModInfo>, String> {
    let (_, _, fmm_fc27_json) = match resolve_fmm_paths(cfg) {
        Ok(p) => p,
        Err(_) => return Ok(Vec::new()),
    };
    let lib_dir = resolve_mod_library_dir(cfg, &fmm_fc27_json)?;
    let mut mods = Vec::new();
    if let Ok(rd) = fs::read_dir(&lib_dir) {
        for entry in rd.filter_map(|e| e.ok()) {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.to_lowercase().ends_with(".fifamod") {
                let size_mb = entry
                    .metadata()
                    .map(|m| (m.len() as f64) / (1024.0 * 1024.0))
                    .unwrap_or(0.0);
                mods.push(ExternalModInfo {
                    file_name: name,
                    size_mb: (size_mb * 10.0).round() / 10.0,
                });
            }
        }
    }
    mods.sort_by(|a, b| a.file_name.to_lowercase().cmp(&b.file_name.to_lowercase()));
    Ok(mods)
}

pub fn import_external_mods(
    cfg: &AppConfig,
    mod_paths: Vec<String>,
) -> Result<GenericModImportResult, String> {
    let (_, _, fmm_fc27_json) = resolve_fmm_paths(cfg)?;
    let lib_dir = resolve_mod_library_dir(cfg, &fmm_fc27_json)?;
    let mut imported_count = 0;
    let mut steps = Vec::new();

    for path_str in mod_paths {
        let src = Path::new(&path_str);
        if !src.exists() || !src.is_file() {
            continue;
        }
        let file_name = match src.file_name() {
            Some(n) => n.to_string_lossy().to_string(),
            None => continue,
        };
        let parent = src.parent().unwrap_or_else(|| Path::new("."));

        // Include split parts (.fifamod.1, .fifamod.2, ...)
        let mut group = vec![src.to_path_buf()];
        for part in 1..=9 {
            let p = parent.join(format!("{file_name}.{part}"));
            if p.exists() {
                group.push(p);
            } else {
                break;
            }
        }

        for item in group {
            let dst = lib_dir.join(item.file_name().unwrap());
            if !dst.exists() {
                if fs::hard_link(&item, &dst).is_err() {
                    fs::copy(&item, &dst)
                        .map_err(|e| format!("Error importing {}: {e}", item.display()))?;
                }
            }
        }
        imported_count += 1;
    }

    steps.push(format!(
        "{imported_count} mod(s) imported into {} (hardlinks used when on same drive).",
        lib_dir.display()
    ));

    Ok(GenericModImportResult {
        imported_count,
        library_path: lib_dir.to_string_lossy().to_string(),
        steps,
    })
}

pub fn create_custom_fmm_profile(
    cfg: &mut AppConfig,
    profile_name: String,
    mod_file_names: Vec<String>,
) -> Result<CustomProfileResult, String> {
    let status = guard::get_guard_status(&cfg.game_exe_name, &cfg.live_editor_exe_path);
    if status
        .forbidden_processes
        .iter()
        .any(|p| p.to_lowercase().contains("fifa"))
    {
        return Err("Close FIFA Mod Manager before creating or updating a profile.".to_string());
    }

    let trimmed = profile_name.trim();
    if trimmed.is_empty() {
        return Err("Enter a profile name.".to_string());
    }
    if mod_file_names.is_empty() {
        return Err("Select at least one .fifamod to include in the profile.".to_string());
    }

    let (fmm_root, fmm_json_path, _) = resolve_fmm_paths(cfg)?;
    if !fmm_json_path.exists() {
        return Err(
            "Open FIFA Mod Manager once and select FC 27 so it creates FIFA Mod Manager.json."
                .to_string(),
        );
    }

    let raw_main = fs::read_to_string(&fmm_json_path)
        .map_err(|e| format!("Error reading FIFA Mod Manager.json: {e}"))?;
    let mut main_val: Value = serde_json::from_str(&raw_main)
        .map_err(|e| format!("Invalid JSON in FIFA Mod Manager.json: {e}"))?;

    let _ = fs::write(fmm_root.join("FIFA Mod Manager.json.dualbak"), &raw_main);

    let applied_mods: Vec<Value> = mod_file_names
        .iter()
        .map(|name| {
            json!({
                "ModFilePath": name,
                "IsEnabled": true
            })
        })
        .collect();

    let new_profile = json!({
        "Name": trimmed,
        "GameSettings": {
            "AudioMixMode": 0,
            "ControllerDefault": 0,
            "DirectXSelect": 1,
            "FullScreen": true,
            "MsaaLevel": 0,
            "RenderingQuality": 0,
            "ResolutionHeight": 1080,
            "ResolutionWidth": 1920,
            "VoiceChat": true,
            "WaitForVsync": 0,
            "WindowedBorderless": false
        },
        "LocaleIniModFilePath": "",
        "LocaleIniIndex": -1,
        "AppliedMods": applied_mods
    });

    let profiles_arr = main_val
        .get_mut("Profiles")
        .and_then(|p| p.get_mut("FC27"))
        .and_then(|a| a.as_array_mut())
        .ok_or_else(|| "Profiles.FC27 not found in FIFA Mod Manager.json.".to_string())?;

    if let Some(existing) = profiles_arr
        .iter_mut()
        .find(|p| p.get("Name").and_then(|n| n.as_str()) == Some(trimmed))
    {
        *existing = new_profile;
    } else {
        profiles_arr.push(new_profile);
    }

    main_val["LastUsedProfileName"]["FC27"] = Value::String(trimmed.to_string());

    let pretty = serde_json::to_string_pretty(&main_val)
        .map_err(|e| format!("Error serializing FIFA Mod Manager.json: {e}"))?;
    fs::write(&fmm_json_path, pretty)
        .map_err(|e| format!("Error saving FIFA Mod Manager.json: {e}"))?;

    save_config(cfg)?;

    Ok(CustomProfileResult {
        profile_name: trimmed.to_string(),
        enabled_mods: mod_file_names.len(),
        steps: vec![format!(
            "Custom profile '{}' created and selected in FIFA Mod Manager ({} mods).",
            trimmed,
            mod_file_names.len()
        )],
    })
}
