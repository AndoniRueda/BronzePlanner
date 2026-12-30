//! Idioma de la interfaz.
//!
//! Los textos se escriben en español en el código y se traducen al mostrarlos con `t("texto")`
//! (o `tf("texto con {}", &[&valor])` si llevan datos). Las traducciones están en
//! `i18n/<código>.json`, que van dentro del ejecutable: cada fichero asocia el texto español a
//! su traducción. Si falta una entrada se muestra el español. El test `tables_are_complete`
//! comprueba que todos los textos del código están traducidos en todos los idiomas.
//!
//! Si un mismo texto español necesita traducciones distintas, la clave lleva un contexto tras
//! `|` (p. ej. `t("Oro|columna")`): en español se muestra solo lo anterior a la barra.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Es,
    En,
    Pt,
    Fr,
    De,
    It,
    Ru,
    Zh,
    Ko,
}

impl Lang {
    pub const ALL: [Lang; 9] = [Lang::Es, Lang::En, Lang::Pt, Lang::Fr, Lang::De, Lang::It, Lang::Ru, Lang::Zh, Lang::Ko];

    /// Código que se guarda en `config.json`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Es => "es",
            Lang::En => "en",
            Lang::Pt => "pt-BR",
            Lang::Fr => "fr",
            Lang::De => "de",
            Lang::It => "it",
            Lang::Ru => "ru",
            Lang::Zh => "zh-CN",
            Lang::Ko => "ko",
        }
    }

    /// Nombre del idioma en ese mismo idioma (para el selector).
    pub fn native(self) -> &'static str {
        match self {
            Lang::Es => "Español",
            Lang::En => "English",
            Lang::Pt => "Português",
            Lang::Fr => "Français",
            Lang::De => "Deutsch",
            Lang::It => "Italiano",
            Lang::Ru => "Русский",
            Lang::Zh => "简体中文",
            Lang::Ko => "한국어",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code().eq_ignore_ascii_case(code))
    }

    fn table(self) -> Option<&'static str> {
        Some(match self {
            Lang::Es => return None,
            Lang::En => include_str!("../i18n/en.json"),
            Lang::Pt => include_str!("../i18n/pt-BR.json"),
            Lang::Fr => include_str!("../i18n/fr.json"),
            Lang::De => include_str!("../i18n/de.json"),
            Lang::It => include_str!("../i18n/it.json"),
            Lang::Ru => include_str!("../i18n/ru.json"),
            Lang::Zh => include_str!("../i18n/zh-CN.json"),
            Lang::Ko => include_str!("../i18n/ko.json"),
        })
    }
}

/// Idioma de Windows (el de la interfaz del usuario). Inglés si no es uno de los disponibles.
pub fn system() -> Lang {
    let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3FF;
    match id {
        0x0A => Lang::Es,
        0x16 => Lang::Pt,
        0x0C => Lang::Fr,
        0x07 => Lang::De,
        0x10 => Lang::It,
        0x19 => Lang::Ru,
        0x04 => Lang::Zh,
        0x12 => Lang::Ko,
        _ => Lang::En,
    }
}

const UNSET: u8 = u8::MAX;
static CURRENT: AtomicU8 = AtomicU8::new(UNSET);

/// Aplica el ajuste de `config.json`: un código de idioma o "auto" (el de Windows).
/// `BP_UI_LANG=<código>` lo sustituye (solo para capturas de pantalla).
pub fn set(setting: &str) {
    let forced = std::env::var("BP_UI_LANG").ok().and_then(|c| Lang::from_code(&c));
    let lang = forced.or_else(|| Lang::from_code(setting)).unwrap_or_else(system);
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

pub fn current() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        UNSET => {
            let lang = system();
            CURRENT.store(lang as u8, Ordering::Relaxed);
            lang
        }
        i => Lang::ALL[i as usize],
    }
}

fn map(lang: Lang) -> Option<&'static HashMap<String, String>> {
    static MAPS: [OnceLock<HashMap<String, String>>; 9] = [const { OnceLock::new() }; 9];
    let json = lang.table()?;
    Some(MAPS[lang as usize].get_or_init(|| serde_json::from_str(json).unwrap_or_default()))
}

/// Traduce un texto escrito en español al idioma actual.
pub fn t(es: &'static str) -> &'static str {
    match map(current()).and_then(|m| m.get(es)) {
        Some(s) => s.as_str(),
        None => es.split('|').next().unwrap_or(es),
    }
}

/// Traduce y rellena cada `{}` con el siguiente valor, en orden.
pub fn tf(es: &'static str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::new();
    let mut args = args.iter();
    let mut parts = t(es).split("{}");
    if let Some(first) = parts.next() {
        out.push_str(first);
    }
    for part in parts {
        if let Some(a) = args.next() {
            out.push_str(&a.to_string());
        }
        out.push_str(part);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Textos usados en el código: el literal que va justo detrás de `t(` o `tf(`.
    fn keys_in_source() -> Vec<String> {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("i18n.rs") {
                    out.push(p);
                }
            }
        }
        let mut files = Vec::new();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
        let mut keys = Vec::new();
        for f in files {
            let src = std::fs::read_to_string(&f).unwrap();
            let b = src.as_bytes();
            let mut i = 0;
            while i < b.len() {
                let hit = ["t(\"", "tf(\""].iter().find(|p| b[i..].starts_with(p.as_bytes()));
                let boundary = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
                if let (Some(p), true) = (hit, boundary) {
                    let start = i + p.len();
                    let mut s = String::new();
                    let mut j = start;
                    while b[j] != b'"' {
                        if b[j] == b'\\' {
                            j += 1;
                            match b[j] {
                                b'n' => s.push('\n'),
                                b'"' => s.push('"'),
                                b'\\' => s.push('\\'),
                                b'\n' | b'\r' => {
                                    while b[j + 1].is_ascii_whitespace() {
                                        j += 1;
                                    }
                                }
                                c => panic!("escape \\{} sin soportar en {}", c as char, f.display()),
                            }
                            j += 1;
                        } else {
                            let ch = src[j..].chars().next().unwrap();
                            s.push(ch);
                            j += ch.len_utf8();
                        }
                    }
                    keys.push(s);
                    i = j + 1;
                } else {
                    i += 1;
                }
            }
        }
        keys.sort();
        keys.dedup();
        keys
    }

    #[test]
    fn tables_are_complete() {
        let keys = keys_in_source();
        assert!(keys.len() > 50, "solo {} textos encontrados", keys.len());
        let mut problems = Vec::new();
        for lang in Lang::ALL.into_iter().skip(1) {
            let m: HashMap<String, String> = serde_json::from_str(lang.table().unwrap())
                .unwrap_or_else(|e| panic!("{}.json no es válido: {e}", lang.code()));
            for k in &keys {
                match m.get(k) {
                    None => problems.push(format!("{}: falta {k:?}", lang.code())),
                    Some(v) if v.matches("{}").count() != k.matches("{}").count() => {
                        problems.push(format!("{}: los {{}} no coinciden en {k:?}", lang.code()))
                    }
                    _ => {}
                }
            }
            for k in m.keys() {
                if !keys.contains(k) {
                    problems.push(format!("{}: sobra {k:?}", lang.code()));
                }
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    fn fills_placeholders() {
        CURRENT.store(Lang::Es as u8, Ordering::Relaxed);
        assert_eq!(tf("v{} de {}", &[&1, &"x"]), "v1 de x");
        assert_eq!(t("Oro|columna"), "Oro");
    }
}
