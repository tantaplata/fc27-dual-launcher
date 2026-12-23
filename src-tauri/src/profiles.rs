use crate::config::{save_config, AppConfig, AppMode};
use chrono::Local;
use serde::Serialize;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

/// Only swap `settings` (saves, squads, overrideAutodetect.lua) and `loc` (dynamicLocDB).
/// `fcsetup.ini` stays untouched in `%LOCALAPPDATA%\EA SPORTS FC 27` so graphics settings are shared.
const ISOLATED_SUBDIRS: &[&str] = &["settings", "loc"];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileStatus {
    pub active_profile: AppMode,
    pub career_backup_exists: bool,
    pub ut_backup_exists: bool,
    pub user_data_exists: bool,
    pub career_save_backups_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CareerBackupResult {
    pub backup_path: String,
    pub files_copied: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CareerBackupInfo {
    pub name: String,
    pub file_count: usize,
    pub size_mb: f64,
}

fn profile_folder_name(mode: &AppMode) -> Option<&'static str> {
    match mode {
        AppMode::Career => Some("career"),
        AppMode::Ut => Some("ut"),
        AppMode::Uninitialized => None,
    }
}

fn move_dir_safe(src: &Path, dst: &Path) -> Result<(), String> {
    if !src.exists() {
        return Ok(());
    }
    if dst.exists() {
        return Err(format!(
            "La carpeta destino de respaldo ya existe ({}). Resuelve el conflicto manualmente para no perder partidas.",
            dst.display()
        ));
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear carpeta padre {}: {e}", parent.display()))?;
    }

    if fs::rename(src, dst).is_ok() {
        return Ok(());
    }

    fs::create_dir_all(dst).map_err(|e| format!("Error creando destino {}: {e}", dst.display()))?;
    for entry in WalkDir::new(src).into_iter().filter_map(|e| e.ok()) {
        let rel = entry
            .path()
            .strip_prefix(src)
            .map_err(|e| format!("Error de ruta relativa: {e}"))?;
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)
                .map_err(|e| format!("Error creando subcarpeta {}: {e}", target.display()))?;
        } else if entry.file_type().is_file() {
            fs::copy(entry.path(), &target)
                .map_err(|e| format!("Error copiando archivo {}: {e}", entry.path().display()))?;
        }
    }
    fs::remove_dir_all(src)
        .map_err(|e| format!("Error limpiando origen {} tras copiar: {e}", src.display()))?;
    Ok(())
}

pub fn get_profile_status(cfg: &AppConfig) -> ProfileStatus {
    let profiles_dir = cfg.profiles_dir();
    let user_data = Path::new(&cfg.user_data_dir);
    let backups_dir = cfg.career_backups_dir();
    let career_save_backups_count = if backups_dir.exists() {
        fs::read_dir(&backups_dir)
            .map(|rd| rd.filter_map(|e| e.ok()).filter(|e| e.path().is_dir()).count())
            .unwrap_or(0)
    } else {
        0
    };

    ProfileStatus {
        active_profile: cfg.active_profile.clone(),
        career_backup_exists: profiles_dir.join("career").exists(),
        ut_backup_exists: profiles_dir.join("ut").exists(),
        user_data_exists: !cfg.user_data_dir.is_empty() && user_data.exists(),
        career_save_backups_count,
    }
}

/// Creates a timestamped backup copy of Career Mode's `settings` folder (only a few MB).
pub fn backup_career_saves(cfg: &AppConfig) -> Result<CareerBackupResult, String> {
    let src_settings = if cfg.active_profile == AppMode::Career {
        Path::new(&cfg.user_data_dir).join("settings")
    } else {
        cfg.profiles_dir().join("career").join("settings")
    };

    if !src_settings.exists() {
        return Err(
            "No se encontró una carpeta settings de Modo Carrera todavía. Juega y guarda una carrera primero."
                .to_string(),
        );
    }

    let stamp = Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    let dst_dir = cfg.career_backups_dir().join(format!("career_{stamp}"));
    fs::create_dir_all(&dst_dir)
        .map_err(|e| format!("No se pudo crear carpeta de backup {}: {e}", dst_dir.display()))?;

    let mut files_copied = 0;
    for entry in WalkDir::new(&src_settings).into_iter().filter_map(|e| e.ok()) {
        let rel = entry
            .path()
            .strip_prefix(&src_settings)
            .map_err(|e| format!("Error de ruta relativa: {e}"))?;
        let target = dst_dir.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)
                .map_err(|e| format!("Error creando carpeta {}: {e}", target.display()))?;
        } else if entry.file_type().is_file() {
            fs::copy(entry.path(), &target)
                .map_err(|e| format!("Error copiando {}: {e}", entry.path().display()))?;
            files_copied += 1;
        }
    }

    Ok(CareerBackupResult {
        backup_path: dst_dir.to_string_lossy().to_string(),
        files_copied,
    })
}

pub fn list_career_backups(cfg: &AppConfig) -> Vec<CareerBackupInfo> {
    let backups_dir = cfg.career_backups_dir();
    if !backups_dir.exists() {
        return Vec::new();
    }
    let mut items = Vec::new();
    if let Ok(rd) = fs::read_dir(&backups_dir) {
        for entry in rd.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                let mut file_count = 0usize;
                let mut total_bytes = 0u64;
                for sub in WalkDir::new(&path).into_iter().filter_map(|e| e.ok()) {
                    if sub.file_type().is_file() {
                        file_count += 1;
                        total_bytes += sub.metadata().map(|m| m.len()).unwrap_or(0);
                    }
                }
                let size_mb = ((total_bytes as f64) / (1024.0 * 1024.0) * 10.0).round() / 10.0;
                items.push(CareerBackupInfo {
                    name,
                    file_count,
                    size_mb,
                });
            }
        }
    }
    // Newest first (timestamped names sort descending)
    items.sort_by(|a, b| b.name.cmp(&a.name));
    items
}

pub fn restore_career_backup(cfg: &AppConfig, backup_name: &str) -> Result<String, String> {
    if backup_name.trim().is_empty()
        || backup_name.contains("..")
        || backup_name.contains('/')
        || backup_name.contains('\\')
    {
        return Err("Nombre de backup inválido.".to_string());
    }

    let src_backup = cfg.career_backups_dir().join(backup_name);
    if !src_backup.exists() || !src_backup.is_dir() {
        return Err(format!("No se encontró el backup '{backup_name}'."));
    }

    let target_settings = if cfg.active_profile == AppMode::Career {
        Path::new(&cfg.user_data_dir).join("settings")
    } else {
        cfg.profiles_dir().join("career").join("settings")
    };

    if target_settings.exists() {
        fs::remove_dir_all(&target_settings)
            .map_err(|e| format!("No se pudo limpiar settings actual de Carrera: {e}"))?;
    }

    copy_dir_recursive(&src_backup, &target_settings)?;
    Ok(format!(
        "Backup '{}' restaurado correctamente en tu Perfil Carrera.",
        backup_name
    ))
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    if !src.exists() {
        return Ok(());
    }
    fs::create_dir_all(dst).map_err(|e| format!("Error creando destino {}: {e}", dst.display()))?;
    for entry in WalkDir::new(src).into_iter().filter_map(|e| e.ok()) {
        let rel = entry
            .path()
            .strip_prefix(src)
            .map_err(|e| format!("Error de ruta relativa: {e}"))?;
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)
                .map_err(|e| format!("Error creando subcarpeta {}: {e}", target.display()))?;
        } else if entry.file_type().is_file() {
            fs::copy(entry.path(), &target)
                .map_err(|e| format!("Error copiando archivo {}: {e}", entry.path().display()))?;
        }
    }
    Ok(())
}

/// Removes vanilla `Squads*` files from a freshly cloned Career `settings` folder
/// so overhaul mods (like LTA 27) don't trigger "Squads 1 appears damaged" popups
/// while keeping the user's controller & camera profile intact.
fn remove_squads_files(settings_dir: &Path) {
    if !settings_dir.exists() {
        return;
    }
    if let Ok(rd) = fs::read_dir(settings_dir) {
        for entry in rd.filter_map(|e| e.ok()) {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name.starts_with("squads") {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

pub fn switch_profile(cfg: &mut AppConfig, target: AppMode) -> Result<String, String> {
    if target == AppMode::Uninitialized {
        return Err("No se puede cambiar al estado sin inicializar.".to_string());
    }

    if cfg.user_data_dir.is_empty() {
        return Err(
            "La carpeta de datos de usuario (%LOCALAPPDATA%\\EA SPORTS FC 27) no está configurada."
                .to_string(),
        );
    }

    if cfg.active_profile == target {
        return Ok(format!("El perfil activo ya es {:?} (fcsetup.ini compartido).", target));
    }

    let user_data = Path::new(&cfg.user_data_dir);
    let profiles_dir = cfg.profiles_dir();
    fs::create_dir_all(&profiles_dir)
        .map_err(|e| format!("No se pudo crear carpeta de perfiles: {e}"))?;
    fs::create_dir_all(user_data)
        .map_err(|e| format!("No se pudo asegurar carpeta de datos de usuario: {e}"))?;

    if cfg.active_profile == AppMode::Uninitialized {
        // Smart anti-corruption initialization:
        // Always preserve the user's original vanilla `settings` (camera, controls, profile)
        // for Ultimate Team so launching Career first NEVER wipes UT settings!
        if target == AppMode::Career {
            let ut_backup_root = profiles_dir.join("ut");
            for sub in ISOLATED_SUBDIRS {
                let active_sub = user_data.join(sub);
                let ut_sub = ut_backup_root.join(sub);
                if active_sub.exists() && !ut_sub.exists() {
                    copy_dir_recursive(&active_sub, &ut_sub)?;
                }
            }
            // Remove incompatible vanilla Squads files from Career copy so mods load cleanly
            remove_squads_files(&user_data.join("settings"));
            cfg.active_profile = AppMode::Career;
            save_config(cfg)?;
            return Ok(
                "Perfil inicializado: tus controles/cámara originales se preservaron intactos para UT, y se creó un perfil Carrera limpio para mods."
                    .to_string(),
            );
        } else {
            cfg.active_profile = AppMode::Ut;
            save_config(cfg)?;
            return Ok(
                "Perfil inicial asignado a UT conservando tus controles y cámara originales."
                    .to_string(),
            );
        }
    }

    // 1. Stash active profile's isolated subdirs (`settings` and `loc`)
    if let Some(current_name) = profile_folder_name(&cfg.active_profile) {
        let current_backup_root = profiles_dir.join(current_name);
        fs::create_dir_all(&current_backup_root)
            .map_err(|e| format!("Error preparando respaldo de perfil: {e}"))?;
        for sub in ISOLATED_SUBDIRS {
            let active_sub = user_data.join(sub);
            if active_sub.exists() {
                move_dir_safe(&active_sub, &current_backup_root.join(sub))?;
            }
        }
    }

    // 2. Restore target profile's isolated subdirs
    let target_name = profile_folder_name(&target).unwrap();
    let target_backup_root = profiles_dir.join(target_name);
    for sub in ISOLATED_SUBDIRS {
        let backup_sub = target_backup_root.join(sub);
        let active_sub = user_data.join(sub);
        if backup_sub.exists() {
            move_dir_safe(&backup_sub, &active_sub)?;
        }
    }

    cfg.active_profile = target.clone();
    save_config(cfg)?;

    Ok(format!(
        "Perfil cambiado a {:?} (settings y loc aislados; fcsetup.ini compartido).",
        target
    ))
}
