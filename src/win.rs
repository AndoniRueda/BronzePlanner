//! Utilidades Win32: instancia única, abrir/enfocar la ventana, posición del cliente de LoL e
//! icono de la bandeja del sistema.

use std::os::windows::process::CommandExt;
use std::ptr::null;
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{CreateMutexW, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIIF_WARNING, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const UI_TITLE: &str = "Bronze Planner";
const DAEMON_MUTEX: &str = "Local\\bronzePlanner";
const UI_MUTEX: &str = "Local\\bronzePlanner.ui";
/// Evento con el que se pide a las demás instancias que se cierren solas (`stop_others`).
const QUIT_EVENT: &str = "Local\\bronzePlanner.quit";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Crea un mutex con nombre; devuelve false si ya existía (otra instancia en marcha).
/// Si es nuestro, el handle se deja abierto a propósito durante toda la vida del proceso. Si ya
/// existía hay que cerrarlo: si no, este mismo proceso lo mantendría vivo y no podría quedárselo
/// cuando la otra instancia termine (pasa al arrancar tras una actualización).
fn claim(name: &str) -> bool {
    let n = wide(name);
    let h = unsafe { CreateMutexW(null(), 0, n.as_ptr()) };
    if h.is_null() {
        return false;
    }
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe { CloseHandle(h) };
        return false;
    }
    true
}

pub fn claim_daemon() -> bool {
    claim(DAEMON_MUTEX)
}

pub fn claim_ui() -> bool {
    claim(UI_MUTEX)
}

pub fn ui_running() -> bool {
    exists(UI_MUTEX)
}

/// Hilo que espera la petición de cierre de otra instancia (`stop_others`) y termina el proceso
/// ordenadamente (quitando el icono de la bandeja si lo hay).
pub fn listen_for_quit() {
    use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject, INFINITE};
    let n = wide(QUIT_EVENT);
    let ev = unsafe { CreateEventW(null(), 1, 0, n.as_ptr()) };
    if ev.is_null() {
        return;
    }
    let ev = ev as usize;
    std::thread::spawn(move || {
        unsafe { WaitForSingleObject(ev as _, INFINITE) };
        remove_tray();
        std::process::exit(0);
    });
}

/// Pide a las demás instancias de Bronze Planner (proceso de fondo y ventana) que se cierren
/// solas y espera hasta 3 s a que lo hagan. Devuelve false si alguna sigue abierta (versiones
/// anteriores a la 0.1.4, que no atienden la petición). No enumera ni termina procesos.
pub fn stop_others() -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{CreateEventW, ResetEvent, SetEvent};
    let n = wide(QUIT_EVENT);
    let ev = unsafe { CreateEventW(null(), 1, 0, n.as_ptr()) };
    if !ev.is_null() {
        unsafe { SetEvent(ev) };
    }
    let mut closed = false;
    for _ in 0..30 {
        if !daemon_running() && !ui_running() {
            closed = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    if !ev.is_null() {
        // El evento es de reinicio manual: dejarlo apagado para las instancias que se abran luego.
        unsafe {
            ResetEvent(ev);
            CloseHandle(ev);
        }
    }
    closed
}

/// ¿Hay una partida abierta (ventana del juego)?
pub fn game_running() -> bool {
    let class = wide("RiotWindowClass");
    !unsafe { FindWindowW(class.as_ptr(), null()) }.is_null()
}

/// Ventana (de mensajes) del icono de la bandeja, para quitarlo al salir.
static TRAY_HWND: std::sync::atomic::AtomicPtr<core::ffi::c_void> = std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

/// Quita el icono de la bandeja (antes de terminar el proceso).
pub fn remove_tray() {
    let hwnd = TRAY_HWND.load(std::sync::atomic::Ordering::SeqCst);
    if !hwnd.is_null() {
        unsafe {
            let nid = notify_data(hwnd as HWND);
            Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }
}

/// ¿Hay un proceso de fondo en marcha?
pub fn daemon_running() -> bool {
    exists(DAEMON_MUTEX)
}

fn exists(name: &str) -> bool {
    let n = wide(name);
    let h = unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, n.as_ptr()) };
    if h.is_null() {
        return false;
    }
    unsafe { windows_sys::Win32::Foundation::CloseHandle(h) };
    true
}

/// Mensaje de error en un cuadro de diálogo (cuando no hay consola donde escribirlo).
pub fn error_box(msg: &str) {
    let (m, t) = (wide(msg), wide(UI_TITLE));
    unsafe { MessageBoxW(std::ptr::null_mut(), m.as_ptr(), t.as_ptr(), MB_OK | MB_ICONERROR) };
}

pub fn info_box(msg: &str) {
    let (m, t) = (wide(msg), wide(UI_TITLE));
    unsafe { MessageBoxW(std::ptr::null_mut(), m.as_ptr(), t.as_ptr(), MB_OK | MB_ICONINFORMATION) };
}

/// Abre la ventana (proceso aparte) o la trae al frente si ya está abierta.
pub fn open_ui() {
    if ui_running() {
        let t = wide(UI_TITLE);
        let hwnd = unsafe { FindWindowW(null(), t.as_ptr()) };
        if !hwnd.is_null() {
            unsafe {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
        }
        return;
    }
    if let Ok(exe) = std::env::current_exe() {
        spawn_ui(&exe);
    }
}

/// Lanza `exe ui` desacoplado. La E/S estándar va a null: si se heredan los identificadores de
/// consola (no válidos en un proceso sin consola), la ventana se cierra nada más arrancar.
pub fn spawn_ui(exe: &std::path::Path) {
    use std::process::{Command, Stdio};
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    let _ = Command::new(exe)
        .arg("ui")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(DETACHED_PROCESS)
        .spawn();
}

/// Rectángulo del cliente de LoL en puntos lógicos (x, y, ancho, alto) y ancho total del escritorio.
pub fn client_rect() -> Option<([f32; 4], f32)> {
    let class = wide("RCLIENT");
    let hwnd = unsafe { FindWindowW(class.as_ptr(), null()) };
    if hwnd.is_null() || unsafe { IsIconic(hwnd) } != 0 || unsafe { IsWindowVisible(hwnd) } == 0 {
        return None;
    }
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    if unsafe { GetWindowRect(hwnd, &mut r) } == 0 {
        return None;
    }
    // Durante la partida el cliente deja su ventana con tamaños raros (p. ej. 78 px de alto).
    if r.bottom - r.top < 400 || r.right - r.left < 600 {
        return None;
    }
    let scale = (unsafe { GetDpiForWindow(hwnd) } as f32 / 96.0).max(1.0);
    let screen_right =
        unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) + GetSystemMetrics(SM_CXVIRTUALSCREEN) } as f32 / scale;
    Some((
        [
            r.left as f32 / scale,
            r.top as f32 / scale,
            (r.right - r.left) as f32 / scale,
            (r.bottom - r.top) as f32 / scale,
        ],
        screen_right,
    ))
}

// ---------------------------------------------------------------- bandeja del sistema

const WM_TRAY: u32 = WM_APP + 1;
const ID_OPEN: usize = 1;
const ID_QUIT: usize = 2;
const ID_REIMPORT: usize = 3;
const ID_UPDATE: usize = 4;
const ID_VERSION: usize = 5;
/// Mensaje que Windows difunde cuando se vuelve a crear la barra de tareas (Explorer reiniciado).
static TASKBAR_CREATED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static TRAY_ICON: std::sync::atomic::AtomicPtr<core::ffi::c_void> = std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

/// Pone el icono en la bandeja y atiende sus mensajes. Bloquea el hilo actual.
pub fn run_tray() {
    unsafe {
        let hinst = GetModuleHandleW(null());
        let class = wide("bronzePlannerTray");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(tray_proc),
            hInstance: hinst,
            lpszClassName: class.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);
        // Ventana normal pero nunca visible (no de solo mensajes): solo así recibe el aviso
        // "TaskbarCreated" para volver a poner el icono si Explorer se reinicia.
        let taskbar = wide("TaskbarCreated");
        TASKBAR_CREATED.store(RegisterWindowMessageW(taskbar.as_ptr()), std::sync::atomic::Ordering::SeqCst);
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            class.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            null(),
        );
        if hwnd.is_null() {
            crate::log!("No se pudo crear la ventana de la bandeja");
            return;
        }
        TRAY_HWND.store(hwnd as _, std::sync::atomic::Ordering::SeqCst);
        // Icono 1 incrustado en el exe (assets/logo.ico, ver build.rs), al tamaño pequeño del
        // sistema para que no se vea borroso.
        let (cx, cy) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
        let mut icon = LoadImageW(hinst, 1 as _, IMAGE_ICON, cx, cy, LR_SHARED) as HICON;
        if icon.is_null() {
            icon = LoadIconW(std::ptr::null_mut(), IDI_APPLICATION);
        }
        TRAY_ICON.store(icon as _, std::sync::atomic::Ordering::SeqCst);
        add_tray_icon(hwnd);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

/// Añade el icono a la bandeja (al arrancar y cada vez que Explorer se reinicia).
unsafe fn add_tray_icon(hwnd: HWND) {
    let mut nid = notify_data(hwnd);
    nid.hIcon = TRAY_ICON.load(std::sync::atomic::Ordering::SeqCst) as HICON;
    let tip = wide("Bronze Planner");
    nid.szTip[..tip.len()].copy_from_slice(&tip);
    // Al iniciar sesión la bandeja puede no estar lista todavía: reintentar unos segundos.
    for _ in 0..10 {
        if Shell_NotifyIconW(NIM_ADD, &nid) != 0 {
            return;
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
    crate::log!("No se pudo añadir el icono a la bandeja");
}

/// Aviso discreto de Windows junto al icono de la bandeja (no roba el foco).
pub fn notify(title: &str, text: &str, warning: bool) {
    let hwnd = TRAY_HWND.load(std::sync::atomic::Ordering::SeqCst) as HWND;
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let mut nid = notify_data(hwnd);
        nid.uFlags = NIF_INFO;
        nid.dwInfoFlags = if warning { NIIF_WARNING } else { NIIF_INFO };
        let copy = |dst: &mut [u16], s: &str| {
            let w: Vec<u16> = s.encode_utf16().take(dst.len() - 1).collect();
            dst[..w.len()].copy_from_slice(&w);
            dst[w.len()] = 0;
        };
        copy(&mut nid.szInfoTitle, title);
        copy(&mut nid.szInfo, text);
        Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

unsafe fn notify_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY;
    nid
}

unsafe extern "system" fn tray_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let taskbar = TASKBAR_CREATED.load(std::sync::atomic::Ordering::SeqCst);
    if taskbar != 0 && msg == taskbar {
        add_tray_icon(hwnd);
        return 0;
    }
    if msg == WM_TRAY {
        match lparam as u32 {
            WM_LBUTTONUP | WM_LBUTTONDBLCLK => open_ui(),
            WM_RBUTTONUP => {
                let menu = CreatePopupMenu();
                crate::config::Config::load(); // aplica el idioma elegido en la ventana
                let version = wide(&format!("Bronze Planner v{}", env!("CARGO_PKG_VERSION")));
                let open = wide(crate::i18n::t("Abrir Bronze Planner"));
                let reimport = wide(crate::i18n::t("Reimportar build"));
                let update = wide(crate::i18n::t("Buscar actualizaciones"));
                let quit = wide(crate::i18n::t("Salir"));
                AppendMenuW(menu, MF_STRING | MF_GRAYED, ID_VERSION, version.as_ptr());
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
                AppendMenuW(menu, MF_STRING, ID_OPEN, open.as_ptr());
                AppendMenuW(menu, MF_STRING, ID_REIMPORT, reimport.as_ptr());
                AppendMenuW(menu, MF_STRING, ID_UPDATE, update.as_ptr());
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
                AppendMenuW(menu, MF_STRING, ID_QUIT, quit.as_ptr());
                let mut p = POINT { x: 0, y: 0 };
                GetCursorPos(&mut p);
                // Necesario para que el menú se cierre al hacer clic fuera.
                SetForegroundWindow(hwnd);
                let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, hwnd, null());
                DestroyMenu(menu);
                match cmd as usize {
                    ID_OPEN => open_ui(),
                    ID_REIMPORT => {
                        std::thread::spawn(crate::app::reimport);
                    }
                    ID_UPDATE => {
                        std::thread::spawn(crate::update::check_from_tray);
                    }
                    ID_QUIT => {
                        let nid = notify_data(hwnd);
                        Shell_NotifyIconW(NIM_DELETE, &nid);
                        crate::log!("Cerrado desde la bandeja");
                        std::process::exit(0);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        return 0;
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

/// Ruta absoluta dentro de `%SystemRoot%` (por defecto `C:\Windows`).
pub fn windows_exe(name: &str) -> std::path::PathBuf {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    std::path::PathBuf::from(root).join(name)
}
