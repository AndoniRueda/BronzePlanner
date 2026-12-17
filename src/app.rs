//! Proceso de fondo: reacciona a la selección de campeón e importa automáticamente.

use crate::config::Config;
use crate::import::{self, GameData, MyPick, Store};
use crate::lcu::Lcu;
use crate::log;
use serde_json::Value;
use std::time::{Duration, Instant};
use tungstenite::Message;

const CHAMP_SELECT_EVENT: &str = "OnJsonApiEvent_lol-champ-select_v1_session";
const RETRY_AFTER: Duration = Duration::from_secs(5);

/// Una conexión con el cliente: dura mientras el cliente esté abierto.
pub struct Session<'a> {
    lcu: Lcu,
    store: &'a mut Store,
    gd: GameData,
    /// Modo de la selección de campeón actual (None = fuera de selección; Some(None) = modo no soportado).
    mode: Option<Option<&'static str>>,
    applied: Option<String>,
    failed: Option<(String, Instant)>,
}

impl<'a> Session<'a> {
    pub fn connect(lcu: Lcu, store: &'a mut Store) -> Result<Self, String> {
        // El lockfile aparece antes de que la API esté lista: esperar a que responda.
        let start = Instant::now();
        let gd = loop {
            match GameData::load(&lcu) {
                Ok(gd) => break gd,
                Err(_) if start.elapsed() < Duration::from_secs(120) => std::thread::sleep(Duration::from_secs(2)),
                Err(e) => return Err(e),
            }
        };
        // Guardar la región para poder buscar perfiles con el cliente cerrado.
        if let Some(region) = lcu.get("/riotclient/region-locale").ok().and_then(|r| r["region"].as_str().map(String::from)) {
            let mut cfg = Config::load();
            if cfg.region != region {
                cfg.region = region;
                cfg.save();
            }
        }
        Ok(Self { lcu, store, gd, mode: None, applied: None, failed: None })
    }

    pub fn run(&mut self) -> Result<(), String> {
        let mut ws = self.lcu.websocket(&[CHAMP_SELECT_EVENT])?;
        log!("Conectado al cliente; esperando selección de campeón");
        // Por si la app arranca con la selección de campeón ya en marcha.
        if let Ok(s) = self.lcu.get("/lol-champ-select/v1/session") {
            self.on_session(&s);
        }
        loop {
            let msg = ws.read().map_err(|e| format!("conexión con el cliente cerrada: {e}"))?;
            let Message::Text(txt) = msg else { continue };
            let Ok(v) = serde_json::from_str::<Value>(txt.as_str()) else { continue };
            if v[0] != 8 {
                continue;
            }
            let ev = &v[2];
            if ev["eventType"] == "Delete" {
                self.mode = None;
                self.applied = None;
                self.failed = None;
            } else {
                self.on_session(&ev["data"]);
            }
        }
    }

    fn on_session(&mut self, s: &Value) {
        let Some(pick) = import::my_pick(s) else { return };
        let mode = match self.mode {
            Some(m) => m,
            None => {
                // Primera noticia de esta selección de campeón.
                let (name, m) = import::detect_mode(&self.lcu);
                log!("Selección de campeón: modo {name} -> {}", m.unwrap_or("no soportado"));
                self.mode = Some(m);
                if Config::load().auto_open {
                    crate::win::open_ui();
                }
                m
            }
        };
        let Some(mode) = mode else { return };

        if pick.locked > 0 {
            self.apply(&pick, mode);
        } else if pick.hover > 0 {
            // Precarga para que al bloquear la importación sea instantánea.
            if let Some(c) = self.gd.champs.get(&pick.hover).cloned() {
                let pos = self.store.position(&c, &pick.assigned, mode);
                let _ = self.store.build(&c.alias, &pos, mode);
            }
        }
    }

    fn apply(&mut self, pick: &MyPick, mode: &str) {
        let key = format!("{}|{}|{mode}", pick.locked, pick.assigned);
        if self.applied.as_deref() == Some(key.as_str()) {
            return;
        }
        if matches!(&self.failed, Some((k, t)) if *k == key && t.elapsed() < RETRY_AFTER) {
            return;
        }
        let Some(c) = self.gd.champs.get(&pick.locked).cloned() else {
            log!("Campeón desconocido: {}", pick.locked);
            return;
        };
        let pos = self.store.position(&c, &pick.assigned, mode);
        let t0 = Instant::now();
        let cfg = Config::load();
        let result = self
            .store
            .build(&c.alias, &pos, mode)
            .inspect(|b| crate::overlay::set_plan(&c.alias, b.skill_order.clone(), &pos))
            .and_then(|b| import::import(&self.lcu, &self.gd, &b, pick.locked, &pos, mode, &cfg));
        match result {
            Ok(()) => {
                log!("Importado {} {pos} ({mode}) en {} ms", c.name, t0.elapsed().as_millis());
                self.applied = Some(key);
                self.failed = None;
            }
            Err(e) => {
                log!("Fallo importando {} {pos} ({mode}): {e}", c.name);
                self.failed = Some((key, Instant::now()));
            }
        }
    }
}
