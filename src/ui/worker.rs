//! Hilo de datos de la ventana: consulta el cliente (1 vez por segundo mientras la ventana está
//! abierta), pide builds y perfiles a OP.GG y ejecuta las órdenes de la interfaz.

use super::assets::{cdn_agent, Source, StaticData};
use crate::config::Config;
use crate::i18n::t;
use crate::import::{self, GameData, Store};
use crate::lcu::{self, Lcu};
use crate::opgg::{self, Build, GameDetail, Match, OpGg, Profile};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const POLL: Duration = Duration::from_secs(1);
const HISTORY: u32 = 10;

#[derive(Clone, PartialEq)]
pub enum Load<T> {
    Loading,
    Ok(T),
    Err(String),
}

#[derive(Clone)]
pub struct ChampView {
    pub id: i64,
    pub locked: bool,
    pub mode: &'static str,
    pub pos: String,
}

#[derive(Clone, PartialEq, Default)]
pub struct Player {
    /// Equipo azul (lado de abajo del mapa) o rojo.
    pub blue: bool,
    pub champion_id: i64,
    pub game_name: String,
    pub tag_line: String,
    /// Hechizos, runa clave y árbol secundario (los da la API del juego tras la pantalla de carga).
    pub spells: Vec<i64>,
    pub keystone: i64,
    pub sub_style: i64,
}

impl Player {
    pub fn riot_id(&self) -> String {
        format!("{}#{}", self.game_name, self.tag_line)
    }
}

/// Perfil + historial, con la región de OP.GG (necesaria para pedir el detalle de partidas).
#[derive(Clone)]
pub struct ProfileView {
    pub profile: Profile,
    pub matches: Vec<Match>,
    pub region: String,
}

/// Estado compartido entre el hilo de datos y la interfaz.
#[derive(Default)]
pub struct State {
    pub connected: bool,
    pub phase: String,
    pub region: String,
    /// Riot ID de la cuenta con la que está abierto el cliente.
    pub client_riot_id: Option<String>,
    pub data: Option<Arc<StaticData>>,
    pub champ: Option<ChampView>,
    pub build: Option<Load<Build>>,
    pub support_item: Option<i64>,
    /// Resultado de la última importación manual (ok, mensaje).
    pub import_msg: Option<(bool, String)>,
    /// Jugadores visibles: aliados en selección de campeón (si Riot muestra sus nombres) o los
    /// 10 de la partida.
    pub players: Vec<Player>,
    pub profiles: HashMap<String, Load<Profile>>,
    pub search: Option<Load<ProfileView>>,
    pub own: Option<Load<ProfileView>>,
    /// Detalle de partidas del historial, por id de OP.GG.
    pub details: HashMap<String, Load<GameDetail>>,
}

pub enum Cmd {
    SetPosition(String),
    Import,
    ApplySpells,
    Search { name: String, tag: String, region: String },
    /// Cargar (o recargar) el perfil propio configurado.
    LoadOwn,
    MatchDetail { id: String, created_at: String, region: String },
}

pub type Shared = Arc<Mutex<State>>;

struct Worker {
    shared: Shared,
    ctx: egui::Context,
    store: Store,
    lcu: Option<Lcu>,
    gd: Option<GameData>,
    /// Modo de la selección de campeón actual (se consulta una vez por selección).
    mode: Option<Option<&'static str>>,
    pos_override: Option<String>,
    build_key: String,
    build: Option<Build>,
    names: HashMap<String, (String, String)>,
}

pub fn spawn(shared: Shared, ctx: egui::Context, rx: Receiver<Cmd>) {
    std::thread::spawn(move || {
        let Ok(store) = Store::new() else { return };
        let mut w = Worker {
            shared,
            ctx,
            store,
            lcu: None,
            gd: None,
            mode: None,
            pos_override: None,
            build_key: String::new(),
            build: None,
            names: HashMap::new(),
        };
        w.state().region = opgg::region(&Config::load().region);
        loop {
            w.tick();
            w.ctx.request_repaint();
            match rx.recv_timeout(POLL) {
                Ok(cmd) => w.handle(cmd),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            // Atender órdenes encadenadas sin esperar al siguiente segundo.
            while let Ok(cmd) = rx.try_recv() {
                w.handle(cmd);
            }
        }
    });
}

/// Lanza en otro hilo una consulta a OP.GG y guarda el resultado en el estado.
fn background<T: Send + 'static>(
    shared: &Shared,
    ctx: &egui::Context,
    job: impl FnOnce() -> Result<T, String> + Send + 'static,
    store: impl FnOnce(&mut State, Load<T>) + Send + 'static,
) {
    let (shared, ctx) = (shared.clone(), ctx.clone());
    std::thread::spawn(move || {
        let r = match job() {
            Ok(v) => Load::Ok(v),
            Err(e) => Load::Err(e),
        };
        store(&mut shared.lock().unwrap(), r);
        ctx.request_repaint();
    });
}

fn profile_view(opgg: &OpGg, name: &str, tag: &str, region: &str) -> Result<ProfileView, String> {
    let (p, m) = std::thread::scope(|s| {
        let m = s.spawn(|| opgg.matches(name, tag, region, HISTORY));
        (opgg.profile(name, tag, region), m.join().unwrap_or_else(|_| Ok(Vec::new())))
    });
    Ok(ProfileView { profile: p?, matches: m.unwrap_or_default(), region: region.to_string() })
}

impl Worker {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.shared.lock().unwrap()
    }

    fn connect(&mut self) {
        if self.lcu.is_some() {
            return;
        }
        let Some((port, pw)) = lcu::read_lockfile() else { return };
        let Ok(l) = Lcu::new(port, &pw) else { return };
        let Ok(gd) = GameData::load(&l) else { return };
        if let Ok(data) = StaticData::load(&Source::Lcu(&l)) {
            self.state().data = Some(Arc::new(data));
        }
        if let Some(r) = l.get("/riotclient/region-locale").ok().and_then(|r| r["region"].as_str().map(String::from)) {
            self.state().region = opgg::region(&r);
        }
        if let Ok(me) = l.get("/lol-summoner/v1/current-summoner") {
            if let (Some(g), Some(t)) = (me["gameName"].as_str(), me["tagLine"].as_str()) {
                self.state().client_riot_id = Some(format!("{g}#{t}"));
            }
        }
        self.gd = Some(gd);
        self.lcu = Some(l);
    }

    fn tick(&mut self) {
        self.connect();
        if self.state().data.is_none() {
            // Cliente cerrado: nombres e iconos desde CommunityDragon (para el buscador).
            if let Ok(d) = StaticData::load(&Source::Cdn(&cdn_agent())) {
                self.state().data = Some(Arc::new(d));
            }
        }
        if std::env::var("BP_UI_CHAMP").is_ok_and(|v| !v.is_empty()) {
            self.preview();
            return;
        }
        let Some(lcu) = self.lcu.as_ref() else {
            let mut s = self.state();
            s.connected = false;
            s.phase.clear();
            return;
        };
        let phase = match lcu.get("/lol-gameflow/v1/gameflow-phase") {
            Ok(p) => p.as_str().unwrap_or("").to_string(),
            Err(_) => {
                // El cliente se ha cerrado.
                self.lcu = None;
                self.gd = None;
                return;
            }
        };
        {
            let mut s = self.state();
            s.connected = true;
            s.phase = phase.clone();
        }
        match phase.as_str() {
            "ChampSelect" => self.champ_select(),
            "GameStart" | "InProgress" | "Reconnect" => self.in_game(),
            _ => {
                // Fuera de selección y de partida: empezar de cero la próxima vez.
                self.mode = None;
                self.pos_override = None;
                self.build_key.clear();
                self.build = None;
                let mut s = self.state();
                s.champ = None;
                s.build = None;
                s.import_msg = None;
                s.players.clear();
            }
        }
    }

    /// Solo para capturas de pantalla (README): muestra la build de un campeón sin estar en la
    /// selección. `BP_UI_CHAMP=id:Alias:posición`, p. ej. `223:TahmKench:support`.
    fn preview(&mut self) {
        let Ok(v) = std::env::var("BP_UI_CHAMP") else { return };
        let mut it = v.splitn(3, ':');
        let (Some(id), Some(alias), Some(pos)) = (it.next(), it.next(), it.next()) else { return };
        let Ok(id) = id.parse::<i64>() else { return };
        self.state().champ = Some(ChampView { id, locked: true, mode: "ranked", pos: pos.to_string() });
        let key = format!("preview|{id}|{pos}");
        if key == self.build_key {
            return;
        }
        self.build_key = key;
        let result = self.store.build(alias, pos, "ranked");
        let support_item =
            result.as_ref().ok().filter(|_| pos == "support").and_then(|b| self.gd.as_ref()?.support_item(b));
        let mut s = self.state();
        s.support_item = support_item;
        s.build = Some(match result {
            Ok(b) => Load::Ok(b),
            Err(e) => Load::Err(e),
        });
    }

    fn champ_select(&mut self) {
        let lcu = self.lcu.as_ref().unwrap();
        let Ok(session) = lcu.get("/lol-champ-select/v1/session") else { return };
        let Some(pick) = import::my_pick(&session) else { return };
        if self.mode.is_none() {
            self.mode = Some(import::detect_mode(lcu).1);
        }

        // Aliados cuyo nombre muestra Riot (en clasificatoria los oculta: no se intenta revelar).
        let mut players = Vec::new();
        for m in session["myTeam"].as_array().into_iter().flatten() {
            let visible = m["nameVisibilityType"].as_str().is_none_or(|v| v == "VISIBLE");
            let puuid = m["puuid"].as_str().unwrap_or("");
            if !visible || puuid.is_empty() {
                continue;
            }
            if let Some((g, t)) = self.name_for(m, puuid) {
                players.push(Player {
                    blue: m["team"].as_i64() != Some(2),
                    champion_id: m["championId"].as_i64().unwrap_or(0),
                    game_name: g,
                    tag_line: t,
                    spells: [m["spell1Id"].as_i64(), m["spell2Id"].as_i64()].into_iter().flatten().collect(),
                    ..Default::default()
                });
            }
        }
        self.set_players(players);

        let Some(Some(mode)) = self.mode else { return };
        let champ_id = if pick.locked > 0 { pick.locked } else { pick.hover };
        if champ_id == 0 {
            return;
        }
        let Some(c) = self.gd.as_ref().and_then(|g| g.champs.get(&champ_id).cloned()) else { return };
        let pos = match &self.pos_override {
            Some(p) => p.clone(),
            None => self.store.position(&c, &pick.assigned, mode),
        };
        self.state().champ = Some(ChampView { id: champ_id, locked: pick.locked > 0, mode, pos: pos.clone() });
        let key = format!("{champ_id}|{pos}|{mode}");
        if key == self.build_key {
            return;
        }
        self.build_key = key;
        self.state().build = Some(Load::Loading);
        self.ctx.request_repaint();
        let result = self.store.build(&c.alias, &pos, mode);
        let support_item =
            result.as_ref().ok().filter(|_| pos == "support").and_then(|b| self.gd.as_ref()?.support_item(b));
        self.build = result.as_ref().ok().cloned();
        let mut s = self.state();
        s.support_item = support_item;
        s.build = Some(match result {
            Ok(b) => Load::Ok(b),
            Err(e) => Load::Err(e),
        });
    }

    /// Riot ID de un jugador: de los campos del propio objeto o, si faltan, por su puuid.
    fn name_for(&mut self, v: &Value, puuid: &str) -> Option<(String, String)> {
        for (g, t) in [("gameName", "tagLine"), ("riotIdGameName", "riotIdTagLine")] {
            if let (Some(g), Some(t)) = (v[g].as_str(), v[t].as_str()) {
                if !g.is_empty() && !t.is_empty() {
                    return Some((g.to_string(), t.to_string()));
                }
            }
        }
        if puuid.is_empty() {
            return None;
        }
        if let Some(n) = self.names.get(puuid) {
            return Some(n.clone());
        }
        let s = self.lcu.as_ref()?.get(&format!("/lol-summoner/v2/summoners/puuid/{puuid}")).ok()?;
        let n = (s["gameName"].as_str()?.to_string(), s["tagLine"].as_str()?.to_string());
        if n.0.is_empty() {
            return None;
        }
        self.names.insert(puuid.to_string(), n.clone());
        Some(n)
    }

    fn in_game(&mut self) {
        // Completo cuando están los 10 con hechizos (la API del juego ya respondió).
        let complete = {
            let s = self.state();
            s.players.len() >= 10 && s.players.iter().all(|p| !p.spells.is_empty())
        };
        if complete {
            return;
        }
        let lcu = self.lcu.as_ref().unwrap();
        let mut players: Vec<Player> = self.state().players.clone();
        if players.len() < 10 {
            // Durante la pantalla de carga: equipos y campeones según el cliente.
            let gf = lcu.get("/lol-gameflow/v1/session").unwrap_or(Value::Null);
            let one: Vec<Value> = gf["gameData"]["teamOne"].as_array().cloned().unwrap_or_default();
            let two: Vec<Value> = gf["gameData"]["teamTwo"].as_array().cloned().unwrap_or_default();
            let mut list = Vec::new();
            for (team, blue) in [(one, true), (two, false)] {
                for p in team {
                    let puuid = p["puuid"].as_str().unwrap_or("").to_string();
                    if let Some((g, t)) = self.name_for(&p, &puuid) {
                        list.push(Player {
                            blue,
                            champion_id: p["championId"].as_i64().unwrap_or(0),
                            game_name: g,
                            tag_line: t,
                            ..Default::default()
                        });
                    }
                }
            }
            if list.len() > players.len() {
                players = list;
            }
        }
        // Tras la carga: la API del juego da equipo, hechizos y runas de todos.
        if let Ok(live) = self.lcu.as_ref().unwrap().live_players() {
            let data = self.state().data.clone();
            let find_id = |map: Option<&HashMap<i64, super::assets::Entry>>, name: &str| {
                map.and_then(|m| m.iter().find(|(_, e)| e.name == name).map(|(id, _)| *id)).unwrap_or(0)
            };
            let mut list = Vec::new();
            for p in live.as_array().into_iter().flatten() {
                let (Some(g), Some(t)) = (p["riotIdGameName"].as_str(), p["riotIdTagLine"].as_str()) else { continue };
                let spells = ["summonerSpellOne", "summonerSpellTwo"]
                    .iter()
                    .map(|k| {
                        find_id(data.as_ref().map(|d| &d.spells), p["summonerSpells"][k]["displayName"].as_str().unwrap_or(""))
                    })
                    .filter(|id| *id > 0)
                    .collect();
                list.push(Player {
                    blue: p["team"] == "ORDER",
                    champion_id: find_id(data.as_ref().map(|d| &d.champs), p["championName"].as_str().unwrap_or("")),
                    game_name: g.to_string(),
                    tag_line: t.to_string(),
                    spells,
                    keystone: p["runes"]["keystone"]["id"].as_i64().unwrap_or(0),
                    sub_style: p["runes"]["secondaryRuneTree"]["id"].as_i64().unwrap_or(0),
                });
            }
            if list.len() >= players.len() {
                players = list;
            }
        }
        if !players.is_empty() {
            self.set_players(players);
        }
    }

    /// Actualiza la lista de jugadores y pide en paralelo los perfiles que falten.
    fn set_players(&mut self, players: Vec<Player>) {
        let region = {
            let mut s = self.state();
            if s.players == players {
                return;
            }
            s.players = players.clone();
            s.region.clone()
        };
        for p in players {
            let id = p.riot_id();
            {
                let mut s = self.state();
                if s.profiles.contains_key(&id) {
                    continue;
                }
                s.profiles.insert(id.clone(), Load::Loading);
            }
            let (opgg, region) = (self.store.opgg.clone(), region.clone());
            background(
                &self.shared,
                &self.ctx,
                move || opgg.profile(&p.game_name, &p.tag_line, &region),
                move |s, r| {
                    s.profiles.insert(id, r);
                },
            );
        }
    }

    fn handle(&mut self, cmd: Cmd) {
        let opgg = self.store.opgg.clone();
        match cmd {
            Cmd::SetPosition(p) => {
                self.pos_override = Some(p);
                self.champ_select();
            }
            Cmd::Import => {
                let msg = self.import(false);
                self.state().import_msg = Some(msg);
            }
            Cmd::ApplySpells => {
                let msg = self.import(true);
                self.state().import_msg = Some(msg);
            }
            Cmd::Search { name, tag, region } => {
                self.state().search = Some(Load::Loading);
                background(
                    &self.shared,
                    &self.ctx,
                    move || profile_view(&opgg, &name, &tag, &region),
                    |s, r| s.search = Some(r),
                );
            }
            Cmd::LoadOwn => {
                let cfg = Config::load();
                let Some((name, tag)) = cfg.own_riot_id.rsplit_once('#').map(|(a, b)| (a.to_string(), b.to_string()))
                else {
                    self.state().own = None;
                    return;
                };
                let region = if cfg.own_region.is_empty() { self.state().region.clone() } else { cfg.own_region };
                self.state().own = Some(Load::Loading);
                background(
                    &self.shared,
                    &self.ctx,
                    move || profile_view(&opgg, &name, &tag, &region),
                    |s, r| s.own = Some(r),
                );
            }
            Cmd::MatchDetail { id, created_at, region } => {
                if matches!(self.state().details.get(&id), Some(Load::Ok(_) | Load::Loading)) {
                    return;
                }
                self.state().details.insert(id.clone(), Load::Loading);
                let game_id = id.clone();
                background(
                    &self.shared,
                    &self.ctx,
                    move || opgg.game_detail(&region, &game_id, &created_at),
                    move |s, r| {
                        s.details.insert(id, r);
                    },
                );
            }
        }
    }

    /// Importación manual desde la ventana (todo o solo hechizos).
    fn import(&mut self, spells_only: bool) -> (bool, String) {
        let (Some(lcu), Some(gd), Some(b)) = (self.lcu.as_ref(), self.gd.as_ref(), self.build.as_ref()) else {
            return (false, t("No hay build cargada").into());
        };
        let Some(c) = self.state().champ.clone() else { return (false, t("No hay campeón").into()) };
        let mut cfg = Config::load();
        if spells_only {
            cfg.import_runes = false;
            cfg.import_items = false;
            cfg.import_spells = true;
        }
        match import::import(lcu, gd, b, c.id, &c.pos, c.mode, &cfg) {
            Ok(()) if spells_only => (true, t("Hechizos actualizados").into()),
            Ok(()) => (true, t("Importado").into()),
            Err(e) => (false, e),
        }
    }
}
