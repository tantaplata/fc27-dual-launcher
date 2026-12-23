use crate::config::{save_config, AppConfig};
use crate::guard;
use crate::integrity;
use serde::Serialize;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtaSetupResult {
    pub steps: Vec<String>,
    pub fmm_exe_path: String,
    pub live_editor_exe_path: String,
    pub mandatory_mods_found: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeagueProfileResult {
    pub profile_name: String,
    pub mods_linked: usize,
    pub steps: Vec<String>,
}

struct LeagueSpec {
    id: &'static str,
    profile_name: &'static str,
    referee_mod: &'static str,
    background_mod: &'static str,
}

const LEAGUE_SPECS: &[LeagueSpec] = &[
    LeagueSpec {
        id: "chile",
        profile_name: "LTA Chile (Primera)",
        referee_mod: "LTA Arbitros Chile.fifamod",
        background_mod: "LTA Fondo Carrera Chile.fifamod",
    },
    LeagueSpec {
        id: "chile_b",
        profile_name: "LTA Chile B (Ascenso)",
        referee_mod: "LTA Arbitros Chile.fifamod",
        background_mod: "LTA Fondo Carrera Chile B.fifamod",
    },
    LeagueSpec {
        id: "argentina",
        profile_name: "LTA Argentina (LPF)",
        referee_mod: "LTA Arbitros Argentina.fifamod",
        background_mod: "LTA Fondo Carrera Argentina.fifamod",
    },
    LeagueSpec {
        id: "argentina_b",
        profile_name: "LTA Argentina B (Nacional)",
        referee_mod: "LTA Arbitros Argentina.fifamod",
        background_mod: "LTA Fondo Carrera Argentina B.fifamod",
    },
    LeagueSpec {
        id: "brasil",
        profile_name: "LTA Brasil (Serie A)",
        referee_mod: "LTA Arbitros Brasil.fifamod",
        background_mod: "LTA Fondo Carrera Brasil.fifamod",
    },
    LeagueSpec {
        id: "brasil_b",
        profile_name: "LTA Brasil B",
        referee_mod: "LTA Arbitros Brasil.fifamod",
        background_mod: "LTA Fondo Carrera Brasil B.fifamod",
    },
    LeagueSpec {
        id: "ecuador",
        profile_name: "LTA Ecuador (LigaPro A)",
        referee_mod: "LTA Arbitros Ecuador.fifamod",
        background_mod: "LTA Fondo Carrera Ecuador.fifamod",
    },
    LeagueSpec {
        id: "ecuador_b",
        profile_name: "LTA Ecuador B",
        referee_mod: "LTA Arbitros Ecuador.fifamod",
        background_mod: "LTA Fondo Carrera Ecuador B.fifamod",
    },
    LeagueSpec {
        id: "colombia",
        profile_name: "LTA Colombia (BetPlay)",
        referee_mod: "LTA Arbitros Colombia.fifamod",
        background_mod: "LTA Fondo Carrera Colombia.fifamod",
    },
    LeagueSpec {
        id: "mexico",
        profile_name: "LTA Mexico (Liga MX)",
        referee_mod: "LTA Arbitros Mexico.fifamod",
        background_mod: "LTA Fondo Carrera Mexico.fifamod",
    },
    LeagueSpec {
        id: "peru",
        profile_name: "LTA Peru (Liga 1)",
        referee_mod: "LTA Arbitros Peru.fifamod",
        background_mod: "LTA Fondo Carrera Peru.fifamod",
    },
    LeagueSpec {
        id: "uruguay",
        profile_name: "LTA Uruguay (Liga AUF)",
        referee_mod: "LTA Arbitros Uruguay.fifamod",
        background_mod: "LTA Fondo Carrera Uruguay.fifamod",
    },
    LeagueSpec {
        id: "paraguay",
        profile_name: "LTA Paraguay",
        referee_mod: "LTA Arbitros Paraguay.fifamod",
        background_mod: "LTA Fondo Carrera Paraguay.fifamod",
    },
    LeagueSpec {
        id: "bolivia",
        profile_name: "LTA Bolivia",
        referee_mod: "LTA Arbitros Bolivia.fifamod",
        background_mod: "LTA Fondo Carrera Bolivia.fifamod",
    },
    LeagueSpec {
        id: "venezuela",
        profile_name: "LTA Venezuela",
        referee_mod: "LTA Arbitros Venezuela.fifamod",
        background_mod: "LTA Fondo Carrera Venezuela.fifamod",
    },
];

fn find_file_recursive(root: &Path, exact_name_lower: &str) -> Option<PathBuf> {
    if !root.exists() {
        return None;
    }
    for entry in WalkDir::new(root)
        .max_depth(6)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            if entry.file_name().to_string_lossy().to_lowercase() == exact_name_lower {
                return Some(entry.path().to_path_buf());
            }
        }
    }
    None
}

fn find_zip_matching(dir: &Path, contains_lower: &str) -> Option<PathBuf> {
    let rd = fs::read_dir(dir).ok()?;
    for entry in rd.filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if name.ends_with(".zip") && name.contains(contains_lower) {
            return Some(entry.path());
        }
    }
    None
}

fn expand_zip(zip_path: &Path, dest_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("No se pudo crear carpeta {}: {e}", dest_dir.display()))?;

    let zip_str = zip_path.to_string_lossy().replace('\'', "''");
    let dst_str = dest_dir.to_string_lossy().replace('\'', "''");
    let ps_cmd = format!(
        "$ProgressPreference = 'SilentlyContinue'; Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
        zip_str, dst_str
    );

    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", &ps_cmd]);
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = cmd
        .output()
        .map_err(|e| format!("Error ejecutando PowerShell para extraer zip: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Error descomprimiendo {}: {stderr}", zip_path.display()));
    }
    Ok(())
}

/// Links a `.fifamod` (and any `.fifamod.1`, `.fifamod.2`, ... split parts) into `mod_library_dir`
/// using NTFS hardlinks (0 extra bytes) with copy fallback if across drives.
fn link_mod_with_parts(src_mod: &Path, mod_library_dir: &Path) -> Result<usize, String> {
    let mut linked = 0;
    let file_name = src_mod
        .file_name()
        .ok_or_else(|| "Nombre de mod inválido.".to_string())?
        .to_string_lossy()
        .to_string();

    let parent = src_mod
        .parent()
        .ok_or_else(|| "Carpeta padre del mod inválida.".to_string())?;

    let mut candidates = vec![src_mod.to_path_buf()];
    // Include multi-part split files (.fifamod.1, .fifamod.2, ...)
    for part in 1..=9 {
        let part_path = parent.join(format!("{file_name}.{part}"));
        if part_path.exists() {
            candidates.push(part_path);
        } else {
            break;
        }
    }

    for src in candidates {
        let name = src.file_name().unwrap();
        let dst = mod_library_dir.join(name);
        if dst.exists() {
            linked += 1;
            continue;
        }
        if fs::hard_link(&src, &dst).is_err() {
            fs::copy(&src, &dst)
                .map_err(|e| format!("Error copiando {}: {e}", src.display()))?;
        }
        linked += 1;
    }

    Ok(linked)
}

pub fn setup_lta_preset(cfg: &mut AppConfig, lta_dir_str: &str) -> Result<LtaSetupResult, String> {
    let lta_dir = Path::new(lta_dir_str.trim());
    if lta_dir_str.trim().is_empty() || !lta_dir.exists() {
        return Err("La carpeta de LTA MOD 27 seleccionada no existe.".to_string());
    }

    cfg.lta_mod_dir = lta_dir.to_string_lossy().to_string();
    let mut steps = Vec::new();
    let tools_dir = lta_dir.join("Tools");

    // 1. Locate or extract FIFA Mod Manager
    let fmm_dir = tools_dir.join("FIFA Mod Manager");
    let mut fmm_exe = find_file_recursive(&fmm_dir, "fifa mod manager.exe")
        .or_else(|| find_file_recursive(lta_dir, "fifa mod manager.exe"));

    if fmm_exe.is_none() {
        if let Some(fmm_zip) = find_zip_matching(lta_dir, "fifa mod manager") {
            expand_zip(&fmm_zip, &fmm_dir)?;
            fmm_exe = find_file_recursive(&fmm_dir, "fifa mod manager.exe");
            steps.push(format!(
                "FIFA Mod Manager extraído automáticamente en {}.",
                fmm_dir.display()
            ));
        }
    } else {
        steps.push("FIFA Mod Manager detectado y configurado.".to_string());
    }

    if let Some(ref p) = fmm_exe {
        cfg.fmm_exe_path = p.to_string_lossy().to_string();
    } else {
        steps.push(
            "Aviso: No se encontró FIFA Mod Manager (.exe ni .zip) dentro de esa carpeta."
                .to_string(),
        );
    }

    // 2. Locate or extract Live Editor (Launcher.exe)
    let le_dir = tools_dir.join("Live Editor");
    let mut le_exe = find_file_recursive(&le_dir, "launcher.exe");

    if le_exe.is_none() {
        if let Some(le_zip) = find_zip_matching(lta_dir, "le")
            .or_else(|| find_zip_matching(lta_dir, "live editor"))
        {
            expand_zip(&le_zip, &le_dir)?;
            le_exe = find_file_recursive(&le_dir, "launcher.exe");
            steps.push(format!(
                "Live Editor extraído automáticamente en {}.",
                le_dir.display()
            ));
        }
    } else {
        steps.push("Live Editor detectado y configurado.".to_string());
    }

    if let Some(ref p) = le_exe {
        cfg.live_editor_exe_path = p.to_string_lossy().to_string();
    } else {
        steps.push(
            "Aviso: No se encontró Live Editor (.zip ni Launcher.exe) dentro de esa carpeta."
                .to_string(),
        );
    }

    // 3. Apply recommended LTA 27 settings
    cfg.enable_firewall_shield = true;
    cfg.auto_quarantine_on_ut = true;
    cfg.launch_live_editor = true;
    cfg.auto_clean_cache_on_switch = true;
    save_config(cfg)?;
    steps.push(
        "Preset LTA 27 activado: Live Editor automático, Escudo Firewall, Bóveda 0 GB y limpieza automática de caché."
            .to_string(),
    );

    // 4. Verify mandatory LTA .fifamod files
    let mandatory_names = [
        "LTA MOD 27 V1.fifamod",
        "LTA Estadios V1.fifamod",
        "LTA Mascotas.fifamod",
    ];
    let mut mandatory_mods_found = Vec::new();
    for m in mandatory_names {
        if lta_dir.join(m).exists() {
            mandatory_mods_found.push(m.to_string());
        }
    }
    if mandatory_mods_found.len() == 3 {
        steps.push("Los 3 mods obligatorios de LTA 27 fueron verificados.".to_string());
    } else {
        steps.push(format!(
            "Mods obligatorios detectados: {}/3 ({}).",
            mandatory_mods_found.len(),
            mandatory_mods_found.join(", ")
        ));
    }

    // 5. Safely clean dynamicLocDB-*.xml & overrideAutodetect.lua if FC 27 is closed
    let status = guard::get_guard_status(&cfg.game_exe_name, &cfg.live_editor_exe_path);
    if status.game_running {
        steps.push(
            "FC 27 está abierto: limpieza de caché pospuesta.".to_string(),
        );
    } else {
        match integrity::clean_mod_cache(cfg) {
            Ok(n) if n > 0 => steps.push(format!(
                "Caché limpia: {n} archivo(s) (dynamicLocDB-*.xml / overrideAutodetect.lua) eliminados."
            )),
            Ok(_) => steps.push("Caché XML verificada y limpia.".to_string()),
            Err(e) => steps.push(format!("Aviso al limpiar caché: {e}")),
        }
    }

    Ok(LtaSetupResult {
        steps,
        fmm_exe_path: cfg.fmm_exe_path.clone(),
        live_editor_exe_path: cfg.live_editor_exe_path.clone(),
        mandatory_mods_found,
    })
}

/// Generates & activates a complete, correctly ordered LTA 27 league profile directly inside
/// FIFA Mod Manager 2.3.0's JSON config, using NTFS hardlinks (0 extra GB) on the same drive.
pub fn apply_league_profile(
    cfg: &mut AppConfig,
    league_id: &str,
    include_closs: bool,
    start_in_2027: bool,
) -> Result<LeagueProfileResult, String> {
    let status = guard::get_guard_status(&cfg.game_exe_name, &cfg.live_editor_exe_path);
    if status.forbidden_processes.iter().any(|p| p.to_lowercase().contains("fifa")) {
        return Err("Cierra FIFA Mod Manager antes de generar/actualizar el perfil de liga.".to_string());
    }

    let spec = LEAGUE_SPECS
        .iter()
        .find(|s| s.id == league_id)
        .ok_or_else(|| format!("Liga no reconocida: {league_id}"))?;

    if cfg.lta_mod_dir.is_empty() || !Path::new(&cfg.lta_mod_dir).exists() {
        return Err(
            "Primero selecciona tu carpeta de LTA MOD 27 con el botón 'Asistente LTA MOD 27 (1 clic)'."
                .to_string(),
        );
    }
    if cfg.fmm_exe_path.is_empty() || !Path::new(&cfg.fmm_exe_path).exists() {
        return Err(
            "FIFA Mod Manager.exe no está configurado. Ejecuta primero el Asistente LTA MOD 27."
                .to_string(),
        );
    }

    let lta_dir = Path::new(&cfg.lta_mod_dir);
    let fmm_exe = Path::new(&cfg.fmm_exe_path);
    let fmm_root = fmm_exe
        .parent()
        .ok_or_else(|| "No se pudo resolver la carpeta de FIFA Mod Manager.".to_string())?;

    let fmm_json_path = fmm_root.join("FIFA Mod Manager.json");
    let fmm_fc27_json_path = fmm_root.join("FIFA Mod Manager FC27.json");

    if !fmm_json_path.exists() {
        return Err(
            "Abre FIFA Mod Manager 1 vez y selecciona FC 27 para que genere FIFA Mod Manager.json."
                .to_string(),
        );
    }

    // Store ModLibraryPath on the SAME drive as LTA MOD 27 so NTFS hardlinks use 0 extra GB
    let mod_library_dir = lta_dir.join("Tools").join("Mods").join("FC27");
    fs::create_dir_all(&mod_library_dir)
        .map_err(|e| format!("No se pudo crear biblioteca de mods: {e}"))?;

    let mut steps = Vec::new();

    // Exact Orden Mods.png order (top to bottom; bottom has highest priority)
    let ordered_mods: Vec<(&str, bool)> = vec![
        ("LTA MOD 27 V1.fifamod", true),
        ("LTA Estadios V1.fifamod", true),
        ("LTA Mascotas.fifamod", true),
        ("LTA Realismo Americano.fifamod", true),
        ("LTA Carrera en 2027.fifamod", start_in_2027),
        ("LTA Hinchadas 1.fifamod", true),
        ("LTA Hinchadas 2.fifamod", true),
        ("LTA Intro Competiciones.fifamod", true),
        ("LTA Soundtrack.fifamod", true),
        ("LTA Mariano Closs.fifamod", include_closs),
        (spec.referee_mod, true),
        (spec.background_mod, true),
        ("LTA Cantera IA Faces.fifamod", true),
        ("LTA Pack de TV Total y Switcher.fifamod", true),
        ("LTA Setpieces OFF.fifamod", false),
    ];

    let mut applied_mods_json = Vec::new();
    let mut total_linked = 0;

    for (mod_filename, is_enabled) in ordered_mods {
        if let Some(src_path) = find_file_recursive(lta_dir, &mod_filename.to_lowercase()) {
            total_linked += link_mod_with_parts(&src_path, &mod_library_dir)?;
            let actual_name = src_path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string();
            applied_mods_json.push(json!({
                "ModFilePath": actual_name,
                "IsEnabled": is_enabled
            }));
        }
    }

    steps.push(format!(
        "{} archivos .fifamod enlazados en {} mediante hardlinks (0 GB extra).",
        total_linked,
        mod_library_dir.display()
    ));

    // Update FIFA Mod Manager FC27.json (ModLibraryPath + AutoLaunchLiveEditor)
    if fmm_fc27_json_path.exists() {
        let raw = fs::read_to_string(&fmm_fc27_json_path)
            .map_err(|e| format!("Error leyendo FIFA Mod Manager FC27.json: {e}"))?;
        let mut fc27_val: Value = serde_json::from_str(&raw)
            .map_err(|e| format!("JSON inválido en FIFA Mod Manager FC27.json: {e}"))?;

        fc27_val["ModLibraryPath"] = Value::String(mod_library_dir.to_string_lossy().to_string());
        if !cfg.live_editor_exe_path.is_empty() {
            fc27_val["LiveEditorConfig"]["AutoLaunchLiveEditor"] = Value::Bool(true);
            fc27_val["LiveEditorConfig"]["LauncherPath"] =
                Value::String(cfg.live_editor_exe_path.clone());
        }

        let pretty = serde_json::to_string_pretty(&fc27_val)
            .map_err(|e| format!("Error serializando FC27.json: {e}"))?;
        fs::write(&fmm_fc27_json_path, pretty)
            .map_err(|e| format!("Error guardando FC27.json: {e}"))?;
        steps.push("FIFA Mod Manager FC27.json actualizado (ModLibraryPath + AutoLaunchLiveEditor).".to_string());
    }

    // Update FIFA Mod Manager.json (create or replace league profile & select it)
    let raw_main = fs::read_to_string(&fmm_json_path)
        .map_err(|e| format!("Error leyendo FIFA Mod Manager.json: {e}"))?;
    let mut main_val: Value = serde_json::from_str(&raw_main)
        .map_err(|e| format!("JSON inválido en FIFA Mod Manager.json: {e}"))?;

    // Backup before modifying
    let _ = fs::write(fmm_root.join("FIFA Mod Manager.json.dualbak"), &raw_main);

    let new_profile = json!({
        "Name": spec.profile_name,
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
        "AppliedMods": applied_mods_json
    });

    let profiles_arr = main_val
        .get_mut("Profiles")
        .and_then(|p| p.get_mut("FC27"))
        .and_then(|a| a.as_array_mut())
        .ok_or_else(|| "Estructura Profiles.FC27 no encontrada en FIFA Mod Manager.json.".to_string())?;

    if let Some(existing) = profiles_arr
        .iter_mut()
        .find(|p| p.get("Name").and_then(|n| n.as_str()) == Some(spec.profile_name))
    {
        *existing = new_profile;
    } else {
        profiles_arr.push(new_profile);
    }

    main_val["LastUsedProfileName"]["FC27"] = Value::String(spec.profile_name.to_string());

    let pretty_main = serde_json::to_string_pretty(&main_val)
        .map_err(|e| format!("Error serializando FIFA Mod Manager.json: {e}"))?;
    fs::write(&fmm_json_path, pretty_main)
        .map_err(|e| format!("Error guardando FIFA Mod Manager.json: {e}"))?;

    cfg.selected_league = league_id.to_string();
    save_config(cfg)?;

    steps.push(format!(
        "Perfil '{}' creado y seleccionado en FIFA Mod Manager con el orden oficial de LTA 27. Solo pulsa Launch.",
        spec.profile_name
    ));

    Ok(LeagueProfileResult {
        profile_name: spec.profile_name.to_string(),
        mods_linked: total_linked,
        steps,
    })
}
