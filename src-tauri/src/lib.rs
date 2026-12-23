mod config;
mod generic_mods;
mod guard;
mod integrity;
mod launcher;
mod lta_setup;
mod profiles;

use config::{auto_detect_into, load_config, save_config, AppConfig, AppMode};
use generic_mods::{CustomProfileResult, DiskUsageReport, ExternalModInfo, GenericModImportResult};
use guard::GuardStatus;
use integrity::IntegrityReport;
use launcher::LaunchResult;
use lta_setup::{LeagueProfileResult, LtaSetupResult};
use profiles::{CareerBackupInfo, CareerBackupResult, ProfileStatus};
use serde::Serialize;
use std::process::Command;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardState {
    pub config: AppConfig,
    pub guard: GuardStatus,
    pub integrity: IntegrityReport,
    pub profiles: ProfileStatus,
}

#[tauri::command]
fn get_dashboard_state() -> Result<DashboardState, String> {
    let cfg = load_config();
    let guard_status = guard::get_guard_status(&cfg.game_exe_name, &cfg.live_editor_exe_path);
    let integrity_report = integrity::scan_game_dir(&cfg)?;
    let profile_status = profiles::get_profile_status(&cfg);

    Ok(DashboardState {
        config: cfg,
        guard: guard_status,
        integrity: integrity_report,
        profiles: profile_status,
    })
}

#[tauri::command]
fn save_app_config(config: AppConfig) -> Result<AppConfig, String> {
    save_config(&config)?;
    Ok(config)
}

#[tauri::command]
fn auto_detect_config() -> Result<AppConfig, String> {
    let mut cfg = load_config();
    auto_detect_into(&mut cfg);
    save_config(&cfg)?;
    Ok(cfg)
}

#[tauri::command]
fn create_snapshot() -> Result<IntegrityReport, String> {
    let cfg = load_config();
    integrity::create_clean_snapshot(&cfg)
}

#[tauri::command]
fn quarantine_now() -> Result<usize, String> {
    let cfg = load_config();
    let status = guard::get_guard_status(&cfg.game_exe_name, &cfg.live_editor_exe_path);
    if status.game_running {
        return Err("Cierra FC 27 antes de mover archivos a la bóveda.".to_string());
    }
    integrity::quarantine_extra_files(&cfg)
}

#[tauri::command]
fn restore_quarantine() -> Result<usize, String> {
    let cfg = load_config();
    let status = guard::get_guard_status(&cfg.game_exe_name, &cfg.live_editor_exe_path);
    if status.game_running {
        return Err("Cierra FC 27 antes de restaurar archivos desde la bóveda.".to_string());
    }
    integrity::restore_quarantined_files(&cfg)
}

#[tauri::command]
fn clean_mod_cache() -> Result<usize, String> {
    let cfg = load_config();
    let status = guard::get_guard_status(&cfg.game_exe_name, &cfg.live_editor_exe_path);
    if status.game_running {
        return Err("Cierra FC 27 antes de limpiar la caché de mods.".to_string());
    }
    integrity::clean_mod_cache(&cfg)
}

#[tauri::command]
fn toggle_firewall(enable: bool) -> Result<bool, String> {
    let cfg = load_config();
    if enable {
        guard::enable_firewall_shield(&cfg.game_exe_path())?;
    } else {
        guard::disable_firewall_shield()?;
    }
    Ok(guard::is_firewall_rule_active())
}

#[tauri::command]
fn switch_active_profile(target: AppMode) -> Result<String, String> {
    let mut cfg = load_config();
    let status = guard::get_guard_status(&cfg.game_exe_name, &cfg.live_editor_exe_path);
    if status.game_running {
        return Err("Cierra FC 27 antes de cambiar el perfil de usuario.".to_string());
    }
    profiles::switch_profile(&mut cfg, target)
}

#[tauri::command]
fn launch_ut() -> Result<LaunchResult, String> {
    let mut cfg = load_config();
    launcher::launch_ut_mode(&mut cfg)
}

#[tauri::command]
fn launch_career() -> Result<LaunchResult, String> {
    let mut cfg = load_config();
    launcher::launch_career_mode(&mut cfg)
}

#[tauri::command]
fn setup_lta_preset(lta_dir: String) -> Result<LtaSetupResult, String> {
    let mut cfg = load_config();
    lta_setup::setup_lta_preset(&mut cfg, &lta_dir)
}

#[tauri::command]
fn apply_league_profile(
    league_id: String,
    include_closs: bool,
    start_in_2027: bool,
) -> Result<LeagueProfileResult, String> {
    let mut cfg = load_config();
    lta_setup::apply_league_profile(&mut cfg, &league_id, include_closs, start_in_2027)
}

#[tauri::command]
fn kill_mod_tools() -> Result<Vec<String>, String> {
    let cfg = load_config();
    guard::kill_forbidden_processes(&cfg.live_editor_exe_path)
}

#[tauri::command]
fn backup_career_saves() -> Result<CareerBackupResult, String> {
    let cfg = load_config();
    profiles::backup_career_saves(&cfg)
}

#[tauri::command]
fn open_backups_folder() -> Result<(), String> {
    let cfg = load_config();
    let dir = cfg.career_backups_dir();
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("No se pudo abrir carpeta de backups: {e}"))?;
    Command::new("explorer")
        .arg(&dir)
        .spawn()
        .map_err(|e| format!("Error abriendo el Explorador: {e}"))?;
    Ok(())
}

#[tauri::command]
fn list_library_mods() -> Result<Vec<ExternalModInfo>, String> {
    let cfg = load_config();
    generic_mods::list_library_mods(&cfg)
}

#[tauri::command]
fn import_external_mods(mod_paths: Vec<String>) -> Result<GenericModImportResult, String> {
    let cfg = load_config();
    generic_mods::import_external_mods(&cfg, mod_paths)
}

#[tauri::command]
fn create_custom_fmm_profile(
    profile_name: String,
    mod_file_names: Vec<String>,
) -> Result<CustomProfileResult, String> {
    let mut cfg = load_config();
    generic_mods::create_custom_fmm_profile(&mut cfg, profile_name, mod_file_names)
}

#[tauri::command]
fn list_career_backups() -> Vec<CareerBackupInfo> {
    let cfg = load_config();
    profiles::list_career_backups(&cfg)
}

#[tauri::command]
fn restore_career_backup(backup_name: String) -> Result<String, String> {
    let cfg = load_config();
    let status = guard::get_guard_status(&cfg.game_exe_name, &cfg.live_editor_exe_path);
    if status.game_running {
        return Err("Cierra FC 27 antes de restaurar un backup de Modo Carrera.".to_string());
    }
    profiles::restore_career_backup(&cfg, &backup_name)
}

#[tauri::command]
fn get_disk_usage() -> DiskUsageReport {
    let cfg = load_config();
    generic_mods::get_disk_usage(&cfg)
}

#[tauri::command]
fn create_desktop_shortcut() -> Result<String, String> {
    let exe_path = std::env::current_exe()
        .map_err(|e| format!("No se pudo detectar la ruta del ejecutable: {e}"))?;
    let desktop = dirs::desktop_dir()
        .ok_or_else(|| "No se pudo detectar la carpeta Escritorio.".to_string())?;
    let lnk_path = desktop.join("FC 27 Dual Launcher.lnk");

    let exe_str = exe_path.to_string_lossy().replace('\'', "''");
    let work_str = exe_path
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .to_string_lossy()
        .replace('\'', "''");
    let lnk_str = lnk_path.to_string_lossy().replace('\'', "''");

    let ps = format!(
        "$ws = New-Object -ComObject WScript.Shell; $s = $ws.CreateShortcut('{lnk_str}'); $s.TargetPath = '{exe_str}'; $s.WorkingDirectory = '{work_str}'; $s.IconLocation = '{exe_str},0'; $s.Description = 'FC 27 Dual Launcher'; $s.Save()"
    );

    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
        .output()
        .map_err(|e| format!("Error creando acceso directo: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "No se pudo crear el acceso directo: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    Ok(format!("Acceso directo creado en {}", lnk_path.display()))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            get_dashboard_state,
            save_app_config,
            auto_detect_config,
            create_snapshot,
            quarantine_now,
            restore_quarantine,
            clean_mod_cache,
            toggle_firewall,
            switch_active_profile,
            launch_ut,
            launch_career,
            setup_lta_preset,
            apply_league_profile,
            kill_mod_tools,
            backup_career_saves,
            open_backups_folder,
            list_library_mods,
            import_external_mods,
            create_custom_fmm_profile,
            list_career_backups,
            restore_career_backup,
            get_disk_usage,
            create_desktop_shortcut
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
