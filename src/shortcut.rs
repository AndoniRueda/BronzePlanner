//! Acceso directo en el menú Inicio (`%APPDATA%\Microsoft\Windows\Start Menu\Programs`), para
//! que el programa aparezca al buscarlo en Windows.
//!
//! El `.lnk` se escribe directamente con el formato documentado por Microsoft (MS-SHLLINK): una
//! cabecera, el destino (la lista de identificadores del shell, que da Windows con
//! `SHParseDisplayName`, y su ruta en LinkInfo) y la carpeta de trabajo y el icono. Así no hace
//! falta COM ni lanzar ningún script.

use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

const NAME: &str = "Bronze Planner.lnk";

/// Ruta del acceso directo, o None si no se conoce la carpeta del usuario.
pub fn path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs").join(NAME))
}

/// Crea (o rehace) el acceso directo si falta o apunta a otro sitio.
pub fn ensure(exe: &Path) {
    let Some(lnk) = path() else { return };
    let bytes = build(exe, id_list(exe).as_deref());
    if std::fs::read(&lnk).is_ok_and(|old| old == bytes) {
        return;
    }
    if let Some(dir) = lnk.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    match std::fs::write(&lnk, bytes) {
        Ok(()) => crate::log!("Acceso directo en el menú Inicio: {}", lnk.display()),
        Err(e) => crate::log!("No se pudo crear el acceso directo del menú Inicio: {e}"),
    }
}

pub fn remove() {
    if let Some(lnk) = path() {
        let _ = std::fs::remove_file(lnk);
    }
}

fn u16le(v: &mut Vec<u8>, x: u16) {
    v.extend_from_slice(&x.to_le_bytes());
}

fn u32le(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_le_bytes());
}

/// Cadena de StringData: número de caracteres UTF-16 y los caracteres, sin terminador.
fn string_data(v: &mut Vec<u8>, s: &str) {
    let w: Vec<u16> = s.encode_utf16().collect();
    u16le(v, w.len() as u16);
    for c in w {
        u16le(v, c);
    }
}

/// Lista de identificadores del shell de `exe` (con su terminador), tal como la guarda Windows
/// en sus propios accesos directos. None si el fichero no existe.
fn id_list(exe: &Path) -> Option<Vec<u8>> {
    use windows_sys::Win32::UI::Shell::{ILFree, ILGetSize, SHParseDisplayName};
    let wide: Vec<u16> = exe.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut pidl = std::ptr::null_mut();
    let hr = unsafe { SHParseDisplayName(wide.as_ptr(), std::ptr::null_mut(), &mut pidl, 0, std::ptr::null_mut()) };
    if hr < 0 || pidl.is_null() {
        return None;
    }
    let bytes = unsafe {
        let n = ILGetSize(pidl) as usize;
        let b = std::slice::from_raw_parts(pidl as *const u8, n).to_vec();
        ILFree(pidl);
        b
    };
    (bytes.len() <= u16::MAX as usize).then_some(bytes)
}

/// Contenido del `.lnk` que abre `exe`.
fn build(exe: &Path, id_list: Option<&[u8]>) -> Vec<u8> {
    const HAS_ID_LIST: u32 = 0x01;
    const HAS_LINK_INFO: u32 = 0x02;
    const HAS_WORKING_DIR: u32 = 0x10;
    const HAS_ICON_LOCATION: u32 = 0x40;
    const IS_UNICODE: u32 = 0x80;
    let exe_s = exe.to_string_lossy().to_string();
    let dir = exe.parent().map(|d| d.to_string_lossy().to_string()).unwrap_or_default();

    let mut v = Vec::new();
    // ShellLinkHeader (76 bytes).
    u32le(&mut v, 0x4C);
    v.extend_from_slice(&[0x01, 0x14, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46]);
    let id_flag = if id_list.is_some() { HAS_ID_LIST } else { 0 };
    u32le(&mut v, id_flag | HAS_LINK_INFO | HAS_WORKING_DIR | HAS_ICON_LOCATION | IS_UNICODE);
    u32le(&mut v, 0x20); // FILE_ATTRIBUTE_ARCHIVE
    v.extend_from_slice(&[0; 24]); // fechas de creación, acceso y escritura
    u32le(&mut v, 0); // tamaño del destino
    u32le(&mut v, 0); // índice del icono
    u32le(&mut v, 1); // SW_SHOWNORMAL
    u16le(&mut v, 0); // tecla rápida
    v.extend_from_slice(&[0; 10]); // reservado

    if let Some(ids) = id_list {
        u16le(&mut v, ids.len() as u16);
        v.extend_from_slice(ids);
    }

    // LinkInfo: volumen local + ruta (ANSI y Unicode).
    let ansi: Vec<u8> = exe_s.chars().map(|c| if c.is_ascii() { c as u8 } else { b'?' }).collect();
    let unicode: Vec<u16> = exe_s.encode_utf16().collect();
    const HEADER: u32 = 0x24;
    let volume_id: [u8; 17] = {
        let mut b = [0u8; 17];
        b[0..4].copy_from_slice(&17u32.to_le_bytes()); // tamaño
        b[4..8].copy_from_slice(&3u32.to_le_bytes()); // DRIVE_FIXED
        b[12..16].copy_from_slice(&0x10u32.to_le_bytes()); // etiqueta vacía tras la cabecera
        b
    };
    let volume_off = HEADER;
    let base_off = volume_off + volume_id.len() as u32;
    let suffix_off = base_off + ansi.len() as u32 + 1;
    let base_uni_off = suffix_off + 1;
    let suffix_uni_off = base_uni_off + (unicode.len() as u32 + 1) * 2;
    let size = suffix_uni_off + 2;
    u32le(&mut v, size);
    u32le(&mut v, HEADER);
    u32le(&mut v, 1); // VolumeIDAndLocalBasePath
    u32le(&mut v, volume_off);
    u32le(&mut v, base_off);
    u32le(&mut v, 0); // sin ruta de red
    u32le(&mut v, suffix_off);
    u32le(&mut v, base_uni_off);
    u32le(&mut v, suffix_uni_off);
    v.extend_from_slice(&volume_id);
    v.extend_from_slice(&ansi);
    v.push(0);
    v.push(0); // sufijo común vacío
    for c in &unicode {
        u16le(&mut v, *c);
    }
    u16le(&mut v, 0);
    u16le(&mut v, 0); // sufijo común vacío (Unicode)

    // StringData: carpeta de trabajo e icono (el del propio ejecutable).
    string_data(&mut v, &dir);
    string_data(&mut v, &exe_s);
    u32le(&mut v, 0); // fin de ExtraData
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_layout() {
        let exe = Path::new(r"C:\Users\x\AppData\Local\bronzePlanner\bronzeplanner.exe");
        let b = build(exe, None);
        assert_eq!(&b[0..4], &[0x4C, 0, 0, 0]);
        assert_eq!(u32::from_le_bytes(b[20..24].try_into().unwrap()), 0xD2);
        // LinkInfo justo tras la cabecera; su tamaño coincide con lo escrito.
        let info = u32::from_le_bytes(b[76..80].try_into().unwrap()) as usize;
        let base = 76 + u32::from_le_bytes(b[76 + 16..76 + 20].try_into().unwrap()) as usize;
        assert_eq!(&b[base..base + exe.as_os_str().len()], exe.to_str().unwrap().as_bytes());
        // Tras LinkInfo: carpeta de trabajo, icono y el terminador.
        let dir = r"C:\Users\x\AppData\Local\bronzePlanner";
        let n = u16::from_le_bytes(b[76 + info..78 + info].try_into().unwrap()) as usize;
        assert_eq!(n, dir.len());
        assert_eq!(b.len(), 76 + info + 2 + dir.len() * 2 + 2 + exe.as_os_str().len() * 2 + 4);
    }
}
