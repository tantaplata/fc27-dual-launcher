# FC 27 Dual Launcher

[English version](README.en.md)

**FC 27 Dual Launcher** te permite alternar entre **Ultimate Team (online, limpio)** y **Modo Carrera con mods** usando una sola instalación de **EA SPORTS FC 27**. Para **Windows 10/11** (compatible con **EA App**, **Steam** y **Epic Games**).

<!-- Agrega una captura o GIF en docs/preview.png para mostrar el cambio entre modos -->
<!-- ![Vista previa de FC 27 Dual Launcher](docs/preview.png) -->

---

## Descarga

1. Ve a la sección de [**Releases**](../../releases/latest) y descarga `fc27-dual-launcher.exe`.
2. Colócalo en cualquier carpeta (no hace falta instalarlo) y ábrelo con doble clic.
   - El ejecutable solicita permisos de **Administrador (UAC)** únicamente para poder activar y desactivar la regla del Firewall de Windows al cambiar de modo.

### Requisitos previos
- **EA SPORTS FC 27** original instalado en Windows (EA App, Steam o Epic Games).
- **FIFA Mod Manager** (y **Live Editor** si el mod que usas lo requiere).
- Si usas la pestaña **LTA MOD 27**, este launcher **no incluye archivos de mods**: debes descargar **LTA MOD 27** por separado desde los canales oficiales del equipo de LTA MOD.

---

## Primer uso (5 pasos)

> **Antes de empezar:** cierra FC 27. Si ya tienes partidas de Modo Carrera que quieras proteger, puedes copiar manualmente `C:\Users\<tu-usuario>\AppData\Local\EA SPORTS FC 27\settings` a una carpeta segura antes del primer arranque.

1. **Abre `fc27-dual-launcher.exe`** y entra en **Configuración** para comprobar que estén bien detectadas tu plataforma (EA App / Steam / Epic), la carpeta de instalación de FC 27 y `%LOCALAPPDATA%\EA SPORTS FC 27`.
2. **Crea tu Snapshot base (con el juego limpio, sin mods):** abre *Herramientas de mantenimiento* y pulsa **Crear Snapshot Limpio**. Esto registra los archivos originales del juego.
3. **Configura tus mods (una sola vez):**
   - **Si usas LTA MOD 27:** ve a la pestaña **LTA MOD 27**, pulsa **Seleccionar carpeta LTA MOD 27** (extrae FMM y Live Editor y configura sus rutas), elige tu liga y pulsa **Aplicar perfil en FMM**.
   - **Si usas otros mods (EEP, Realism, FIFER's, kits, etc.):** ve a la pestaña **Otros Mods**, importa tus `.fifamod`, ordénalos con `↑` / `↓` y crea tu perfil en FMM.
4. **Primer lanzamiento en Modo Carrera:** en la pestaña **Launcher**, elige **Modo Carrera** y pulsa **Jugar Modo Carrera**. El launcher conserva intacta tu configuración original (cámara y controles) para Ultimate Team, activa el bloqueo de Firewall y abre Live Editor + FIFA Mod Manager. La primera vez, lanza desde FMM con **Delete FIFAModData and Launch**.
5. **Volver a Ultimate Team:** cierra FC 27, Live Editor y FIFA Mod Manager; selecciona **Ultimate Team** en el launcher y pulsa **Jugar Ultimate Team**.

---

## Qué resuelve

- **Una sola instalación del juego:** alterna entre Modo Carrera con mods y Ultimate Team sin duplicar los ~80 GB de FC 27 ni los ~15 GB de `FIFAModData`.
- **Perfiles separados sin pisar tus gráficos:** aísla tus partidas y plantillas de Carrera de tu perfil de UT, manteniendo compartido `fcsetup.ini`.
- **Protecciones antes de jugar online:** bloquea el lanzamiento de UT si quedan herramientas de mods abiertas y aparta los archivos de mods antes de abrir el juego limpio.
- **Gestión práctica integrada:** backups y restauración de partidas de Carrera en 1 clic, monitor de espacio en disco, soporte para LTA MOD 27 y cualquier otro `.fifamod`, e interfaz en Español / Inglés.

---

## Cómo funciona

- **Bóveda en el mismo disco:** al pasar a UT, el launcher renombra `FIFAModData` a una carpeta hermana `.fc27_dual_vault` en el mismo volumen NTFS (operación atómica sin copiar archivos) y la devuelve al volver a Modo Carrera.
- **Aislamiento de perfiles:** intercambia únicamente `settings\` y `loc\` dentro de `%LOCALAPPDATA%\EA SPORTS FC 27` usando respaldos en `%LOCALAPPDATA%\FC27DualLauncher_Profiles`, dejando `fcsetup.ini` compartido.
- **Hardlinks para perfiles de FMM:** al crear perfiles desde las pestañas *LTA MOD 27* u *Otros Mods*, los `.fifamod` se enlazan mediante hardlinks NTFS cuando comparten disco para no duplicar archivos.
- **Limpieza de caché de localización:** en Modo Carrera limpia `overrideAutodetect.lua` y `dynamicLocDB-*.xml`; al volver a UT elimina los archivos `dynamicLocDB-*.xml` de `0 bytes / Solo lectura` dejados por FIFA Mod Manager para que EA descargue los textos reales de cartas y objetivos.

---

## Protecciones antes de jugar online

- **Verificación de procesos:** impide abrir Ultimate Team si detecta `FIFA Mod Manager`, `Live Editor` o `Cheat Engine` en ejecución (incluye botón para cerrarlos en 1 clic).
- **Verificación de carpeta limpia:** compara la carpeta de FC 27 contra tu Snapshot base y mueve automáticamente cualquier carpeta o archivo ajeno a la bóveda antes de lanzar UT.
- **Bloqueo temporal de Firewall en Modo Carrera:** bloquea el tráfico saliente de `FC27.exe` mientras juegas con mods para evitar conexiones accidentales a servidores de EA, y elimina la regla al cambiar a UT.
- **Detector de Title Updates:** avisa si `FC27.exe` cambió de tamaño o fecha tras una actualización oficial de EA.

> **Importante:** estas medidas reducen errores humanos frecuentes, pero **ninguna herramienta puede garantizar 0% de riesgo de sanción o baneo**. Nunca juegues online con mods ni editores en memoria activos.

---

## Qué modifica en tu PC y cómo revertirlo

El launcher **no modifica los archivos originales de FC 27** ni toca el Registro de Windows. Solo interactúa con:

1. **Configuración y backups propios:** `%LOCALAPPDATA%\FC27DualLauncher\` (`config.json`, `clean_snapshot.json`, `CareerBackups\`).
2. **Respaldo de perfiles (`settings` y `loc`):** `%LOCALAPPDATA%\FC27DualLauncher_Profiles\` (`career\` y `ut\`).
3. **Bóveda de `FIFAModData`:** `<carpeta-padre-de-FC27>\.fc27_dual_vault\`.
4. **Regla de Firewall de Windows:** una única regla saliente llamada `FC27_DualLauncher_OfflineShield` sobre `FC27.exe` (por esto el `.exe` pide permisos de Administrador).
5. **Configuración de FIFA Mod Manager** (solo si usas las pestañas *LTA MOD 27* u *Otros Mods*): actualiza `FIFA Mod Manager.json` (creando copia previa `FIFA Mod Manager.json.dualbak`) y `FIFA Mod Manager FC27.json`.

### Cómo revertir todo manualmente (o si desinstalas el launcher)
1. **Recuperar `FIFAModData`:** si quedó guardado en `<carpeta-padre-de-FC27>\.fc27_dual_vault\FIFAModData`, muévelo de vuelta a la carpeta de FC 27 (o bórralo si ya no usarás mods).
2. **Quitar la regla de Firewall:** abre PowerShell como Administrador y ejecuta:
   ```powershell
   netsh advfirewall firewall delete rule name="FC27_DualLauncher_OfflineShield"
   ```
3. **Recuperar tus partidas:** tus carpetas `settings\` están intactas dentro de `%LOCALAPPDATA%\EA SPORTS FC 27\settings` y `%LOCALAPPDATA%\FC27DualLauncher_Profiles\`.
4. **Desinstalar:** basta con borrar `fc27-dual-launcher.exe`, el acceso directo del Escritorio y `%LOCALAPPDATA%\FC27DualLauncher`.

---

## Preguntas frecuentes (FAQ)

**¿Qué hago cuando EA saca un Title Update (actualización oficial)?**
1. Cambia a **Ultimate Team** (carpeta limpia) y deja que EA App / Steam / Epic actualice FC 27.
2. Con el juego cerrado, pulsa **Actualizar Snapshot** (o **Crear Snapshot Limpio** en *Herramientas de mantenimiento*).
3. Cuando tus mods y Live Editor sean compatibles con el nuevo parche, entra a Modo Carrera y usa **Delete FIFAModData and Launch** una vez en FMM.

**¿Se pierden mis cartas o monedas de Ultimate Team al cambiar de perfil?**
No. Todo tu progreso de Ultimate Team se guarda en los servidores de EA, nunca en la carpeta local `settings\`.

**¿Por qué aparecen nombres raros en UT como `*Player_Rarity_21` si abrí FMM antes?**
FIFA Mod Manager crea archivos `dynamicLocDB-*.xml` de `0 bytes` en modo `Solo lectura` dentro de `%LOCALAPPDATA%\Temp\EA SPORTS FC 27\cache0\data\loc`. El launcher los desbloquea y elimina automáticamente al lanzar Ultimate Team para que EA descargue los textos actualizados.

---

## Reportar errores

Si encuentras un problema o comportamiento inesperado, abre un issue en [**GitHub Issues**](../../issues) indicando tu plataforma (EA App / Steam / Epic), qué pasos seguiste y el texto del *Registro de actividad* del launcher.

---

## Compilar desde el código

Requisitos:
- Windows 10/11 con WebView2
- Rust (`rustup` / `cargo`) y Visual Studio Build Tools (carga de trabajo C++)

Para compilar el ejecutable portable (`fc27-dual-launcher.exe` con `ui/` incrustada):
```powershell
cd src-tauri
cargo build --release
```
El binario queda en `src-tauri/target/release/fc27-dual-launcher.exe`.

Para generar también instaladores de Windows (`.msi` / NSIS) con Tauri CLI:
```powershell
cargo install tauri-cli --version "^2"
cargo tauri build
```

---

## Créditos

- **LTA MOD Team** — Creadores de **LTA MOD 27** y su herramienta Cleaner: [YouTube (@LTA-MOD)](https://www.youtube.com/@LTA-MOD)
- A los desarrolladores de **FIFA Mod Manager** y **Live Editor** por las herramientas base de la comunidad de modding.

---

## Licencia y aviso legal

Distribuido bajo licencia **MIT** — consulta el archivo [LICENSE](LICENSE).

**EA SPORTS**, **EA SPORTS FC 27**, **Ultimate Team** y todos los logotipos, nombres y marcas comerciales asociadas son propiedad exclusiva de **Electronic Arts Inc.** Todos los derechos pertenecen a sus respectivos propietarios. Este proyecto es una herramienta independiente de la comunidad sin afiliación oficial con **Electronic Arts Inc.** ni con el equipo de **LTA MOD**.
