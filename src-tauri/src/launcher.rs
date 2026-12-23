use crate::config::{AppConfig, AppMode, GamePlatform};
use crate::guard;
use crate::integrity;
use crate::profiles;
use serde::Serialize;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchResult {
    pub success: bool,
    pub mode: AppMode,
    pub steps: Vec<String>,
}

fn spawn_detached(exe_path: &Path) -> Result<(), String> {
    if !exe_path.exists() {
        return Err(format!("No se encontró el ejecutable: {}", exe_path.display()));
    }
    let mut cmd = Command::new(exe_path);
    if let Some(parent) = exe_path.parent() {
        cmd.current_dir(parent);
    }
    cmd.spawn()
        .map_err(|e| format!("No se pudo iniciar {}: {e}", exe_path.display()))?;
    Ok(())
}

pub fn launch_ut_mode(cfg: &mut AppConfig) -> Result<LaunchResult, String> {
    let mut steps = Vec::new();

    // 1. Check running processes (including exact Live Editor Launcher.exe path)
    let status = guard::get_guard_status(&cfg.game_exe_name, &cfg.live_editor_exe_path);
    if status.game_running {
        return Err("FC 27 está abierto. Ciérralo antes de cambiar a Modo Ultimate Team.".to_string());
    }
    if !status.forbidden_processes.is_empty() {
        return Err(format!(
            "BLOQUEADO POR SEGURIDAD: Cierra estas herramientas de mods antes de entrar a UT: {}",
            status.forbidden_processes.join(", ")
        ));
    }
    steps.push("Procesos verificados: sin herramientas de mods activas.".to_string());

    // 2. Integrity & instant same-drive quarantine check
    let report = integrity::scan_game_dir(cfg)?;
    if report.has_snapshot {
        if !report.extra_entries.is_empty() {
            if cfg.auto_quarantine_on_ut {
                let moved = integrity::quarantine_extra_files(cfg)?;
                steps.push(format!(
                    "Bóveda instantánea (0 GB extra): {moved} elemento(s) de mods apartados de la carpeta del juego."
                ));
            } else {
                return Err(format!(
                    "BLOQUEADO POR SEGURIDAD: Se detectaron {} elemento(s) ajenos al juego limpio ({}). Activa la cuarentena automática o límpialos primero.",
                    report.extra_entries.len(),
                    report.extra_entries.join(", ")
                ));
            }
        } else {
            steps.push("Integridad verificada: carpeta de instalación 100% limpia.".to_string());
        }
    } else {
        steps.push(
            "Aviso: No hay Snapshot Limpio creado todavía (créalo con el juego sin mods para máxima protección)."
                .to_string(),
        );
    }

    // 3. Switch user data profile (`settings` & `loc`) to UT while keeping `fcsetup.ini`
    // Remove ONLY 0-byte / ReadOnly dynamicLocDB-*.xml blocker files left by FIFA Mod Manager
    // so UT can freely download EA's real promo/objective strings.
    let prof_msg = profiles::switch_profile(cfg, AppMode::Ut)?;
    steps.push(prof_msg);

    if let Ok(removed) = integrity::clean_fmm_readonly_loc_blockers() {
        if removed > 0 {
            steps.push(format!(
                "Desbloqueados {removed} archivo(s) dynamicLocDB de 0 bytes/Solo lectura dejados por FMM (textos de UT restaurados)."
            ));
        }
    }

    // 4. Disable offline firewall shield
    if status.firewall_shield_active {
        guard::disable_firewall_shield()?;
        steps.push("Escudo Firewall desactivado: conexión online restaurada para UT.".to_string());
    } else {
        steps.push("Firewall limpio: sin bloqueo de red activo.".to_string());
    }

    // 5. Launch clean FC 27 via selected platform (EA App / Steam / Epic)
    let game_exe = cfg.game_exe_path();
    let ea_exe = Path::new(&cfg.ea_app_exe_path);

    match cfg.platform {
        GamePlatform::Steam if !cfg.steam_app_id.trim().is_empty() => {
            let uri = format!("steam://rungameid/{}", cfg.steam_app_id.trim());
            Command::new("cmd")
                .args(["/C", "start", "", &uri])
                .spawn()
                .map_err(|e| format!("No se pudo abrir Steam ({uri}): {e}"))?;
            steps.push(format!("Iniciando FC 27 limpio vía Steam ({uri})…"));
        }
        GamePlatform::Steam => {
            if game_exe.exists() {
                spawn_detached(&game_exe)?;
                steps.push(format!("Iniciando FC 27 limpio ({}) vía Steam/EA App…", cfg.game_exe_name));
            } else {
                return Err("Configura la carpeta de FC 27 o el Steam App ID en Configuración.".to_string());
            }
        }
        GamePlatform::Epic => {
            if game_exe.exists() {
                spawn_detached(&game_exe)?;
                steps.push(format!("Iniciando FC 27 limpio ({}) vía Epic/EA App…", cfg.game_exe_name));
            } else if !cfg.ea_app_exe_path.is_empty() && ea_exe.exists() {
                spawn_detached(ea_exe)?;
                steps.push("Iniciando EA App (lanzamiento Epic/EA)…".to_string());
            } else {
                return Err("Configura la ruta de FC 27 o de EA App en Configuración.".to_string());
            }
        }
        GamePlatform::EaApp => {
            if game_exe.exists() {
                spawn_detached(&game_exe)?;
                steps.push(format!("Iniciando FC 27 limpio ({}) vía EA App…", cfg.game_exe_name));
            } else if !cfg.ea_app_exe_path.is_empty() && ea_exe.exists() {
                spawn_detached(ea_exe)?;
                steps.push("Iniciando EA App (lanza FC 27 limpio desde tu biblioteca)…".to_string());
            } else {
                return Err(
                    "Configura la ruta de FC 27 o de EA App en Configuración antes de lanzar.".to_string(),
                );
            }
        }
    }

    Ok(LaunchResult {
        success: true,
        mode: AppMode::Ut,
        steps,
    })
}

pub fn launch_career_mode(cfg: &mut AppConfig) -> Result<LaunchResult, String> {
    let mut steps = Vec::new();

    // 1. Check game isn't already open
    let status = guard::get_guard_status(&cfg.game_exe_name, &cfg.live_editor_exe_path);
    if status.game_running {
        return Err("FC 27 está abierto. Ciérralo antes de cambiar a Modo Carrera.".to_string());
    }

    // 2. Restore quarantined mod folders/files instantly from same-drive vault
    let restored = integrity::restore_quarantined_files(cfg)?;
    if restored > 0 {
        steps.push(format!(
            "Bóveda restaurada al instante: {restored} elemento(s) de mods devueltos a la carpeta del juego."
        ));
    }

    // 3. Switch user data profile (`settings` & `loc`) to Career
    let prof_msg = profiles::switch_profile(cfg, AppMode::Career)?;
    steps.push(prof_msg);

    if cfg.auto_clean_cache_on_switch {
        if let Ok(n) = integrity::clean_mod_cache(cfg) {
            if n > 0 {
                steps.push(format!(
                    "Caché limpia automáticamente: {n} archivo(s) (dynamicLocDB / overrideAutodetect.lua) eliminados."
                ));
            }
        }
    }

    // 4. Enable offline firewall shield if configured
    if cfg.enable_firewall_shield {
        let game_exe = cfg.game_exe_path();
        if status.is_admin {
            guard::enable_firewall_shield(&game_exe)?;
            steps.push(
                "Escudo Anti-Ban ACTIVADO: FC27.exe bloqueado en Firewall para evitar conexión accidental a UT."
                    .to_string(),
            );
        } else {
            steps.push(
                "Aviso: Abre el launcher como Administrador para activar el bloqueo automático de Firewall."
                    .to_string(),
            );
        }
    }

    // 5. Launch Live Editor first (as recommended by LTA 27) and FIFA Mod Manager
    if cfg.launch_live_editor && !cfg.live_editor_exe_path.is_empty() {
        spawn_detached(Path::new(&cfg.live_editor_exe_path))?;
        steps.push("Live Editor iniciado (en espera del juego).".to_string());
    }

    if cfg.fmm_exe_path.is_empty() {
        return Err(
            "Configura la ruta de FIFA Mod Manager (.exe) en Configuración para lanzar Modo Carrera."
                .to_string(),
        );
    }
    spawn_detached(Path::new(&cfg.fmm_exe_path))?;
    steps.push("FIFA Mod Manager iniciado. Pulsa Launch con tus mods aplicados.".to_string());

    Ok(LaunchResult {
        success: true,
        mode: AppMode::Career,
        steps,
    })
}
