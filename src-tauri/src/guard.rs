use serde::Serialize;
use std::path::Path;
use std::process::Command;
use sysinfo::System;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub const FIREWALL_RULE_NAME: &str = "FC27_DualLauncher_OfflineShield";

const FORBIDDEN_MOD_PROCESSES: &[&str] = &[
    "fifamodmanager",
    "fifa mod manager",
    "liveeditor",
    "live_editor",
    "fc27_live_editor",
    "fcliveeditor",
    "cheatengine",
    "cheat engine",
    "frostymodmanager",
    "x64dbg",
    "x32dbg",
    "processhacker",
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GuardStatus {
    pub is_admin: bool,
    pub game_running: bool,
    pub forbidden_processes: Vec<String>,
    pub firewall_shield_active: bool,
}

fn hidden_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub fn check_is_admin() -> bool {
    #[cfg(target_os = "windows")]
    {
        hidden_command("net")
            .arg("session")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

pub fn scan_processes(game_exe_name: &str, live_editor_exe_path: &str) -> (bool, Vec<String>) {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let target_game = game_exe_name.to_lowercase();
    let le_path_norm = live_editor_exe_path.trim().replace('/', "\\").to_lowercase();
    let mut game_running = false;
    let mut forbidden = Vec::new();

    for proc_info in sys.processes().values() {
        let name_raw = proc_info.name().to_string_lossy().to_string();
        let name_lower = name_raw.to_lowercase();

        if !target_game.is_empty() && name_lower == target_game {
            game_running = true;
        }

        // Exact path match for Live Editor (whose binary is named Launcher.exe)
        if !le_path_norm.is_empty() {
            if let Some(exe_path) = proc_info.exe() {
                let proc_exe_norm = exe_path.to_string_lossy().replace('/', "\\").to_lowercase();
                if proc_exe_norm == le_path_norm {
                    let label = format!("{name_raw} (Live Editor)");
                    if !forbidden.contains(&label) {
                        forbidden.push(label);
                    }
                    continue;
                }
            }
        }

        if FORBIDDEN_MOD_PROCESSES
            .iter()
            .any(|pattern| name_lower.contains(pattern))
        {
            if !forbidden.contains(&name_raw) {
                forbidden.push(name_raw);
            }
        }
    }

    (game_running, forbidden)
}

pub fn is_firewall_rule_active() -> bool {
    #[cfg(target_os = "windows")]
    {
        let output = hidden_command("netsh")
            .args([
                "advfirewall",
                "firewall",
                "show",
                "rule",
                &format!("name={FIREWALL_RULE_NAME}"),
            ])
            .output();

        match output {
            Ok(out) => out.status.success(),
            Err(_) => false,
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

pub fn enable_firewall_shield(game_exe_path: &Path) -> Result<(), String> {
    if !check_is_admin() {
        return Err(
            "Se requieren permisos de Administrador para activar el Escudo Firewall.".to_string(),
        );
    }
    if !game_exe_path.exists() {
        return Err(format!(
            "No se encontró el ejecutable del juego en: {}",
            game_exe_path.display()
        ));
    }

    let _ = disable_firewall_shield_internal();

    let exe_str = game_exe_path.to_string_lossy().to_string();
    let output = hidden_command("netsh")
        .args([
            "advfirewall",
            "firewall",
            "add",
            "rule",
            &format!("name={FIREWALL_RULE_NAME}"),
            "dir=out",
            "action=block",
            &format!("program={exe_str}"),
            "enable=yes",
            "profile=any",
        ])
        .output()
        .map_err(|e| format!("Error ejecutando netsh: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(format!("Error creando regla de Firewall: {stderr} {stdout}"));
    }

    Ok(())
}

fn disable_firewall_shield_internal() -> Result<(), String> {
    let output = hidden_command("netsh")
        .args([
            "advfirewall",
            "firewall",
            "delete",
            "rule",
            &format!("name={FIREWALL_RULE_NAME}"),
        ])
        .output()
        .map_err(|e| format!("Error ejecutando netsh: {e}"))?;

    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if !stdout.to_lowercase().contains("no rules")
            && !stdout.to_lowercase().contains("ninguna regla")
        {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "No se pudo eliminar la regla de Firewall: {stderr} {stdout}"
            ));
        }
    }
    Ok(())
}

pub fn disable_firewall_shield() -> Result<(), String> {
    if !is_firewall_rule_active() {
        return Ok(());
    }
    if !check_is_admin() {
        return Err(
            "El Escudo Firewall está activo pero se requieren permisos de Administrador para desactivarlo."
                .to_string(),
        );
    }
    disable_firewall_shield_internal()
}

pub fn get_guard_status(game_exe_name: &str, live_editor_exe_path: &str) -> GuardStatus {
    let (game_running, forbidden_processes) = scan_processes(game_exe_name, live_editor_exe_path);
    GuardStatus {
        is_admin: check_is_admin(),
        game_running,
        forbidden_processes,
        firewall_shield_active: is_firewall_rule_active(),
    }
}

/// Terminates running mod tools (FIFA Mod Manager, Live Editor, Cheat Engine, etc.)
/// without touching FC 27 itself.
pub fn kill_forbidden_processes(live_editor_exe_path: &str) -> Result<Vec<String>, String> {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let le_path_norm = live_editor_exe_path.trim().replace('/', "\\").to_lowercase();
    let mut killed = Vec::new();

    for proc_info in sys.processes().values() {
        let name_raw = proc_info.name().to_string_lossy().to_string();
        let name_lower = name_raw.to_lowercase();

        let mut is_forbidden = FORBIDDEN_MOD_PROCESSES
            .iter()
            .any(|pattern| name_lower.contains(pattern));

        if !is_forbidden && !le_path_norm.is_empty() {
            if let Some(exe_path) = proc_info.exe() {
                let proc_exe_norm = exe_path.to_string_lossy().replace('/', "\\").to_lowercase();
                if proc_exe_norm == le_path_norm {
                    is_forbidden = true;
                }
            }
        }

        if is_forbidden && proc_info.kill() {
            if !killed.contains(&name_raw) {
                killed.push(name_raw);
            }
        }
    }

    Ok(killed)
}
