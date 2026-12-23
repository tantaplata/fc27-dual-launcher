use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AppMode {
    Career,
    Ut,
    Uninitialized,
}

impl Default for AppMode {
    fn default() -> Self {
        AppMode::Uninitialized
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum GamePlatform {
    EaApp,
    Steam,
    Epic,
}

impl Default for GamePlatform {
    fn default() -> Self {
        GamePlatform::EaApp
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub platform: GamePlatform,
    #[serde(default)]
    pub steam_app_id: String,
    pub game_dir: String,
    pub game_exe_name: String,
    pub fmm_exe_path: String,
    pub live_editor_exe_path: String,
    pub ea_app_exe_path: String,
    pub user_data_dir: String,
    pub storage_dir: String,
    #[serde(default)]
    pub lta_mod_dir: String,
    #[serde(default = "default_league")]
    pub selected_league: String,
    pub active_profile: AppMode,
    pub enable_firewall_shield: bool,
    pub auto_quarantine_on_ut: bool,
    pub launch_live_editor: bool,
    #[serde(default = "default_true")]
    pub auto_clean_cache_on_switch: bool,
}

fn default_true() -> bool {
    true
}

fn default_league() -> String {
    "chile".to_string()
}

fn default_language() -> String {
    "es".to_string()
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut cfg = Self {
            language: default_language(),
            platform: GamePlatform::EaApp,
            steam_app_id: String::new(),
            game_dir: String::new(),
            game_exe_name: "FC27.exe".to_string(),
            fmm_exe_path: String::new(),
            live_editor_exe_path: String::new(),
            ea_app_exe_path: String::new(),
            user_data_dir: String::new(),
            storage_dir: default_storage_dir().to_string_lossy().to_string(),
            lta_mod_dir: String::new(),
            selected_league: default_league(),
            active_profile: AppMode::Uninitialized,
            enable_firewall_shield: true,
            auto_quarantine_on_ut: true,
            launch_live_editor: true,
            auto_clean_cache_on_switch: true,
        };
        auto_detect_into(&mut cfg);
        cfg
    }
}

pub fn default_storage_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("FC27DualLauncher")
}

pub fn config_file_path() -> PathBuf {
    default_storage_dir().join("config.json")
}

pub fn load_config() -> AppConfig {
    let path = config_file_path();
    if path.exists() {
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str::<AppConfig>(&content) {
                return cfg;
            }
        }
    }
    let cfg = AppConfig::default();
    let _ = save_config(&cfg);
    cfg
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let path = config_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("No se pudo crear carpeta de config: {e}"))?;
    }
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Error serializando configuración: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Error guardando configuración: {e}"))?;
    Ok(())
}

pub fn auto_detect_into(cfg: &mut AppConfig) {
    if cfg.game_dir.is_empty() {
        let game_candidates: &[(&str, GamePlatform)] = &[
            (r"D:\EA\EA SPORTS FC 27", GamePlatform::EaApp),
            (r"C:\Program Files\EA Games\EA SPORTS FC 27", GamePlatform::EaApp),
            (r"D:\Program Files\EA Games\EA SPORTS FC 27", GamePlatform::EaApp),
            (r"D:\Games\EA SPORTS FC 27", GamePlatform::EaApp),
            (r"E:\Games\EA SPORTS FC 27", GamePlatform::EaApp),
            (r"F:\Games\EA SPORTS FC 27", GamePlatform::EaApp),
            (r"C:\Program Files (x86)\Origin Games\EA SPORTS FC 27", GamePlatform::EaApp),
            (r"C:\Program Files (x86)\Steam\steamapps\common\EA SPORTS FC 27", GamePlatform::Steam),
            (r"D:\SteamLibrary\steamapps\common\EA SPORTS FC 27", GamePlatform::Steam),
            (r"E:\SteamLibrary\steamapps\common\EA SPORTS FC 27", GamePlatform::Steam),
            (r"F:\SteamLibrary\steamapps\common\EA SPORTS FC 27", GamePlatform::Steam),
            (r"C:\Program Files\Epic Games\EA SPORTS FC 27", GamePlatform::Epic),
            (r"D:\Epic Games\EA SPORTS FC 27", GamePlatform::Epic),
            (r"E:\Epic Games\EA SPORTS FC 27", GamePlatform::Epic),
        ];
        for (cand, plat) in game_candidates {
            if Path::new(cand).exists() {
                cfg.game_dir = (*cand).to_string();
                cfg.platform = plat.clone();
                break;
            }
        }
    }

    if cfg.ea_app_exe_path.is_empty() {
        let ea_candidates = [
            r"C:\Program Files\Electronic Arts\EA Desktop\EA Desktop\EADesktop.exe",
            r"C:\Program Files\Electronic Arts\EA Desktop\EA Desktop\EALauncher.exe",
        ];
        for cand in ea_candidates {
            if Path::new(cand).exists() {
                cfg.ea_app_exe_path = cand.to_string();
                break;
            }
        }
    }

    // FC 27 stores settings, loc and fcsetup.ini in %LOCALAPPDATA%\EA SPORTS FC 27
    if cfg.user_data_dir.is_empty() {
        if let Some(local_app_data) = dirs::data_local_dir() {
            let fc27_local = local_app_data.join("EA SPORTS FC 27");
            cfg.user_data_dir = fc27_local.to_string_lossy().to_string();
        }
    }

    if cfg.storage_dir.is_empty() {
        cfg.storage_dir = default_storage_dir().to_string_lossy().to_string();
    }
}

impl AppConfig {
    pub fn game_exe_path(&self) -> PathBuf {
        PathBuf::from(&self.game_dir).join(&self.game_exe_name)
    }

    pub fn snapshot_path(&self) -> PathBuf {
        PathBuf::from(&self.storage_dir).join("clean_snapshot.json")
    }

    /// Same-drive sibling vault next to `game_dir` so renaming FIFAModData (~15 GB)
    /// takes < 1 ms and uses 0 extra bytes on NTFS.
    pub fn quarantine_dir(&self) -> PathBuf {
        if !self.game_dir.is_empty() {
            let game_path = Path::new(&self.game_dir);
            if let Some(parent) = game_path.parent() {
                return parent.join(".fc27_dual_vault");
            }
        }
        PathBuf::from(&self.storage_dir).join("quarantine")
    }

    /// Same-drive sibling folder next to `%LOCALAPPDATA%\EA SPORTS FC 27` for instant profile swaps.
    pub fn profiles_dir(&self) -> PathBuf {
        if !self.user_data_dir.is_empty() {
            let ud_path = Path::new(&self.user_data_dir);
            if let Some(parent) = ud_path.parent() {
                return parent.join("FC27DualLauncher_Profiles");
            }
        }
        PathBuf::from(&self.storage_dir).join("profiles")
    }

    pub fn career_backups_dir(&self) -> PathBuf {
        PathBuf::from(&self.storage_dir).join("CareerBackups")
    }
}
