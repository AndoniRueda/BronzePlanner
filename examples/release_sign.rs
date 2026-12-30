//! Firma de releases de Bronze Planner (herramienta del autor; no forma parte del programa).
//!
//! La clave privada se guarda fuera del repositorio, en `%USERPROFILE%\.bronzeplanner\release-signing.key`.
//! Haz una copia de seguridad: sin ella no se pueden publicar actualizaciones automáticas.
//!
//! ```text
//! cargo run --example release_sign -- keygen
//! cargo run --example release_sign -- pubkey
//! cargo run --example release_sign -- sign <versión> <ruta\bronzeplanner.exe>   # crea <exe>.sig
//! ```
//!
//! Se firma el texto `bronzePlanner <versión> <sha256 del exe>`: la firma ata el ejecutable a su
//! versión, así que no se puede reutilizar una versión antigua firmada para hacerla pasar por nueva.

use base64::Engine;
use ed25519_dalek::{Signer, SigningKey};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

fn key_path() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").expect("USERPROFILE");
    PathBuf::from(home).join(".bronzeplanner").join("release-signing.key")
}

fn load_key() -> SigningKey {
    let txt = std::fs::read_to_string(key_path()).expect("no se encuentra la clave; ejecuta keygen");
    let bytes = base64::engine::general_purpose::STANDARD.decode(txt.trim()).expect("clave en base64");
    SigningKey::from_bytes(&bytes.try_into().expect("clave de 32 bytes"))
}

fn print_pubkey(k: &SigningKey) {
    let p = k.verifying_key().to_bytes();
    let list: Vec<String> = p.iter().map(|b| format!("0x{b:02x}")).collect();
    println!("Clave pública (src/update.rs, PUBLIC_KEY):\n[{}]", list.join(", "));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("keygen") => {
            let path = key_path();
            assert!(!path.exists(), "ya existe {}: no se sobrescribe", path.display());
            let mut seed = [0u8; 32];
            getrandom::getrandom(&mut seed).expect("aleatoriedad del sistema");
            let k = SigningKey::from_bytes(&seed);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, base64::engine::general_purpose::STANDARD.encode(k.to_bytes())).unwrap();
            println!("Clave privada guardada en {}", path.display());
            print_pubkey(&k);
        }
        Some("pubkey") => print_pubkey(&load_key()),
        Some("sign") if args.len() == 3 => {
            let version = args[1].trim_start_matches('v');
            let exe = std::fs::read(&args[2]).expect("no se puede leer el exe");
            // El exe lleva su versión en el user agent: si no coincide, la release se reinstalaría
            // en bucle en todos los equipos (se vería siempre "más nueva" que la que corre).
            let marker = format!("BronzePlanner/{version}");
            let m = marker.as_bytes();
            let found = exe
                .windows(m.len() + 1)
                .any(|w| &w[..m.len()] == m && !(w[m.len()].is_ascii_digit() || w[m.len()] == b'.'));
            assert!(found, "el exe no es la versión {version} (no contiene \"{marker}\"): no se firma");
            let sha = hex(&Sha256::digest(&exe));
            let msg = format!("bronzePlanner {version} {sha}");
            let sig = load_key().sign(msg.as_bytes());
            let out = format!("{}.sig", args[2]);
            std::fs::write(&out, base64::engine::general_purpose::STANDARD.encode(sig.to_bytes())).unwrap();
            println!("Firmado: {msg}\n-> {out}");
        }
        _ => eprintln!("uso: keygen | pubkey | sign <versión> <exe>"),
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
