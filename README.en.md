# FC 27 Dual Launcher

[Versión en Español](README.md)

**FC 27 Dual Launcher** lets you switch between **Ultimate Team (clean, online)** and **Modded Career Mode** using a single **EA SPORTS FC 27** installation. Built for **Windows 10/11** (supports **EA App**, **Steam**, and **Epic Games**).

<!-- Add a screenshot or GIF at docs/preview.png showing the mode switch -->
<!-- ![FC 27 Dual Launcher preview](docs/preview.png) -->

---

## Download

1. Go to [**Releases**](../../releases/latest) and download `fc27-dual-launcher.exe`.
2. Place it in any folder (portable, no installer needed) and double-click to run.
   - The executable requests **Administrator (UAC)** privileges solely to toggle the Windows Firewall rule when switching between Career and Ultimate Team.

### Prerequisites
- Legitimate **EA SPORTS FC 27** installation on Windows (EA App, Steam, or Epic Games).
- **FIFA Mod Manager** (and **Live Editor** if required by your mods).
- If you plan to use the **LTA MOD 27** tab, this launcher **does not bundle any mod files** — download **LTA MOD 27** separately from the official LTA MOD Team channels.

---

## First-Time Setup (5 Steps)

> **Before starting:** close FC 27. If you already have Career Mode saves you want to safeguard, you can optionally back up `C:\Users\<your-user>\AppData\Local\EA SPORTS FC 27\settings` manually before your first run.

1. **Open `fc27-dual-launcher.exe`** and open **Settings** to verify your platform (EA App / Steam / Epic), FC 27 install directory, and `%LOCALAPPDATA%\EA SPORTS FC 27`.
2. **Create your Clean Snapshot (with a vanilla, unmodded game):** expand *Maintenance tools* and click **Create Clean Snapshot**. This records your original game files.
3. **Set up your mods (one-time):**
   - **Using LTA MOD 27:** open the **LTA MOD 27** tab, click **Select LTA MOD 27 folder** (extracts FMM & Live Editor and wires their paths), choose your league, and click **Apply profile in FMM**.
   - **Using other mods (EEP, Realism Mod, FIFER's, kits, faces, etc.):** open the **Other Mods** tab, import your `.fifamod` files, arrange priority with `↑` / `↓`, and create your FMM profile.
4. **First Career Mode launch:** in the **Launcher** tab, select **Career Mode** and click **Play Career Mode**. On first run, the launcher preserves your original vanilla controls & camera for Ultimate Team, enables the Firewall block, and opens Live Editor + FIFA Mod Manager. The first time, launch from FMM via **Delete FIFAModData and Launch**.
5. **Switch back to Ultimate Team:** close FC 27, Live Editor, and FIFA Mod Manager; select **Ultimate Team** in the launcher and click **Play Ultimate Team**.

---

## What It Solves

- **Single game installation:** switch between Modded Career Mode and clean Ultimate Team without duplicating the ~80 GB base game or ~15 GB `FIFAModData`.
- **Isolated profiles without losing graphics settings:** separates Career saves/squads from your UT profile while keeping `fcsetup.ini` shared.
- **Pre-flight checks before playing online:** blocks UT launch if mod tools are still open and stashes mod files away before launching vanilla FC 27.
- **Built-in utilities:** 1-click Career save backup & restore, disk usage monitor, dedicated LTA MOD 27 & generic `.fifamod` profile builders, and bilingual UI (EN / ES).

---

## How It Works

- **Same-drive vault:** when switching to UT, `FIFAModData` is atomically renamed into a sibling `.fc27_dual_vault` folder on the same NTFS volume (zero file copying) and restored when switching back to Career Mode.
- **Profile isolation:** swaps only `settings\` and `loc\` inside `%LOCALAPPDATA%\EA SPORTS FC 27` using `%LOCALAPPDATA%\FC27DualLauncher_Profiles`, leaving `fcsetup.ini` untouched.
- **NTFS hardlinks for FMM profiles:** when building profiles from *LTA MOD 27* or *Other Mods*, `.fifamod` files are linked via NTFS hardlinks on the same drive to avoid duplicating disk space.
- **Localization cache handling:** cleans `overrideAutodetect.lua` and `dynamicLocDB-*.xml` for Career Mode; when switching back to UT, removes 0-byte `ReadOnly` `dynamicLocDB-*.xml` blocker files left by FIFA Mod Manager so EA can download real promo and objective text.

---

## Safeguards Before Playing Online

- **Process guard:** blocks Ultimate Team launch if `FIFA Mod Manager`, `Live Editor`, or `Cheat Engine` are running (includes a 1-click **Close mod tools** button).
- **Clean install verification:** compares your FC 27 folder against your Clean Snapshot and moves any extra mod files/folders to the vault before launching UT.
- **Temporary Firewall rule in Career Mode:** blocks outbound traffic for `FC27.exe` while playing modded Career Mode to prevent accidental online connections, and removes the rule when switching to UT.
- **Title Update detector:** warns you if `FC27.exe` changed size or timestamp after an official EA patch.

> **Important:** these safeguards help prevent common human mistakes, but **no tool can guarantee 0% ban risk**. Never launch online modes with mods or memory editors active.

---

## What It Modifies on Your PC & How to Revert

The launcher **never modifies original FC 27 game files** and does not touch the Windows Registry. It only touches:

1. **Launcher config & Career backups:** `%LOCALAPPDATA%\FC27DualLauncher\` (`config.json`, `clean_snapshot.json`, `CareerBackups\`).
2. **Profile backups (`settings` & `loc`):** `%LOCALAPPDATA%\FC27DualLauncher_Profiles\` (`career\` and `ut\`).
3. **`FIFAModData` vault:** `<FC27-parent-folder>\.fc27_dual_vault\`.
4. **Windows Firewall rule:** a single outbound rule named `FC27_DualLauncher_OfflineShield` targeting `FC27.exe` (this is why Administrator privileges are requested).
5. **FIFA Mod Manager config** (only if you use the *LTA MOD 27* or *Other Mods* tabs): updates `FIFA Mod Manager.json` (saving a `FIFA Mod Manager.json.dualbak` backup first) and `FIFA Mod Manager FC27.json`.

### How to manually revert everything (or uninstall)
1. **Restore `FIFAModData`:** if stashed in `<FC27-parent-folder>\.fc27_dual_vault\FIFAModData`, move it back to your FC 27 folder (or delete it if you no longer use mods).
2. **Remove the Firewall rule:** open PowerShell as Administrator and run:
   ```powershell
   netsh advfirewall firewall delete rule name="FC27_DualLauncher_OfflineShield"
   ```
3. **Recover your saves:** your `settings\` folders remain intact inside `%LOCALAPPDATA%\EA SPORTS FC 27\settings` and `%LOCALAPPDATA%\FC27DualLauncher_Profiles\`.
4. **Uninstall:** simply delete `fc27-dual-launcher.exe`, the Desktop shortcut, and `%LOCALAPPDATA%\FC27DualLauncher`.

---

## FAQ

**What should I do after an EA Title Update?**
1. Switch to **Ultimate Team** (clean game folder) and let EA App / Steam / Epic update FC 27.
2. With the game closed, click **Update Snapshot** (or **Create Clean Snapshot** under *Maintenance tools*).
3. Once your mods and Live Editor are updated for the new patch, launch Career Mode and run **Delete FIFAModData and Launch** once in FMM.

**Will switching profiles affect my Ultimate Team club or coins?**
No. All Ultimate Team progress is stored on EA's servers, never in your local `settings\` folder.

**Why did UT show broken labels like `*Player_Rarity_21` after using FMM?**
FIFA Mod Manager creates 0-byte `ReadOnly` `dynamicLocDB-*.xml` files in `%LOCALAPPDATA%\Temp\EA SPORTS FC 27\cache0\data\loc`. This launcher automatically clears those blocker files when launching UT so EA downloads fresh localization strings.

---

## Reporting Issues

Found a bug? Please open an issue on [**GitHub Issues**](../../issues) including your platform (EA App / Steam / Epic), steps to reproduce, and the output from the launcher's *Activity log*.

---

## Build from Source

Requirements:
- Windows 10/11 with WebView2
- Rust (`rustup` / `cargo`) and Visual Studio Build Tools (C++ workload)

To build the portable executable (`fc27-dual-launcher.exe` with embedded `ui/`):
```powershell
cd src-tauri
cargo build --release
```
Output: `src-tauri/target/release/fc27-dual-launcher.exe`

To also build Windows installers (`.msi` / NSIS) with the Tauri CLI:
```powershell
cargo install tauri-cli --version "^2"
cargo tauri build
```

---

## Credits

- **LTA MOD Team** — Creators of **LTA MOD 27** and its Cleaner tool: [YouTube (@LTA-MOD)](https://www.youtube.com/@LTA-MOD)
- The developers of **FIFA Mod Manager** and **Live Editor** for the core modding tools.

---

## License & Legal Disclaimer

Licensed under the **MIT License** — see [LICENSE](LICENSE).

**EA SPORTS**, **EA SPORTS FC 27**, **Ultimate Team**, and all related logos and trademarks are the exclusive property of **Electronic Arts Inc.** All rights belong to their respective owners. This is an independent community tool with no official affiliation with **Electronic Arts Inc.** or the **LTA MOD Team**.
