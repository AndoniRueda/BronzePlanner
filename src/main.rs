//! Bronze Planner: importa runas, objetos y hechizos de OP.GG al cliente de League of Legends y
//! muestra overlays ligeros en partida.
//!
//! Creado por Andoni Rueda (https://github.com/AndoniRueda). Licencia MIT.

// En release no abre ventana de consola: corre en segundo plano.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autostart;
mod benchmark;
mod config;
mod i18n;
mod import;
mod lcu;
mod log;
mod lp;
mod opgg;
mod overlay;
mod pyobj;
mod shortcut;
mod ui;
mod update;
mod win;

use std::time::Duration;

/// Comprobación del lockfile mientras el LoL está cerrado (leer un fichero: coste despreciable).
const IDLE_POLL: Duration = Duration::from_secs(5);

const HELP: &str = "Bronze Planner: importa runas y objetos de OP.GG al cliente de LoL.

Uso:
  bronzeplanner             Doble clic: la primera vez lo instala y abre la ventana; después,
                            abre la ventana (o arranca en segundo plano al iniciar Windows)
  bronzeplanner ui          Abre la ventana
  bronzeplanner install     Instala en %LOCALAPPDATA%\\bronzePlanner, arranca con Windows y lo inicia
  bronzeplanner uninstall   Lo quita del inicio de Windows y lo detiene
  bronzeplanner stop        Detiene la instancia en ejecución
  bronzeplanner console     Ejecuta mostrando el log en esta consola";

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_default();
    if !arg.is_empty() {
        attach_console();
    }
    let result = match arg.as_str() {
        "" => {
            double_click();
            Ok(())
        }
        "console" => {
            run();
            Ok(())
        }
        // Arrancado por la versión anterior tras actualizarse: esperar a que libere el mutex.
        "updated" => {
            let claimed = (0..50).any(|_| {
                let ok = win::claim_daemon();
                if !ok {
                    std::thread::sleep(Duration::from_millis(200));
                }
                ok
            });
            if claimed {
                daemon();
            } else {
                log::init();
                log!("La versión nueva no pudo arrancar: la anterior no liberó el proceso de fondo");
            }
            Ok(())
        }
        "ui" => {
            ui::run();
            Ok(())
        }
        "install" => autostart::install(),
        "uninstall" => autostart::uninstall(),
        // Muestra el overlay de habilidades con datos de ejemplo (comprobación visual).
        "overlay-debug" => {
            overlay::debug();
            Ok(())
        }
        "overlay-demo" => {
            overlay::run(true);
            Ok(())
        }
        "stop" => autostart::stop(),
        // Copia temporal lanzada por `uninstall`: borra la carpeta cuando el exe instalado se libere.
        "uninstall-cleanup" => {
            autostart::cleanup_folder();
            Ok(())
        }
        _ => {
            println!("{HELP}");
            Ok(())
        }
    };
    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

/// Sin argumentos: doble clic en el .exe o arranque con Windows.
/// - Desde cualquier sitio que no sea la copia instalada (p. ej. Descargas): instala (o actualiza)
///   y abre la ventana para que se vea que funciona.
/// - Copia instalada con el proceso de fondo ya en marcha: abre la ventana.
/// - Copia instalada sin proceso de fondo (inicio de Windows): arranca en segundo plano.
fn double_click() {
    config::Config::load(); // aplica el idioma elegido a los avisos
    if !autostart::is_installed_copy() {
        match autostart::install() {
            Ok(()) => win::spawn_ui(&autostart::installed_exe()),
            Err(e) => win::error_box(&i18n::tf("No se pudo instalar Bronze Planner:\n{}", &[&e])),
        }
    } else if win::daemon_running() {
        win::open_ui();
    } else {
        run();
    }
}

fn run() {
    if !win::claim_daemon() {
        eprintln!("Bronze Planner ya está en ejecución.");
        return;
    }
    daemon();
}

/// Proceso de fondo (con el mutex ya reclamado).
fn daemon() {
    log::init();
    log!("Bronze Planner {} iniciado", env!("CARGO_PKG_VERSION"));
    // También para las copias que se actualizaron solas desde versiones sin acceso directo.
    if autostart::is_installed_copy() {
        shortcut::ensure(&autostart::installed_exe());
        autostart::register_uninstall();
        std::thread::spawn(lp::run);
    }
    std::thread::spawn(client_loop);
    std::thread::spawn(|| overlay::run(false));
    // Tabla de CS por rango: se comprueba al arrancar y cada 6 h si toca actualizarla.
    std::thread::spawn(|| loop {
        benchmark::refresh_if_due(config::Config::load().cs_refresh_days);
        std::thread::sleep(Duration::from_secs(6 * 3600));
    });
    std::thread::spawn(update::background);
    win::listen_for_quit();
    // El hilo principal atiende el icono de la bandeja (bloquea hasta "Salir").
    win::run_tray();
}

/// Espera al cliente de LoL y reacciona a la selección de campeón mientras esté abierto.
fn client_loop() {
    let mut store = match import::Store::new() {
        Ok(s) => s,
        Err(e) => {
            log!("Error inicializando: {e}");
            return;
        }
    };
    let mut was_open = false;
    loop {
        let Some((port, password)) = lcu::read_lockfile() else {
            if was_open {
                log!("Cliente cerrado");
                was_open = false;
            }
            std::thread::sleep(IDLE_POLL);
            continue;
        };
        was_open = true;
        let result = lcu::Lcu::new(port, &password)
            .and_then(|l| app::Session::connect(l, &mut store))
            .and_then(|mut s| s.run());
        if let Err(e) = result {
            log!("{e}");
        }
        std::thread::sleep(IDLE_POLL);
    }
}

/// Con `windows_subsystem = "windows"` no hay consola: reutilizar la de quien lo lanzó.
fn attach_console() {
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}
