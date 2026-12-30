//! Actualización automática desde las releases de GitHub.
//!
//! 1. Se pregunta a la API de GitHub por la última release (al arrancar y una vez al día).
//! 2. Si es más nueva, se descarga `bronzeplanner.exe` y su firma `bronzeplanner.exe.sig`.
//! 3. Solo se acepta si la firma Ed25519 del texto `bronzePlanner <versión> <sha256>` (identificador fijo) es válida con
//!    la clave pública del autor incluida aquí. La clave privada no está en GitHub: aunque alguien
//!    entrara en la cuenta, no podría publicar un ejecutable que se instale solo.
//! 4. Se instala con el LoL cerrado o en el menú principal y con la ventana cerrada: se aparta el
//!    exe en uso (Windows permite renombrarlo), se pone el nuevo y se reinicia el proceso de fondo.

use crate::log::data_dir;
use base64::Engine;
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const LATEST_API: &str = "https://api.github.com/repos/AndoniRueda/BronzePlanner/releases/latest";
/// Las descargas solo se aceptan desde las releases del propio repositorio.
const DOWNLOAD_PREFIX: &str = "https://github.com/AndoniRueda/BronzePlanner/releases/download/";
const EXE_ASSET: &str = "bronzeplanner.exe";
const SIG_ASSET: &str = "bronzeplanner.exe.sig";
const MAX_EXE: u64 = 64 * 1024 * 1024;

/// Clave pública de firma del autor (la privada se guarda fuera del repositorio).
const PUBLIC_KEY: [u8; 32] = [
    0xcd, 0x43, 0x9e, 0xbf, 0x79, 0xff, 0x28, 0x9f, 0xba, 0x6d, 0x52, 0x1e, 0xa4, 0x52, 0x6e, 0x8a, 0x21, 0x52, 0x9b,
    0x2a, 0xbc, 0x56, 0xa0, 0x93, 0xe8, 0x04, 0xcf, 0x79, 0xfd, 0x42, 0xac, 0x06,
];

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// Descarga verificada pendiente de instalar.
#[derive(Serialize, Deserialize)]
struct Pending {
    version: String,
    sig: String,
    /// Pedida a mano ("Buscar ahora"): se instala aunque la actualización automática esté desactivada.
    #[serde(default)]
    manual: bool,
    /// Novedades (texto de la release en GitHub).
    #[serde(default)]
    notes: String,
}

/// Última actualización instalada (la ventana lo muestra una vez).
#[derive(Serialize, Deserialize)]
pub struct Updated {
    pub from: String,
    pub to: String,
    /// Novedades de la versión instalada (texto de la release, en Markdown sencillo).
    #[serde(default)]
    pub notes: String,
}

pub enum Check {
    UpToDate(String),
    /// Descargada y verificada; se instalará en cuanto se pueda.
    Ready(String),
}

fn pending_exe() -> PathBuf {
    data_dir().join("update.exe")
}
fn pending_json() -> PathBuf {
    data_dir().join("update.json")
}
fn old_exe() -> PathBuf {
    data_dir().join("bronzeplanner.old.exe")
}
fn updated_json() -> PathBuf {
    data_dir().join("updated.json")
}

/// "v1.2.3" o "1.2.3" -> (1, 2, 3).
fn parse_version(s: &str) -> Option<(u32, u32, u32)> {
    let mut it = s.trim().trim_start_matches('v').split('.').map(|p| p.parse::<u32>().ok());
    let v = (it.next()??, it.next()??, it.next()??);
    it.next().is_none().then_some(v)
}

fn is_newer(version: &str) -> bool {
    matches!((parse_version(version), parse_version(CURRENT)), (Some(a), Some(b)) if a > b)
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// ¿Está `exe` firmado por el autor para esta versión?
fn verify(version: &str, exe: &[u8], sig_b64: &str) -> Result<(), String> {
    verify_with(&PUBLIC_KEY, version, exe, sig_b64)
}

fn verify_with(key: &[u8; 32], version: &str, exe: &[u8], sig_b64: &str) -> Result<(), String> {
    let key = VerifyingKey::from_bytes(key).map_err(|e| e.to_string())?;
    let raw = base64::engine::general_purpose::STANDARD.decode(sig_b64.trim()).map_err(|_| "firma ilegible")?;
    let sig = Signature::from_slice(&raw).map_err(|_| "firma ilegible")?;
    let msg = format!("bronzePlanner {} {}", version.trim_start_matches('v'), hex(&Sha256::digest(exe)));
    key.verify_strict(msg.as_bytes(), &sig).map_err(|_| "la firma no es válida".to_string())
}

fn agent() -> Result<ureq::Agent, String> {
    let tls = native_tls::TlsConnector::new().map_err(|e| e.to_string())?;
    Ok(ureq::AgentBuilder::new()
        .tls_connector(Arc::new(tls))
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(120))
        .user_agent(concat!("BronzePlanner/", env!("CARGO_PKG_VERSION")))
        .build())
}

fn download(agent: &ureq::Agent, url: &str, max: u64) -> Result<Vec<u8>, String> {
    let resp = agent.get(url).call().map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    resp.into_reader().take(max + 1).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    if buf.len() as u64 > max {
        return Err("descarga demasiado grande".into());
    }
    Ok(buf)
}

/// Busca la última versión y, si es más nueva, la descarga y verifica (queda pendiente de instalar).
pub fn check_and_download() -> Result<Check, String> {
    download_latest(true)
}

/// "Buscar actualizaciones" del menú de la bandeja: como "Buscar ahora", con un aviso del resultado.
pub fn check_from_tray() {
    use crate::i18n::{t, tf};
    match check_and_download() {
        Ok(Check::UpToDate(v)) => crate::win::notify("Bronze Planner", &tf("Tienes la última versión (v{}).", &[&v]), false),
        Ok(Check::Ready(v)) => crate::win::notify(
            "Bronze Planner",
            &tf("v{} descargada y verificada. Se instalará cuando no estés jugando.", &[&v]),
            false,
        ),
        Err(e) => crate::win::notify(t("Buscar actualizaciones"), &tf("No se pudo comprobar: {}", &[&e]), true),
    }
}

fn download_latest(manual: bool) -> Result<Check, String> {
    let agent = agent()?;
    let rel: Value = agent
        .get(LATEST_API)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| e.to_string())?
        .into_string()
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .ok_or("respuesta de GitHub ilegible")?;
    let tag = rel["tag_name"].as_str().ok_or("respuesta de GitHub sin versión")?;
    let version = tag.trim_start_matches('v').to_string();
    if parse_version(&version).is_none() || !is_newer(&version) {
        return Ok(Check::UpToDate(CURRENT.into()));
    }
    if pending_version().as_deref() == Some(version.as_str()) {
        return Ok(Check::Ready(version));
    }
    let asset = |name: &str| -> Result<String, String> {
        let url = rel["assets"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|a| a["name"].as_str() == Some(name))
            .and_then(|a| a["browser_download_url"].as_str())
            .ok_or(format!("la release {tag} no incluye {name}"))?;
        if !url.starts_with(&format!("{DOWNLOAD_PREFIX}{tag}/")) {
            return Err(format!("dirección de descarga inesperada: {url}"));
        }
        Ok(url.to_string())
    };
    let (exe_url, sig_url) = (asset(EXE_ASSET)?, asset(SIG_ASSET)?);
    let sig = String::from_utf8(download(&agent, &sig_url, 1024)?).map_err(|_| "firma ilegible")?;
    let exe = download(&agent, &exe_url, MAX_EXE)?;
    verify(&version, &exe, &sig).map_err(|e| format!("v{version} descartada: {e}"))?;

    let tmp = data_dir().join("update.exe.part");
    std::fs::write(&tmp, &exe).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, pending_exe()).map_err(|e| e.to_string())?;
    let notes = rel["body"].as_str().unwrap_or("").chars().take(4000).collect();
    let p = Pending { version: version.clone(), sig, manual, notes };
    std::fs::write(pending_json(), serde_json::to_string(&p).unwrap_or_default()).map_err(|e| e.to_string())?;
    crate::log!("Actualización v{version} descargada y verificada");
    Ok(Check::Ready(version))
}

fn pending() -> Option<Pending> {
    serde_json::from_str(&std::fs::read_to_string(pending_json()).ok()?).ok()
}

/// Versión descargada pendiente de instalar, si la hay.
pub fn pending_version() -> Option<String> {
    pending().map(|p| p.version).filter(|v| is_newer(v) && pending_exe().exists())
}

fn discard_pending() {
    let _ = std::fs::remove_file(pending_exe());
    let _ = std::fs::remove_file(pending_json());
}

/// ¿Se puede reiniciar ahora sin molestar? Sin partida, fuera de la selección de campeón y de la
/// cola, y con la ventana cerrada.
fn safe_now() -> bool {
    if crate::win::game_running() || crate::win::ui_running() {
        return false;
    }
    let Some((port, pw)) = crate::lcu::read_lockfile() else { return true };
    let Ok(lcu) = crate::lcu::Lcu::new(port, &pw) else { return false };
    match lcu.get("/lol-gameflow/v1/gameflow-phase") {
        Ok(p) => matches!(p.as_str(), Some("None" | "Lobby" | "EndOfGame" | "")),
        // Cliente cerrándose o arrancando: mejor esperar al siguiente intento.
        Err(_) => false,
    }
}

/// Instala la versión pendiente si es el momento. Solo en la copia instalada (proceso de fondo).
/// Si lo hace, arranca la nueva y termina este proceso.
pub fn apply_if_ready() {
    let Some(p) = pending() else { return };
    // Una copia que no es la instalada (p. ej. `console` desde Descargas) no toca nada.
    if !crate::autostart::is_installed_copy() {
        return;
    }
    if !is_newer(&p.version) {
        discard_pending();
        return;
    }
    // Con la actualización automática desactivada solo se instala lo pedido a mano.
    if !p.manual && !crate::config::Config::load().auto_update {
        return;
    }
    if !safe_now() {
        return;
    }
    // Se vuelve a comprobar la firma: el fichero pudo cambiar desde que se descargó.
    let Ok(exe) = std::fs::read(pending_exe()) else { return discard_pending() };
    if let Err(e) = verify(&p.version, &exe, &p.sig) {
        crate::log!("Actualización v{} descartada: {e}", p.version);
        return discard_pending();
    }
    let installed = crate::autostart::installed_exe();
    let old = old_exe();
    let _ = std::fs::remove_file(&old);
    if let Err(e) = std::fs::rename(&installed, &old) {
        crate::log!("No se pudo actualizar (apartar el exe en uso): {e}");
        return;
    }
    if let Err(e) = std::fs::rename(pending_exe(), &installed) {
        crate::log!("No se pudo actualizar (colocar el exe nuevo): {e}");
        let _ = std::fs::rename(&old, &installed);
        return;
    }
    let u = Updated { from: CURRENT.into(), to: p.version.clone(), notes: p.notes.clone() };
    let _ = std::fs::write(updated_json(), serde_json::to_string(&u).unwrap_or_default());
    crate::log!("Actualizado de v{CURRENT} a v{}: reiniciando", p.version);
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    let started = Command::new(&installed)
        .arg("updated")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(DETACHED_PROCESS)
        .spawn();
    match started {
        Ok(_) => {
            let _ = std::fs::remove_file(pending_json());
            crate::win::remove_tray();
            std::process::exit(0);
        }
        Err(e) => {
            // Sin el nuevo en marcha, volver al anterior para no quedarse sin programa.
            crate::log!("No se pudo arrancar la versión nueva: {e}");
            let _ = std::fs::rename(&installed, pending_exe());
            let _ = std::fs::rename(&old, &installed);
            let _ = std::fs::remove_file(updated_json());
        }
    }
}

/// Hilo del proceso de fondo: comprueba al arrancar y cada 24 h; instala cuando se pueda.
pub fn background() {
    // Restos de la actualización anterior (el exe viejo puede tardar en liberarse).
    for _ in 0..30 {
        if !old_exe().exists() || std::fs::remove_file(old_exe()).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    std::thread::sleep(Duration::from_secs(60));
    let mut last_check: Option<std::time::Instant> = None;
    loop {
        let due = last_check.is_none_or(|t| t.elapsed() >= Duration::from_secs(24 * 3600));
        if due && crate::config::Config::load().auto_update && crate::autostart::is_installed_copy() {
            last_check = Some(std::time::Instant::now());
            if let Err(e) = download_latest(false) {
                crate::log!("Buscando actualizaciones: {e}");
                // Sin red al arrancar (Wi-Fi, VPN): volver a intentarlo en una hora, no en 24.
                last_check = std::time::Instant::now().checked_sub(Duration::from_secs(23 * 3600));
            }
        }
        apply_if_ready();
        std::thread::sleep(Duration::from_secs(60));
    }
}

/// Aviso de "actualizado" para la ventana (se borra al leerlo).
pub fn take_updated() -> Option<Updated> {
    let txt = std::fs::read_to_string(updated_json()).ok()?;
    let _ = std::fs::remove_file(updated_json());
    serde_json::from_str(&txt).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn sign(k: &SigningKey, version: &str, exe: &[u8]) -> String {
        let msg = format!("bronzePlanner {version} {}", hex(&Sha256::digest(exe)));
        base64::engine::general_purpose::STANDARD.encode(k.sign(msg.as_bytes()).to_bytes())
    }

    #[test]
    fn versions() {
        assert_eq!(parse_version("v0.1.10"), Some((0, 1, 10)));
        assert_eq!(parse_version("1.2"), None);
        assert_eq!(parse_version("1.2.3-beta"), None);
        assert!(parse_version("0.1.10") > parse_version("0.1.9"));
        assert!(!is_newer(CURRENT));
        assert!(is_newer("999.0.0"));
        assert!(!is_newer("0.0.1"));
    }

    #[test]
    fn signature_binds_exe_and_version() {
        let k = SigningKey::from_bytes(&[7u8; 32]);
        let pk = k.verifying_key().to_bytes();
        let exe = b"MZ ejecutable de prueba";
        let sig = sign(&k, "0.2.0", exe);
        assert!(verify_with(&pk, "0.2.0", exe, &sig).is_ok());
        assert!(verify_with(&pk, "v0.2.0", exe, &sig).is_ok());
        // Otro contenido, otra versión u otra clave: rechazado.
        assert!(verify_with(&pk, "0.2.0", b"MZ modificado", &sig).is_err());
        assert!(verify_with(&pk, "0.3.0", exe, &sig).is_err());
        assert!(verify_with(&PUBLIC_KEY, "0.2.0", exe, &sig).is_err());
        assert!(verify_with(&pk, "0.2.0", exe, "no es base64").is_err());
    }
}
