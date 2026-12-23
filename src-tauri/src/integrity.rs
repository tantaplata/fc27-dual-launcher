use crate::config::AppConfig;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanSnapshot {
    pub created_at: String,
    pub game_dir: String,
    #[serde(default)]
    pub top_level_entries: HashSet<String>,
    pub files: HashSet<String>,
    #[serde(default)]
    pub exe_size: Option<u64>,
    #[serde(default)]
    pub exe_modified_secs: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrityReport {
    pub has_snapshot: bool,
    pub snapshot_created_at: Option<String>,
    pub snapshot_file_count: usize,
    pub extra_entries: Vec<String>,
    pub quarantined_entries: Vec<String>,
    pub is_clean: bool,
    pub title_update_detected: bool,
}

fn read_exe_fingerprint(exe_path: &Path) -> (Option<u64>, Option<u64>) {
    match fs::metadata(exe_path) {
        Ok(meta) => {
            let size = Some(meta.len());
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs());
            (size, mtime)
        }
        Err(_) => (None, None),
    }
}

fn normalize_rel(base: &Path, path: &Path) -> Option<String> {
    path.strip_prefix(base)
        .ok()
        .map(|p| p.to_string_lossy().replace('\\', "/").to_lowercase())
}

pub fn load_snapshot(cfg: &AppConfig) -> Option<CleanSnapshot> {
    let path = cfg.snapshot_path();
    if !path.exists() {
        return None;
    }
    let content = fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

pub fn create_clean_snapshot(cfg: &AppConfig) -> Result<IntegrityReport, String> {
    let game_dir = Path::new(&cfg.game_dir);
    if cfg.game_dir.is_empty() || !game_dir.exists() {
        return Err(
            "La carpeta de instalación de FC 27 no existe o no está configurada.".to_string(),
        );
    }

    let mut top_level_entries = HashSet::new();
    if let Ok(rd) = fs::read_dir(game_dir) {
        for entry in rd.filter_map(|e| e.ok()) {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            // Never treat FIFAModData as part of a clean vanilla game
            if name != "fifamoddata" {
                top_level_entries.insert(name);
            }
        }
    }

    let mut files = HashSet::new();
    for entry in WalkDir::new(game_dir).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if let Some(rel) = normalize_rel(game_dir, entry.path()) {
                if !rel.starts_with("fifamoddata/") {
                    files.insert(rel);
                }
            }
        }
    }

    let (exe_size, exe_modified_secs) = read_exe_fingerprint(&cfg.game_exe_path());

    let snapshot = CleanSnapshot {
        created_at: Utc::now().to_rfc3339(),
        game_dir: cfg.game_dir.clone(),
        top_level_entries,
        files,
        exe_size,
        exe_modified_secs,
    };

    let snap_path = cfg.snapshot_path();
    if let Some(parent) = snap_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Error creando carpeta de almacenamiento: {e}"))?;
    }
    let json = serde_json::to_string_pretty(&snapshot)
        .map_err(|e| format!("Error serializando snapshot: {e}"))?;
    fs::write(&snap_path, json).map_err(|e| format!("Error guardando snapshot: {e}"))?;

    scan_game_dir(cfg)
}

/// Lists top-level entries inside the same-drive vault (e.g. `FIFAModData/` counts as 1 entry).
pub fn list_quarantined_entries(cfg: &AppConfig) -> Vec<String> {
    let q_dir = cfg.quarantine_dir();
    if !q_dir.exists() {
        return Vec::new();
    }
    let mut list = Vec::new();
    if let Ok(rd) = fs::read_dir(&q_dir) {
        for entry in rd.filter_map(|e| e.ok()) {
            let name = entry.file_name().to_string_lossy().to_string();
            if entry.path().is_dir() {
                list.push(format!("{name}/"));
            } else {
                list.push(name);
            }
        }
    }
    list.sort();
    list
}

pub fn scan_game_dir(cfg: &AppConfig) -> Result<IntegrityReport, String> {
    let quarantined_entries = list_quarantined_entries(cfg);
    let snapshot = match load_snapshot(cfg) {
        Some(s) => s,
        None => {
            return Ok(IntegrityReport {
                has_snapshot: false,
                snapshot_created_at: None,
                snapshot_file_count: 0,
                extra_entries: Vec::new(),
                quarantined_entries,
                is_clean: false,
                title_update_detected: false,
            });
        }
    };

    let game_dir = Path::new(&cfg.game_dir);
    let mut extra_entries = Vec::new();
    let mut skipped_top_dirs = HashSet::new();

    if !cfg.game_dir.is_empty() && game_dir.exists() {
        // 1. Check top-level extra directories first (e.g., FIFAModData) so we handle them atomically
        if let Ok(rd) = fs::read_dir(game_dir) {
            for entry in rd.filter_map(|e| e.ok()) {
                let path = entry.path();
                let name_orig = entry.file_name().to_string_lossy().to_string();
                let name_lower = name_orig.to_lowercase();
                if path.is_dir() && !snapshot.top_level_entries.contains(&name_lower) {
                    extra_entries.push(format!("{name_orig}/"));
                    skipped_top_dirs.insert(name_lower);
                }
            }
        }

        // 2. Scan remaining files inside original directories for stray DLLs/mods
        for entry in WalkDir::new(game_dir)
            .into_iter()
            .filter_entry(|e| {
                if e.depth() == 1 && e.file_type().is_dir() {
                    let name_lower = e.file_name().to_string_lossy().to_lowercase();
                    return !skipped_top_dirs.contains(&name_lower);
                }
                true
            })
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                if let Some(rel_lower) = normalize_rel(game_dir, entry.path()) {
                    if !snapshot.files.contains(&rel_lower) {
                        if let Ok(rel_orig) = entry.path().strip_prefix(game_dir) {
                            extra_entries.push(rel_orig.to_string_lossy().replace('\\', "/"));
                        }
                    }
                }
            }
        }
    }

    extra_entries.sort();
    let is_clean = extra_entries.is_empty();

    // Detect EA Title Update by comparing FC27.exe size/mtime against clean snapshot
    let (cur_size, cur_mtime) = read_exe_fingerprint(&cfg.game_exe_path());
    let title_update_detected = match (snapshot.exe_size, snapshot.exe_modified_secs, cur_size, cur_mtime) {
        (Some(s1), Some(m1), Some(s2), Some(m2)) => s1 != s2 || m1 != m2,
        _ => false,
    };

    Ok(IntegrityReport {
        has_snapshot: true,
        snapshot_created_at: Some(snapshot.created_at),
        snapshot_file_count: snapshot.files.len(),
        extra_entries,
        quarantined_entries,
        is_clean,
        title_update_detected,
    })
}

fn move_path_atomic(src: &Path, dst: &Path) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear directorio destino {}: {e}", parent.display()))?;
    }
    if dst.exists() {
        return Err(format!(
            "Ya existe un elemento en {} — resuélvelo para no sobrescribir archivos.",
            dst.display()
        ));
    }
    // Same-drive atomic rename: < 1 ms and 0 extra bytes even for 15 GB FIFAModData
    if fs::rename(src, dst).is_ok() {
        return Ok(());
    }

    if src.is_file() {
        fs::copy(src, dst).map_err(|e| format!("Error copiando {}: {e}", src.display()))?;
        fs::remove_file(src).map_err(|e| format!("Error eliminando {}: {e}", src.display()))?;
        Ok(())
    } else {
        Err(format!(
            "No se pudo mover atómicamente la carpeta {} -> {}. Asegúrate de que el juego esté cerrado.",
            src.display(),
            dst.display()
        ))
    }
}

fn prune_empty_dirs(root: &Path) {
    let mut dirs: Vec<PathBuf> = WalkDir::new(root)
        .min_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_dir())
        .map(|e| e.path().to_path_buf())
        .collect();
    dirs.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for d in dirs {
        let _ = fs::remove_dir(&d);
    }
}

pub fn quarantine_extra_files(cfg: &AppConfig) -> Result<usize, String> {
    let report = scan_game_dir(cfg)?;
    if !report.has_snapshot {
        return Err(
            "Aún no existe un Snapshot Limpio. Crea uno con el juego sin mods antes de usar la cuarentena."
                .to_string(),
        );
    }

    let game_dir = Path::new(&cfg.game_dir);
    let q_dir = cfg.quarantine_dir();
    let mut moved = 0;

    for rel in &report.extra_entries {
        let clean_rel = rel.trim_end_matches('/');
        let src = game_dir.join(clean_rel);
        let dst = q_dir.join(clean_rel);
        if src.exists() {
            move_path_atomic(&src, &dst)?;
            moved += 1;
        }
    }

    Ok(moved)
}

pub fn restore_quarantined_files(cfg: &AppConfig) -> Result<usize, String> {
    let q_dir = cfg.quarantine_dir();
    if !q_dir.exists() {
        return Ok(0);
    }

    let game_dir = Path::new(&cfg.game_dir);
    if cfg.game_dir.is_empty() || !game_dir.exists() {
        return Err("La carpeta de instalación de FC 27 no existe.".to_string());
    }

    let mut restored = 0;
    if let Ok(rd) = fs::read_dir(&q_dir) {
        for entry in rd.filter_map(|e| e.ok()) {
            let src = entry.path();
            let dst = game_dir.join(entry.file_name());
            if src.exists() {
                move_path_atomic(&src, &dst)?;
                restored += 1;
            }
        }
    }

    prune_empty_dirs(&q_dir);
    Ok(restored)
}

/// Returns the real FC 27 dynamicLocDB cache folder (`%LOCALAPPDATA%\Temp\EA SPORTS FC 27\cache0\data\loc`).
fn temp_dynamic_loc_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|p| {
        p.join("Temp")
            .join("EA SPORTS FC 27")
            .join("cache0")
            .join("data")
            .join("loc")
    })
}

/// Removes ONLY 0-byte or ReadOnly `dynamicLocDB-*.xml` blocker files left by FIFA Mod Manager
/// so Ultimate Team can download real promo/objective strings from EA servers.
pub fn clean_fmm_readonly_loc_blockers() -> Result<usize, String> {
    let loc_dir = match temp_dynamic_loc_dir() {
        Some(d) if d.exists() => d,
        _ => return Ok(0),
    };

    let mut removed = 0;
    if let Ok(rd) = fs::read_dir(&loc_dir) {
        for entry in rd.filter_map(|e| e.ok()) {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name.starts_with("dynamiclocdb-") && name.ends_with(".xml") {
                let path = entry.path();
                if let Ok(meta) = fs::metadata(&path) {
                    let is_dummy = meta.len() == 0 || meta.permissions().readonly();
                    if is_dummy {
                        let mut perms = meta.permissions();
                        perms.set_readonly(false);
                        let _ = fs::set_permissions(&path, perms);
                        if fs::remove_file(&path).is_ok() {
                            removed += 1;
                        }
                    }
                }
            }
        }
    }
    Ok(removed)
}

/// Safely cleans FC 27 mod cache files (`Temp\EA SPORTS FC 27\cache0\data\loc\dynamicLocDB-*.xml`
/// and `settings\overrideAutodetect.lua`) without touching career saves, squads, or `fcsetup.ini`.
pub fn clean_mod_cache(cfg: &AppConfig) -> Result<usize, String> {
    let mut removed = 0;

    // 1. Remove settings\overrideAutodetect.lua
    if !cfg.user_data_dir.is_empty() {
        let user_data = Path::new(&cfg.user_data_dir);
        let override_lua = user_data.join("settings").join("overrideAutodetect.lua");
        if override_lua.exists() {
            if let Ok(mut perms) = fs::metadata(&override_lua).map(|m| m.permissions()) {
                perms.set_readonly(false);
                let _ = fs::set_permissions(&override_lua, perms);
            }
            fs::remove_file(&override_lua)
                .map_err(|e| format!("No se pudo eliminar overrideAutodetect.lua: {e}"))?;
            removed += 1;
        }
    }

    // 2. Remove dynamicLocDB-*.xml in Temp\EA SPORTS FC 27\cache0\data\loc (clearing read-only flag)
    if let Some(loc_dir) = temp_dynamic_loc_dir() {
        if loc_dir.exists() {
            if let Ok(rd) = fs::read_dir(&loc_dir) {
                for entry in rd.filter_map(|e| e.ok()) {
                    let name = entry.file_name().to_string_lossy().to_lowercase();
                    if name.starts_with("dynamiclocdb-") && name.ends_with(".xml") {
                        let path = entry.path();
                        if let Ok(mut perms) = fs::metadata(&path).map(|m| m.permissions()) {
                            perms.set_readonly(false);
                            let _ = fs::set_permissions(&path, perms);
                        }
                        fs::remove_file(&path)
                            .map_err(|e| format!("No se pudo eliminar {}: {e}", path.display()))?;
                        removed += 1;
                    }
                }
            }
        }
    }

    Ok(removed)
}
