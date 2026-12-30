//! Proceso de fondo: reacciona a la selección de campeón e importa automáticamente.

use crate::config::Config;
use crate::i18n::t;
use crate::import::{self, GameData, MyPick, Parts, Store};
use crate::lcu::Lcu;
use crate::log;
use serde_json::Value;
use std::time::{Duration, Instant};
use tungstenite::Message;

const CHAMP_SELECT_EVENT: &str = "OnJsonApiEvent_lol-champ-select_v1_session";
const READY_CHECK_EVENT: &str = "OnJsonApiEvent_lol-matchmaking_v1_ready-check";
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
    /// Partes ya importadas para la clave actual (al fallar una, solo se reintenta esa).
    done: (String, Parts),
    /// Clave de la que ya se avisó del fallo (un aviso por selección y campeón).
    notified: Option<String>,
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
        Ok(Self { lcu, store, gd, mode: None, applied: None, failed: None, done: Default::default(), notified: None })
    }

    pub fn run(&mut self) -> Result<(), String> {
        let mut ws = self.lcu.websocket(&[CHAMP_SELECT_EVENT, READY_CHECK_EVENT])?;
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
            if v[1] == READY_CHECK_EVENT {
                self.on_ready_check(&ev["data"]);
                continue;
            }
            if ev["eventType"] == "Delete" {
                self.mode = None;
                self.applied = None;
                self.failed = None;
                self.done = Default::default();
                self.notified = None;
            } else {
                self.on_session(&ev["data"]);
            }
        }
    }

    /// Partida encontrada: aceptarla si el usuario lo activó y aún no ha respondido.
    fn on_ready_check(&mut self, rc: &Value) {
        if rc["state"] == "InProgress" && rc["playerResponse"] == "None" && Config::load().auto_accept {
            match self.lcu.request("POST", "/lol-matchmaking/v1/ready-check/accept", None) {
                Ok(_) => log!("Partida aceptada automáticamente"),
                Err(e) => log!("No se pudo aceptar la partida: {e}"),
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
                // Solo si hay algo que mostrar: en modos no soportados la ventana estaría vacía.
                if m.is_some() && Config::load().auto_open {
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
                let _ = self.store.build(&c.alias, &pos, mode, &Config::load().build_tier);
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
        if self.done.0 != key {
            self.done = (key.clone(), Parts::default());
        }
        let cfg = Config::load();
        let want = Parts::from_cfg(&cfg).minus(self.done.1);
        let pos = self.store.position(&c, &pick.assigned, mode);
        let t0 = Instant::now();
        let errors = match self.store.build(&c.alias, &pos, mode, &cfg.build_tier) {
            Ok(b) => {
                crate::overlay::set_plan(&c.alias, b.skill_order.clone(), &pos);
                let (done, errors) =
                    import::import_parts(&self.lcu, &self.gd, &b, pick.locked, &pos, mode, cfg.flash_on_f, want);
                self.done.1 = self.done.1.union(done);
                errors
            }
            Err(e) => vec![e],
        };
        if errors.is_empty() {
            log!("Importado {} {pos} ({mode}) en {} ms", c.name, t0.elapsed().as_millis());
            self.applied = Some(key);
            self.failed = None;
        } else {
            let e = errors.join("; ");
            log!("Fallo importando {} {pos} ({mode}): {e}", c.name);
            if self.notified.as_deref() != Some(key.as_str()) {
                crate::win::notify(&crate::i18n::tf("No se pudo importar la build de {}", &[&c.name]), &e, true);
                self.notified = Some(key.clone());
            }
            self.failed = Some((key, Instant::now()));
        }
    }
}

/// "Reimportar build" del menú de la bandeja: vuelve a importar la build del campeón bloqueado,
/// con una conexión propia (no depende del bucle de eventos). Avisa del resultado.
pub fn reimport() {
    let result = (|| -> Result<String, String> {
        let (port, pw) = crate::lcu::read_lockfile().ok_or(t("El cliente de LoL no está abierto."))?;
        let lcu = Lcu::new(port, &pw)?;
        let session = lcu.get("/lol-champ-select/v1/session").map_err(|_| t("No estás en la selección de campeón."))?;
        let pick = import::my_pick(&session).ok_or(t("No estás en la selección de campeón."))?;
        if pick.locked == 0 {
            return Err(t("Bloquea un campeón primero.").into());
        }
        let mode = import::detect_mode(&lcu).1.ok_or(t("Este modo de juego no está soportado."))?;
        let gd = GameData::load(&lcu)?;
        let c = gd.champs.get(&pick.locked).cloned().ok_or("?")?;
        let mut store = Store::new()?;
        let pos = store.position(&c, &pick.assigned, mode);
        let b = store.build(&c.alias, &pos, mode, &Config::load().build_tier)?;
        crate::overlay::set_plan(&c.alias, b.skill_order.clone(), &pos);
        import::import(&lcu, &gd, &b, pick.locked, &pos, mode, &Config::load())?;
        log!("Reimportado desde la bandeja: {} {pos} ({mode})", c.name);
        Ok(c.name)
    })();
    match result {
        Ok(name) => crate::win::notify(t("Build reimportada"), &name, false),
        Err(e) => crate::win::notify(t("No se pudo reimportar"), &e, true),
    }
}
