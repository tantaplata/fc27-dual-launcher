const invoke = window.__TAURI__?.core?.invoke;
const dialog = window.__TAURI__?.dialog;

let currentState = null;
let selectedMode = "career"; // "career" | "ut"
let currentView = "launcher"; // "launcher" | "lta" | "other"
let currentLang = "es"; // "es" | "en"
let currentAlertAction = null;
let libraryMods = [];
let selectedCustomMods = []; // ordered array: top to bottom (bottom = highest priority)
let careerBackups = [];

const $ = (id) => document.getElementById(id);
const t = () => window.I18N[currentLang] || window.I18N.es;

const ICONS = {
  ok: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="20 6 9 17 4 12"/></svg>`,
  warn: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg>`,
  fail: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="10"/><line x1="15" y1="9" x2="9" y2="15"/><line x1="9" y1="9" x2="15" y2="15"/></svg>`,
};

function addLog(message, type = "info") {
  const box = $("activity-log");
  if (!box) return;
  const entry = document.createElement("div");
  const time = new Date().toLocaleTimeString(currentLang === "en" ? "en-US" : "es-ES", {
    hour12: false,
  });
  entry.className = `log-entry ${type}`;
  entry.textContent = `[${time}] ${message}`;
  box.appendChild(entry);
  box.scrollTop = box.scrollHeight;
}

function applyStaticTranslations() {
  const dict = t();
  document.documentElement.lang = currentLang;
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.dataset.i18n;
    if (typeof dict[key] === "string") {
      el.textContent = dict[key];
    }
  });
  $("custom-profile-name").placeholder = dict.profileNamePlaceholder;
  $("btn-refresh").title = dict.refresh;
  $("btn-refresh").setAttribute("aria-label", dict.refresh);
  $("lang-es").classList.toggle("is-active", currentLang === "es");
  $("lang-en").classList.toggle("is-active", currentLang === "en");
  renderStage();
  renderModsList();
  if (currentState) renderState(currentState);
}

async function setLanguage(lang) {
  currentLang = lang === "en" ? "en" : "es";
  applyStaticTranslations();
  if (currentState && invoke) {
    try {
      const updated = { ...currentState.config, language: currentLang };
      await invoke("save_app_config", { config: updated });
      currentState.config.language = currentLang;
    } catch (_) {}
  }
}

function switchView(view) {
  currentView = view;
  ["launcher", "lta", "other"].forEach((v) => {
    const active = v === view;
    $(`view-${v}`).classList.toggle("hidden", !active);
    const btn = $(`nav-${v}`);
    btn.classList.toggle("is-active", active);
    btn.setAttribute("aria-selected", String(active));
  });
  if (view === "other") {
    loadLibraryMods();
  }
}

function buildCareerChecks(state) {
  const { config, guard, integrity, profiles } = state;
  const dict = t();
  return [
    {
      state: config.fmmExePath ? "ok" : "warn",
      text: config.fmmExePath ? dict.chkFmmOk : dict.chkFmmWarn,
    },
    {
      state: config.userDataDir ? "ok" : "warn",
      text:
        profiles.careerBackupExists || profiles.activeProfile === "career"
          ? dict.chkCareerProfOk
          : dict.chkCareerProfInit,
    },
    {
      state: config.enableFirewallShield ? (guard.isAdmin ? "ok" : "warn") : "warn",
      text: config.enableFirewallShield
        ? guard.isAdmin
          ? dict.chkFwReady
          : dict.chkFwNeedAdmin
        : dict.chkFwOff,
    },
    {
      state: "ok",
      text:
        integrity.quarantinedEntries.length > 0
          ? dict.chkVaultPending(
              integrity.quarantinedEntries.length,
              integrity.quarantinedEntries.slice(0, 2).join(", ")
            )
          : dict.chkVaultEmpty,
    },
  ];
}

function buildUtChecks(state) {
  const { config, guard, integrity, profiles } = state;
  const dict = t();
  let cleanCheck;
  if (!integrity.hasSnapshot) {
    cleanCheck = { state: "warn", text: dict.chkSnapPending };
  } else if (integrity.isClean) {
    cleanCheck = { state: "ok", text: dict.chkCleanOk };
  } else {
    cleanCheck = {
      state: config.autoQuarantineOnUt ? "warn" : "fail",
      text: dict.chkExtraVault(
        integrity.extraEntries.length,
        integrity.extraEntries.slice(0, 2).join(", "),
        config.autoQuarantineOnUt
      ),
    };
  }

  return [
    {
      state: guard.forbiddenProcesses.length === 0 ? "ok" : "fail",
      text:
        guard.forbiddenProcesses.length === 0
          ? dict.chkProcsOk
          : dict.chkProcsFail(guard.forbiddenProcesses.join(", ")),
    },
    cleanCheck,
    {
      state: config.userDataDir ? "ok" : "warn",
      text:
        profiles.utBackupExists || profiles.activeProfile === "ut"
          ? dict.chkUtProfOk
          : dict.chkUtProfInit,
    },
    {
      state: guard.firewallShieldActive && !guard.isAdmin ? "fail" : "ok",
      text: guard.firewallShieldActive ? dict.chkFwUtAuto : dict.chkFwUtOnline,
    },
  ];
}

function renderStage() {
  const isCareer = selectedMode === "career";
  const dict = t();

  $("tab-career").classList.toggle("is-selected", isCareer);
  $("tab-career").setAttribute("aria-selected", String(isCareer));
  $("tab-ut").classList.toggle("is-selected", !isCareer);
  $("tab-ut").setAttribute("aria-selected", String(!isCareer));

  $("stage-eyebrow").textContent = isCareer ? dict.eyebrowCareer : dict.eyebrowUt;
  $("stage-title").textContent = isCareer ? dict.modeCareer : dict.modeUt;
  $("stage-desc").textContent = isCareer ? dict.descCareer : dict.descUt;
  $("btn-primary-label").textContent = isCareer ? dict.launchCareer : dict.launchUt;
  $("stage-footnote").textContent = isCareer ? dict.footnoteCareer : dict.footnoteUt;

  if (!currentState) return;

  const activeProfile = currentState.profiles.activeProfile;
  const isActiveMode =
    (isCareer && activeProfile === "career") || (!isCareer && activeProfile === "ut");
  $("stage-active-tag").classList.toggle("hidden", !isActiveMode);

  const checks = isCareer ? buildCareerChecks(currentState) : buildUtChecks(currentState);
  const list = $("stage-checklist");
  list.innerHTML = "";
  for (const item of checks) {
    const li = document.createElement("li");
    li.className = `preflight-item ${item.state}`;
    li.innerHTML = `<span class="preflight-icon">${ICONS[item.state]}</span><span class="preflight-text"></span>`;
    li.querySelector(".preflight-text").textContent = item.text;
    list.appendChild(li);
  }
}

function renderState(state) {
  currentState = state;
  const { config, guard, integrity, profiles } = state;
  const dict = t();

  const platLabel =
    config.platform === "steam"
      ? "Steam"
      : config.platform === "epic"
      ? "Epic Games"
      : "EA App";
  const profLabel =
    profiles.activeProfile === "career"
      ? dict.profCareer
      : profiles.activeProfile === "ut"
      ? dict.profUt
      : dict.profNone;
  const adminLabel = guard.isAdmin ? dict.adminYes : dict.adminNo;
  $("header-meta").textContent = `${platLabel} \u00B7 ${profLabel} \u00B7 ${adminLabel}`;

  const banner = $("alert-banner");
  const alertText = $("alert-text");
  const alertBtn = $("btn-alert-action");
  currentAlertAction = null;
  alertBtn.classList.add("hidden");

  if (guard.forbiddenProcesses.length > 0) {
    alertText.textContent = dict.alertTools(guard.forbiddenProcesses.join(", "));
    banner.className = "alert-banner";
    currentAlertAction = "kill_tools";
    alertBtn.textContent = dict.alertCloseTools;
    alertBtn.classList.remove("hidden");
  } else if (guard.gameRunning) {
    alertText.textContent = dict.alertGameOpen(config.gameExeName);
    banner.className = "alert-banner warn";
  } else if (integrity.titleUpdateDetected) {
    alertText.textContent = dict.alertTitleUpdate;
    banner.className = "alert-banner warn";
    currentAlertAction = "update_snapshot";
    alertBtn.textContent = dict.alertUpdateSnap;
    alertBtn.classList.remove("hidden");
  } else if (!config.gameDir) {
    alertText.textContent = dict.alertNoGameDir;
    banner.className = "alert-banner warn";
  } else {
    banner.className = "alert-banner hidden";
  }

  if (config.selectedLeague && $("league-select").value !== config.selectedLeague) {
    $("league-select").value = config.selectedLeague;
  }
  $("stat-snapshot").textContent = integrity.hasSnapshot
    ? dict.filesCount(integrity.snapshotFileCount)
    : dict.notCreated;
  $("stat-extra").textContent = String(integrity.extraEntries.length);
  $("stat-quarantine").textContent = String(integrity.quarantinedEntries.length);
  $("stat-firewall").textContent = guard.firewallShieldActive ? "Offline" : "Online";

  const statusEl = $("integrity-status");
  if (!integrity.hasSnapshot) {
    statusEl.textContent = dict.statusNoSnapshot;
    statusEl.className = "inline-status warn";
  } else if (integrity.isClean) {
    statusEl.textContent = dict.statusClean;
    statusEl.className = "inline-status ok";
  } else {
    statusEl.textContent = dict.statusExtra(integrity.extraEntries.length);
    statusEl.className = "inline-status danger";
  }

  renderStage();
}

function renderOrderList() {
  const container = $("selected-order-list");
  if (!container) return;
  container.innerHTML = "";

  if (!selectedCustomMods.length) {
    const empty = document.createElement("div");
    empty.className = "mods-empty";
    empty.textContent = t().selectedCount(0);
    container.appendChild(empty);
    return;
  }

  selectedCustomMods.forEach((name, idx) => {
    const row = document.createElement("div");
    row.className = "mod-item";
    row.innerHTML = `<span class="order-rank">#${idx + 1}</span><span class="mod-name"></span><div class="order-controls"><button class="order-btn" data-dir="-1" aria-label="Subir" ${idx === 0 ? "disabled" : ""}>↑</button><button class="order-btn" data-dir="1" aria-label="Bajar" ${idx === selectedCustomMods.length - 1 ? "disabled" : ""}>↓</button></div>`;
    row.querySelector(".mod-name").textContent = name;
    row.querySelectorAll(".order-btn").forEach((b) => {
      b.addEventListener("click", () => {
        const dir = parseInt(b.dataset.dir, 10);
        const target = idx + dir;
        if (target < 0 || target >= selectedCustomMods.length) return;
        [selectedCustomMods[idx], selectedCustomMods[target]] = [
          selectedCustomMods[target],
          selectedCustomMods[idx],
        ];
        renderOrderList();
      });
    });
    container.appendChild(row);
  });
}

function renderModsList() {
  const container = $("mods-library-list");
  if (!container) return;
  const dict = t();
  $("other-selected-count").textContent = dict.selectedCount(selectedCustomMods.length);
  container.innerHTML = "";

  if (!libraryMods.length) {
    const empty = document.createElement("div");
    empty.className = "mods-empty";
    empty.textContent = dict.noModsYet;
    container.appendChild(empty);
    renderOrderList();
    return;
  }

  for (const mod of libraryMods) {
    const row = document.createElement("div");
    row.className = "mod-item";
    const checked = selectedCustomMods.includes(mod.fileName);
    row.innerHTML = `<label><input type="checkbox" ${checked ? "checked" : ""} /><span class="mod-name"></span></label><span class="mod-size">${mod.sizeMb} MB</span>`;
    row.querySelector(".mod-name").textContent = mod.fileName;
    row.querySelector("input").addEventListener("change", (e) => {
      if (e.target.checked) {
        if (!selectedCustomMods.includes(mod.fileName)) selectedCustomMods.push(mod.fileName);
      } else {
        selectedCustomMods = selectedCustomMods.filter((n) => n !== mod.fileName);
      }
      $("other-selected-count").textContent = t().selectedCount(selectedCustomMods.length);
      renderOrderList();
    });
    container.appendChild(row);
  }
  renderOrderList();
}

function renderBackupsSelect() {
  const sel = $("backup-restore-select");
  if (!sel) return;
  sel.innerHTML = "";
  if (!careerBackups.length) {
    const opt = document.createElement("option");
    opt.value = "";
    opt.textContent = t().noBackupsYet;
    sel.appendChild(opt);
    $("btn-restore-backup").disabled = true;
    return;
  }
  $("btn-restore-backup").disabled = false;
  for (const b of careerBackups) {
    const opt = document.createElement("option");
    opt.value = b.name;
    opt.textContent = `${b.name} (${b.sizeMb} MB · ${b.fileCount} arch.)`;
    sel.appendChild(opt);
  }
}

async function loadCareerBackups() {
  if (!invoke) return;
  try {
    careerBackups = await invoke("list_career_backups");
    renderBackupsSelect();
  } catch (_) {}
}

async function loadLibraryMods() {
  if (!invoke) return;
  try {
    libraryMods = await invoke("list_library_mods");
    renderModsList();
  } catch (err) {
    addLog(String(err), "err");
  }
}

async function refreshState(silent = false) {
  if (!invoke) return;
  try {
    const state = await invoke("get_dashboard_state");
    if (state.config.language && state.config.language !== currentLang && !currentState) {
      currentLang = state.config.language === "en" ? "en" : "es";
      applyStaticTranslations();
    }
    renderState(state);
    if (!silent) addLog(currentLang === "en" ? "Status refreshed." : "Estado actualizado.", "info");
  } catch (err) {
    addLog(String(err), "err");
  }
}

function openSettingsModal() {
  if (!currentState) return;
  const c = currentState.config;
  $("cfg-platform").value = c.platform || "eaapp";
  $("cfg-steam-appid").value = c.steamAppId || "";
  $("steam-appid-group").classList.toggle("hidden", $("cfg-platform").value !== "steam");
  $("cfg-game-dir").value = c.gameDir || "";
  $("cfg-game-exe").value = c.gameExeName || "FC27.exe";
  $("cfg-ea-app").value = c.eaAppExePath || "";
  $("cfg-fmm").value = c.fmmExePath || "";
  $("cfg-live-editor").value = c.liveEditorExePath || "";
  $("cfg-user-data").value = c.userDataDir || "";
  $("cfg-fw-shield").checked = !!c.enableFirewallShield;
  $("cfg-auto-quarantine").checked = !!c.autoQuarantineOnUt;
  $("cfg-launch-le").checked = !!c.launchLiveEditor;
  $("cfg-auto-clean-cache").checked = c.autoCleanCacheOnSwitch !== false;
  $("settings-modal").classList.remove("hidden");
  $("cfg-game-dir").focus();
}

function closeSettingsModal() {
  $("settings-modal").classList.add("hidden");
}

async function saveSettings() {
  if (!currentState || !invoke) return;
  const updated = {
    ...currentState.config,
    language: currentLang,
    platform: $("cfg-platform").value || "eaapp",
    steamAppId: $("cfg-steam-appid").value.trim(),
    gameDir: $("cfg-game-dir").value.trim(),
    gameExeName: $("cfg-game-exe").value.trim() || "FC27.exe",
    eaAppExePath: $("cfg-ea-app").value.trim(),
    fmmExePath: $("cfg-fmm").value.trim(),
    liveEditorExePath: $("cfg-live-editor").value.trim(),
    userDataDir: $("cfg-user-data").value.trim(),
    enableFirewallShield: $("cfg-fw-shield").checked,
    autoQuarantineOnUt: $("cfg-auto-quarantine").checked,
    launchLiveEditor: $("cfg-launch-le").checked,
    autoCleanCacheOnSwitch: $("cfg-auto-clean-cache").checked,
  };
  try {
    await invoke("save_app_config", { config: updated });
    addLog(currentLang === "en" ? "Settings saved." : "Configuración guardada.", "ok");
    closeSettingsModal();
    await refreshState(true);
  } catch (err) {
    addLog(String(err), "err");
  }
}

async function runAction(btnId, command, args = {}, label = null) {
  const btn = $(btnId);
  if (btn) btn.disabled = true;
  try {
    const res = await invoke(command, args);
    if (res && Array.isArray(res.steps)) {
      res.steps.forEach((s) => addLog(s, "ok"));
    } else if (label) {
      addLog(label(res), "ok");
    }
    await refreshState(true);
  } catch (err) {
    addLog(String(err), "err");
  } finally {
    if (btn) btn.disabled = false;
  }
}

document.addEventListener("DOMContentLoaded", () => {
  // Navigation tabs
  document.querySelectorAll(".nav-tab").forEach((btn) => {
    btn.addEventListener("click", () => switchView(btn.dataset.view));
  });

  // Language switcher
  $("lang-es").addEventListener("click", () => setLanguage("es"));
  $("lang-en").addEventListener("click", () => setLanguage("en"));

  // Launcher mode tabs
  $("tab-career").addEventListener("click", () => {
    selectedMode = "career";
    renderStage();
  });
  $("tab-ut").addEventListener("click", () => {
    selectedMode = "ut";
    renderStage();
  });

  $("btn-primary-launch").addEventListener("click", () => {
    const cmd = selectedMode === "career" ? "launch_career" : "launch_ut";
    runAction("btn-primary-launch", cmd);
  });

  $("btn-refresh").addEventListener("click", () => refreshState(false));
  $("btn-settings").addEventListener("click", openSettingsModal);
  $("btn-close-modal").addEventListener("click", closeSettingsModal);
  $("btn-cancel-settings").addEventListener("click", closeSettingsModal);
  $("btn-save-settings").addEventListener("click", saveSettings);
  $("btn-clear-log").addEventListener("click", () => {
    $("activity-log").innerHTML = "";
  });

  $("cfg-platform").addEventListener("change", () => {
    $("steam-appid-group").classList.toggle("hidden", $("cfg-platform").value !== "steam");
  });

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !$("settings-modal").classList.contains("hidden")) {
      closeSettingsModal();
    }
  });

  $("btn-alert-action").addEventListener("click", () => {
    if (currentAlertAction === "kill_tools") {
      runAction("btn-alert-action", "kill_mod_tools", {}, (killed) =>
        killed.length > 0 ? `Closed: ${killed.join(", ")}` : "No mod tools running."
      );
    } else if (currentAlertAction === "update_snapshot") {
      runAction("btn-alert-action", "create_snapshot", {}, (r) =>
        `Snapshot updated (${r.snapshotFileCount} files).`
      );
    }
  });

  $("btn-autodetect").addEventListener("click", async () => {
    try {
      const cfg = await invoke("auto_detect_config");
      currentState.config = cfg;
      openSettingsModal();
      addLog("Paths auto-detected.", "ok");
    } catch (err) {
      addLog(String(err), "err");
    }
  });

  // LTA Stand actions
  $("btn-lta-preset").addEventListener("click", async () => {
    if (!dialog || !invoke) return;
    const selected = await dialog.open({ directory: true, multiple: false });
    if (!selected) return;
    await runAction("btn-lta-preset", "setup_lta_preset", { ltaDir: selected });
    switchView("launcher");
  });

  $("btn-apply-league").addEventListener("click", async () => {
    const leagueId = $("league-select").value;
    const includeCloss = $("opt-closs").checked;
    const startIn2027 = $("opt-2027").checked;
    await runAction("btn-apply-league", "apply_league_profile", {
      leagueId,
      includeCloss,
      startIn2027,
    });
    switchView("launcher");
  });

  // Other Mods tab actions
  $("btn-reload-mods").addEventListener("click", loadLibraryMods);

  $("btn-import-mods").addEventListener("click", async () => {
    if (!dialog || !invoke) return;
    const selected = await dialog.open({
      directory: false,
      multiple: true,
      filters: [{ name: "FIFA Mod", extensions: ["fifamod"] }],
    });
    if (!selected) return;
    const paths = Array.isArray(selected) ? selected : [selected];
    await runAction("btn-import-mods", "import_external_mods", { modPaths: paths });
    await loadLibraryMods();
  });

  $("btn-create-custom-profile").addEventListener("click", async () => {
    const profileName = $("custom-profile-name").value.trim();
    const modFileNames = [...selectedCustomMods];
    await runAction("btn-create-custom-profile", "create_custom_fmm_profile", {
      profileName,
      modFileNames,
    });
    switchView("launcher");
  });

  // Maintenance actions
  $("btn-backup-career").addEventListener("click", async () => {
    await runAction("btn-backup-career", "backup_career_saves", {}, (r) =>
      `Career backup saved (${r.filesCopied} files): ${r.backupPath}`
    );
    await loadCareerBackups();
  });
  $("btn-restore-backup").addEventListener("click", async () => {
    const name = $("backup-restore-select").value;
    if (!name) return;
    await runAction("btn-restore-backup", "restore_career_backup", { backupName: name }, (msg) => msg);
  });
  $("btn-disk-usage").addEventListener("click", async () => {
    const btn = $("btn-disk-usage");
    btn.disabled = true;
    try {
      const u = await invoke("get_disk_usage");
      const box = $("disk-usage-box");
      let html = `<div><strong>FIFAModData / Bóveda:</strong> ${u.modDataGb} GB</div>`;
      html += `<div><strong>Biblioteca FMM:</strong> ${u.fmmLibraryGb} GB</div>`;
      if (u.duplicateLibGb > 0) {
        html += `<div class="disk-warn">Aviso: FMM también dejó ${u.duplicateLibGb} GB en ${u.duplicateLibPath}</div>`;
      }
      box.innerHTML = html;
      box.classList.remove("hidden");
      addLog(`Uso de disco — Bóveda/ModData: ${u.modDataGb} GB · FMM: ${u.fmmLibraryGb} GB`, "info");
    } catch (err) {
      addLog(String(err), "err");
    } finally {
      btn.disabled = false;
    }
  });
  $("btn-desktop-shortcut").addEventListener("click", () =>
    runAction("btn-desktop-shortcut", "create_desktop_shortcut", {}, (msg) => msg)
  );
  $("btn-open-backups").addEventListener("click", () =>
    runAction("btn-open-backups", "open_backups_folder", {}, () => "Backups folder opened.")
  );
  $("btn-snapshot").addEventListener("click", () =>
    runAction("btn-snapshot", "create_snapshot", {}, (r) =>
      `Clean snapshot created (${r.snapshotFileCount} files).`
    )
  );
  $("btn-quarantine").addEventListener("click", () =>
    runAction("btn-quarantine", "quarantine_now", {}, (n) => `${n} item(s) moved to vault.`)
  );
  $("btn-restore").addEventListener("click", () =>
    runAction("btn-restore", "restore_quarantine", {}, (n) => `${n} item(s) restored from vault.`)
  );
  $("btn-clean-cache").addEventListener("click", () =>
    runAction("btn-clean-cache", "clean_mod_cache", {}, (n) =>
      n > 0 ? `Cache cleaned (${n} files removed).` : "XML cache already clean."
    )
  );
  $("btn-toggle-fw").addEventListener("click", () => {
    const enable = !(currentState?.guard?.firewallShieldActive);
    runAction("btn-toggle-fw", "toggle_firewall", { enable }, (active) =>
      `Firewall shield ${active ? "ENABLED" : "DISABLED"}.`
    );
  });

  document.querySelectorAll(".browse-btn").forEach((btn) => {
    btn.addEventListener("click", async () => {
      if (!dialog) return;
      const isDir = btn.dataset.type === "dir";
      const selected = await dialog.open({
        directory: isDir,
        multiple: false,
        filters: isDir ? undefined : [{ name: "Executable", extensions: ["exe"] }],
      });
      if (selected) $(btn.dataset.target).value = selected;
    });
  });

  applyStaticTranslations();
  refreshState(true);
  loadCareerBackups();
  setInterval(() => refreshState(true), 8000);
});
