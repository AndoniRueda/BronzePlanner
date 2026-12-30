//! Nombres e iconos de objetos, runas, hechizos y campeones.
//!
//! Se leen del cliente de LoL si está abierto (local, al instante) y si no de CommunityDragon,
//! que publica los mismos ficheros del cliente.

use crate::lcu::{self, Lcu};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const CDN: &str = "https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/default/";
const LOADER_THREADS: usize = 4;
/// Espera antes de volver a pedir un icono que no se pudo descargar.
const RETRY: Duration = Duration::from_secs(60);
const ASSETS: &str = "/lol-game-data/assets/";

#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    /// Ruta del cliente: `/lol-game-data/assets/...`.
    pub icon: String,
}

#[derive(Default)]
pub struct StaticData {
    pub items: HashMap<i64, Entry>,
    /// Runas y árboles de runas.
    pub perks: HashMap<i64, Entry>,
    pub spells: HashMap<i64, Entry>,
    pub champs: HashMap<i64, Entry>,
    /// Alias interno de cada campeón ("MonkeyKing"), para cruzar con los nombres de OP.GG.
    pub aliases: HashMap<i64, String>,
}

pub fn champ_icon(id: i64) -> String {
    format!("/lol-game-data/assets/v1/champion-icons/{id}.png")
}

fn cdn_url(path: &str) -> String {
    format!("{CDN}{}", path.trim_start_matches(ASSETS).to_lowercase())
}

/// Fuente de ficheros del cliente: la API local o CommunityDragon.
pub enum Source<'a> {
    Lcu(&'a Lcu),
    Cdn(&'a ureq::Agent),
}

impl Source<'_> {
    fn json(&self, path: &str) -> Result<Value, String> {
        match self {
            Source::Lcu(l) => l.get(path),
            Source::Cdn(a) => a
                .get(&cdn_url(path))
                .call()
                .map_err(|e| e.to_string())?
                .into_string()
                .map_err(|e| e.to_string())
                .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string())),
        }
    }
}

pub fn cdn_agent() -> ureq::Agent {
    let tls = native_tls::TlsConnector::new().expect("TLS");
    ureq::AgentBuilder::new().tls_connector(Arc::new(tls)).timeout(Duration::from_secs(15)).build()
}

impl StaticData {
    pub fn load(src: &Source) -> Result<Self, String> {
        let list = |v: &Value| -> HashMap<i64, Entry> {
            v.as_array()
                .into_iter()
                .flatten()
                .filter_map(|e| {
                    Some((
                        e["id"].as_i64()?,
                        Entry {
                            name: e["name"].as_str()?.to_string(),
                            icon: e["iconPath"].as_str().unwrap_or("").to_string(),
                        },
                    ))
                })
                .collect()
        };
        let mut perks = list(&src.json("/lol-game-data/assets/v1/perks.json")?);
        perks.extend(list(&src.json("/lol-game-data/assets/v1/perkstyles.json")?["styles"]));
        let summary = src.json("/lol-game-data/assets/v1/champion-summary.json")?;
        let mut champs = HashMap::new();
        let mut aliases = HashMap::new();
        for c in summary.as_array().into_iter().flatten() {
            let (Some(id), Some(name)) = (c["id"].as_i64().filter(|i| *i > 0), c["name"].as_str()) else { continue };
            champs.insert(id, Entry { name: name.to_string(), icon: champ_icon(id) });
            if let Some(alias) = c["alias"].as_str() {
                aliases.insert(id, alias.to_string());
            }
        }
        Ok(Self {
            items: list(&src.json("/lol-game-data/assets/v1/items.json")?),
            perks,
            spells: list(&src.json("/lol-game-data/assets/v1/summoner-spells.json")?),
            champs,
            aliases,
        })
    }

    pub fn champ_name(&self, id: i64) -> String {
        self.champs.get(&id).map(|e| e.name.clone()).unwrap_or_else(|| format!("#{id}"))
    }
}

#[derive(Clone)]
enum Img {
    Loading,
    Ready(Arc<[u8]>),
    Failed(Instant),
}

/// Caché de iconos con descarga en segundo plano.
#[derive(Clone)]
pub struct Images {
    map: Arc<Mutex<HashMap<String, Img>>>,
    tx: Sender<String>,
}

impl Images {
    pub fn new(ctx: egui::Context) -> Self {
        let (tx, rx) = channel::<String>();
        let rx = Arc::new(Mutex::new(rx));
        let map: Arc<Mutex<HashMap<String, Img>>> = Arc::default();
        for _ in 0..LOADER_THREADS {
            let (rx, map, ctx) = (rx.clone(), map.clone(), ctx.clone());
            std::thread::spawn(move || loader(rx, map, ctx));
        }
        Self { map, tx }
    }

    /// Bytes del icono si ya está descargado; si no, lo pide (una vez, o de nuevo al minuto si falló).
    /// Solo rutas de iconos del cliente: la petición local lleva la contraseña del cliente.
    pub fn get(&self, path: &str) -> Option<Arc<[u8]>> {
        if !path.starts_with(ASSETS) || path.contains("..") {
            return None;
        }
        let mut map = self.map.lock().unwrap();
        match map.get(path) {
            Some(Img::Ready(b)) => Some(b.clone()),
            Some(Img::Loading) => None,
            Some(Img::Failed(at)) if at.elapsed() < RETRY => None,
            _ => {
                map.insert(path.to_string(), Img::Loading);
                let _ = self.tx.send(path.to_string());
                None
            }
        }
    }
}

fn loader(rx: Arc<Mutex<Receiver<String>>>, map: Arc<Mutex<HashMap<String, Img>>>, ctx: egui::Context) {
    let cdn = cdn_agent();
    let mut lcu: Option<Lcu> = None;
    loop {
        let Ok(path) = rx.lock().unwrap().recv() else { return };
        if lcu.is_none() {
            lcu = lcu::read_lockfile().and_then(|(port, pw)| Lcu::new(port, &pw).ok());
        }
        let local = lcu.as_ref().and_then(|l| l.get_bytes(&path).ok());
        if local.is_none() {
            lcu = None;
        }
        let bytes = local.or_else(|| {
            let r = cdn.get(&cdn_url(&path)).call().ok()?;
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut r.into_reader(), &mut buf).ok()?;
            Some(buf)
        });
        let img = bytes.map(|b| Img::Ready(b.into())).unwrap_or_else(|| Img::Failed(Instant::now()));
        map.lock().unwrap().insert(path, img);
        ctx.request_repaint();
    }
}
