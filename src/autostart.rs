//! Instalación en %LOCALAPPDATA% y arranque automático con Windows (clave Run de HKCU).

use crate::log::data_dir;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Entrada en Configuración → Aplicaciones instaladas (solo para el usuario actual).
const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\BronzePlanner";
const VALUE: &str = "bronzePlanner";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const DETACHED_PROCESS: u32 = 0x0000_0008;

pub fn installed_exe() -> PathBuf {
    data_dir().join("bronzeplanner.exe")
}

/// ¿Es este proceso la copia instalada (la que arranca con Windows)?
pub fn is_installed_copy() -> bool {
    let same = |a: PathBuf, b: PathBuf| {
        let canon = |p: PathBuf| std::fs::canonicalize(&p).unwrap_or(p).to_string_lossy().to_lowercase();
        canon(a) == canon(b)
    };
    std::env::current_exe().is_ok_and(|me| same(me, installed_exe()))
}

pub fn install() -> Result<(), String> {
    stop()?;
    let src = std::env::current_exe().map_err(|e| e.to_string())?;
    let dst = installed_exe();
    std::fs::create_dir_all(data_dir()).map_err(|e| e.to_string())?;
    if !is_installed_copy() {
        // Tras matar la instancia anterior el exe puede tardar un instante en liberarse.
        let mut last = String::new();
        for _ in 0..10 {
            match std::fs::copy(&src, &dst) {
                Ok(_) => {
                    last.clear();
                    break;
                }
                Err(e) => {
                    last = e.to_string();
                    std::thread::sleep(std::time::Duration::from_millis(300));
                }
            }
        }
        if !last.is_empty() {
            return Err(format!("no se pudo copiar a {}: {last}", dst.display()));
        }
    }
    let (run, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY).map_err(|e| e.to_string())?;
    run.set_value(VALUE, &format!("\"{}\"", dst.display())).map_err(|e| e.to_string())?;
    crate::shortcut::ensure(&dst);
    register_uninstall();
    Command::new(&dst)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .creation_flags(DETACHED_PROCESS | CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| e.to_string())?;
    println!("Instalado en {} y añadido al inicio de Windows. Ya está en marcha.", dst.display());
    println!("Log: {}", data_dir().join("bronzeplanner.log").display());
    Ok(())
}

/// Crea o actualiza la entrada de "Aplicaciones instaladas" (versión, icono, desinstalar).
pub fn register_uninstall() {
    let exe = installed_exe();
    let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(UNINSTALL_KEY) else { return };
    let quoted = format!("\"{}\"", exe.display());
    let size_kb = std::fs::metadata(&exe).map(|m| (m.len() / 1024) as u32).unwrap_or(0);
    let _ = key.set_value("DisplayName", &"Bronze Planner");
    let _ = key.set_value("DisplayVersion", &env!("CARGO_PKG_VERSION"));
    let _ = key.set_value("Publisher", &env!("CARGO_PKG_AUTHORS"));
    let _ = key.set_value("DisplayIcon", &quoted);
    let _ = key.set_value("InstallLocation", &data_dir().display().to_string());
    let _ = key.set_value("UninstallString", &format!("{quoted} uninstall"));
    let _ = key.set_value("URLInfoAbout", &env!("CARGO_PKG_REPOSITORY"));
    let _ = key.set_value("NoModify", &1u32);
    let _ = key.set_value("NoRepair", &1u32);
    let _ = key.set_value("EstimatedSize", &size_kb);
}

/// Quita el programa del inicio de Windows, del menú Inicio y de "Aplicaciones instaladas", y
/// borra su carpeta (configuración, log e historial incluidos).
pub fn uninstall() -> Result<(), String> {
    stop()?;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(run) = hkcu.open_subkey_with_flags(RUN_KEY, winreg::enums::KEY_SET_VALUE) {
        let _ = run.delete_value(VALUE);
    }
    let _ = hkcu.delete_subkey_all(UNINSTALL_KEY);
    crate::shortcut::remove();
    // Un exe en marcha no se puede borrar a sí mismo: una copia temporal espera a que este
    // proceso termine y borra la carpeta.
    let tmp = std::env::temp_dir().join("bronzeplanner-uninstall.exe");
    let started = std::env::current_exe()
        .and_then(|me| std::fs::copy(me, &tmp))
        .and_then(|_| {
            Command::new(&tmp)
                .arg("uninstall-cleanup")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .creation_flags(DETACHED_PROCESS | CREATE_NO_WINDOW)
                .spawn()
        });
    if started.is_err() {
        println!("Puedes borrar la carpeta {} si quieres eliminarlo del todo.", data_dir().display());
    }
    println!("Bronze Planner se ha desinstalado.");
    Ok(())
}

/// Lo ejecuta la copia temporal: espera a que se libere el exe instalado y borra la carpeta.
pub fn cleanup_folder() {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_secs(1));
        if std::fs::remove_dir_all(data_dir()).is_ok() || !data_dir().exists() {
            crate::win::info_box(crate::i18n::t("Bronze Planner se ha desinstalado."));
            return;
        }
    }
}

/// Mensaje si queda abierta una versión anterior que no atiende la petición de cierre.
pub fn old_running() -> &'static str {
    crate::i18n::t("Hay una versión anterior de Bronze Planner abierta. Ciérrala desde el icono de la bandeja (clic derecho → Salir) y vuelve a intentarlo.")
}

/// Detiene las demás instancias (proceso de fondo y ventana). Error si alguna no se cierra.
pub fn stop() -> Result<(), String> {
    if crate::win::stop_others() {
        Ok(())
    } else {
        Err(old_running().into())
    }
}
