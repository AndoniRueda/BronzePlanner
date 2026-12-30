//! Hilo de datos de la ventana: consulta el cliente (1 vez por segundo mientras la ventana está
//! abierta), pide builds y perfiles a OP.GG y ejecuta las órdenes de la interfaz.

use super::assets::{cdn_agent, Source, StaticData};
use crate::config::Config;
use crate::i18n::t;
use crate::import::{self, GameData, Store};
use crate::lcu::{self, Lcu};
use super::logic::{self, Eog};
use crate::opgg::{self, Build, GameDetail, Match, Matchup, MetaChamp, OpGg, Profile};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_secs(1);
const HISTORY: u32 = 10;
/// Espera entre intentos de descargar los datos estáticos de CommunityDragon.
const STATIC_RETRY: Duration = Duration::from_secs(60);
/// Validez de una build de OP.GG en la caché de la ventana.
const BUILD_TTL: Duration = Duration::from_secs(6 * 3600);
/// Validez de la tier list de una posición.
pub const META_TTL: Duration = Duration::from_secs(3600);
/// Tras la partida: buscar el cambio de LP cada 10 s durante 2 min.
const LP_POLL: Duration = Duration::from_secs(10);
pub const LP_WAIT: Duration = Duration::from_secs(120);

/// Tier list de una posición con el id de cada campeón (0 si no se reconoce).
pub type Meta = Arc<Vec<(i64, MetaChamp)>>;

#[derive(Clone, PartialEq)]
pub enum Load<T> {
    Loading,
    Ok(T),
    Err(String),
}

#[derive(Clone, PartialEq)]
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

/// Build contra un rival elegido en la selección, con el campeón que tiene ventaja en la línea
/// ya traducido a id (0 si la línea está igualada o no se reconoce el nombre).
#[derive(Clone)]
pub struct MatchupView {
    pub enemy: i64,
    pub matchup: Load<Matchup>,
    pub advantage: i64,
}

/// Perfil + historial, con la región de OP.GG (necesaria para pedir el detalle de partidas).
#[derive(Clone)]
pub struct ProfileView {
    pub profile: Profile,
    pub matches: Vec<Match>,
    /// Error al pedir el historial (el perfil sí llegó).
    pub matches_error: Option<String>,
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
    /// Campeón|posición|modo de la build mostrada (o pedida): descarta respuestas viejas.
    pub build_key: String,
    builds: HashMap<String, (Instant, Build)>,
    pub support_item: Option<i64>,
    /// Resultado de la última importación manual (ok, mensaje).
    pub import_msg: Option<(bool, String)>,
    /// Jugadores visibles: aliados en selección de campeón (si Riot muestra sus nombres) o los
    /// 10 de la partida.
    pub players: Vec<Player>,
    pub profiles: HashMap<String, Load<Profile>>,
    pub search: Option<Load<ProfileView>>,
    pub own: Option<Load<ProfileView>>,
    /// Número de la última búsqueda / carga del perfil propio: solo vale la respuesta de la última.
    search_seq: u64,
    own_seq: u64,
    /// Detalle de partidas del historial, por id de OP.GG.
    pub details: HashMap<String, Load<Arc<GameDetail>>>,
    /// Campeones elegidos por el equipo rival en la selección (los ids son públicos; los nombres no).
    pub enemy_champs: Vec<i64>,
    /// Build contra un rival: la mostrada, su clave (campeón|posición|rival) y la caché.
    pub matchup: Option<MatchupView>,
    matchup_key: String,
    matchups: HashMap<String, (Instant, Matchup, i64)>,
    /// Posición asignada en la selección (formato de OP.GG) o vacío.
    pub assigned: String,
    /// Maestría propia por campeón (una consulta por selección de campeón).
    pub mastery: Option<Arc<HashMap<i64, (i64, i64)>>>,
    /// Tier list por posición, con la hora de la respuesta.
    pub meta: HashMap<String, (Instant, Load<Meta>)>,
    /// Ids de las últimas partidas de cada jugador de la partida en curso, y grupos de premades.
    recent: HashMap<String, Load<Vec<String>>>,
    pub premades: HashMap<String, usize>,
    /// Resumen de la última partida, cuándo se leyó y el cambio de LP que trajo.
    pub eog: Option<Eog>,
    pub eog_at: Option<Instant>,
    pub eog_lp: Option<crate::lp::Entry>,
}

impl State {
    /// Lo que cambia la ventana tras una consulta al cliente (para repintar solo si hace falta).
    fn fingerprint(&self) -> impl PartialEq {
        let build = match &self.build {
            None => 0,
            Some(Load::Loading) => 1,
            Some(Load::Ok(_)) => 2,
            Some(Load::Err(_)) => 3,
        };
        (
            (self.connected, self.phase.clone()),
            self.players.clone(),
            self.champ.clone(),
            (build, self.build_key.clone()),
            (self.data.is_some(), self.client_riot_id.clone()),
            (self.enemy_champs.clone(), self.assigned.clone(), self.mastery.is_some()),
            (self.eog.is_some(), self.eog_lp.is_some()),
        )
    }
}

pub enum Cmd {
    SetPosition(String),
    Import,
    ApplySpells,
    Search { name: String, tag: String, region: String },
    /// Cargar (o recargar) el perfil propio configurado.
    LoadOwn,
    MatchDetail { id: String, created_at: String, region: String },
    /// Tier list de una posición (top|jungle|mid|adc|support).
    LoadMeta(String),
    /// Build contra un campeón del rival (id) en la posición actual.
    LoadMatchup(i64),
    /// Importar la build contra el rival mostrada.
    ImportMatchup,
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
    names: HashMap<String, (String, String)>,
    /// Fase de la consulta anterior (para detectar el inicio de una selección o partida nueva).
    last_phase: String,
    /// Próximo intento de descargar los datos estáticos de CommunityDragon.
    static_next: Instant,
    /// Intentos de leer la maestría en esta selección (u8::MAX = leída).
    mastery_tries: u8,
    /// Resumen de fin de partida ya leído para esta partida.
    eog_done: bool,
    /// Hora (Unix) de la entrada de LP más reciente al empezar la partida.
    lp_before: Option<u64>,
    lp_polled: Option<Instant>,
    /// Rol de la última selección (para comparar el CS si el cliente no lo da al final).
    game_role: Option<usize>,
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
            names: HashMap::new(),
            last_phase: String::new(),
            static_next: Instant::now(),
            mastery_tries: 0,
            eog_done: false,
            lp_before: None,
            lp_polled: None,
            game_role: None,
        };
        w.state().region = opgg::region(&Config::load().region);
        loop {
            let before = w.state().fingerprint();
            w.tick();
            if w.state().fingerprint() != before {
                w.ctx.request_repaint();
            }
            let mut handled = false;
            match rx.recv_timeout(POLL) {
                Ok(cmd) => {
                    w.handle(cmd);
                    handled = true;
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            // Atender órdenes encadenadas sin esperar al siguiente segundo.
            while let Ok(cmd) = rx.try_recv() {
                w.handle(cmd);
                handled = true;
            }
            if handled {
                w.ctx.request_repaint();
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
        (opgg.profile(name, tag, region), m.join().unwrap_or_else(|_| Err("error interno".into())))
    });
    let (matches, matches_error) = match m {
        Ok(m) => (m, None),
        Err(e) => (Vec::new(), Some(e)),
    };
    Ok(ProfileView { profile: p?, matches, matches_error, region: region.to_string() })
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
        if self.state().data.is_none() && self.static_next <= Instant::now() {
            // Cliente cerrado: nombres e iconos desde CommunityDragon (para el buscador), en otro
            // hilo y como mucho un intento por minuto si no hay conexión.
            self.static_next = Instant::now() + STATIC_RETRY;
            background(
                &self.shared,
                &self.ctx,
                || StaticData::load(&Source::Cdn(&cdn_agent())),
                |s, r| {
                    if let (Load::Ok(d), None) = (r, &s.data) {
                        s.data = Some(Arc::new(d));
                    }
                },
            );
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
                self.reset_champ();
                return;
            }
        };
        let live = |p: &str| matches!(p, "GameStart" | "InProgress" | "Reconnect");
        let last = self.last_phase.clone();
        let new_game = phase != last && live(&phase) && !live(&last);
        {
            let mut s = self.state();
            s.connected = true;
            s.phase = phase.clone();
            if phase != last {
                if phase == "ChampSelect" || (new_game && last != "ChampSelect") {
                    // Selección o partida nueva: fuera los jugadores y perfiles de la anterior.
                    s.players.clear();
                    s.profiles.clear();
                    s.recent.clear();
                    s.premades.clear();
                    s.eog = None;
                    s.eog_at = None;
                    s.eog_lp = None;
                    if phase == "ChampSelect" {
                        s.mastery = None;
                    }
                } else if live(&phase) {
                    // De la selección a la partida: reintentar los perfiles que fallaron.
                    s.profiles.retain(|_, p| !matches!(p, Load::Err(_)));
                }
            }
        }
        if phase != last && phase == "ChampSelect" {
            self.mastery_tries = 0;
            self.game_role = None;
            self.eog_done = false;
        }
        if new_game {
            // Para reconocer después la entrada de LP de esta partida.
            self.lp_before = crate::lp::history().first().map(|e| e.time);
            self.eog_done = false;
        }
        self.last_phase = phase.clone();
        match phase.as_str() {
            "ChampSelect" => self.champ_select(),
            "GameStart" | "InProgress" | "Reconnect" => self.in_game(),
            // Fuera de selección y de partida: empezar de cero la próxima vez. Los jugadores de
            // la última partida siguen visibles hasta la siguiente selección.
            other => {
                self.reset_champ();
                if other == "EndOfGame" {
                    self.end_of_game();
                }
            }
        }
        self.poll_lp();
    }

    /// Resumen de la partida terminada: una sola lectura por partida.
    fn end_of_game(&mut self) {
        if self.eog_done {
            return;
        }
        let Some(lcu) = self.lcu.as_ref() else { return };
        let Some(mut e) = lcu.get("/lol-end-of-game/v1/eog-stats-block").ok().as_ref().and_then(logic::parse_eog) else {
            return;
        };
        self.eog_done = true;
        if e.role.is_none() {
            e.role = self.game_role;
        }
        let mut s = self.state();
        s.eog = Some(e);
        s.eog_at = Some(Instant::now());
        s.eog_lp = None;
    }

    /// Tras la partida, busca en el historial de LP (que apunta el proceso de fondo) la entrada
    /// nueva: como mucho cada 10 s y durante 2 min.
    fn poll_lp(&mut self) {
        let at = {
            let s = self.state();
            match (s.eog_at, &s.eog_lp) {
                (Some(at), None) => at,
                _ => return,
            }
        };
        if at.elapsed() > LP_WAIT {
            if self.lp_polled.take().is_some() {
                // Fin de la espera: quitar el "esperando" de la ventana.
                self.ctx.request_repaint();
            }
            return;
        }
        if self.lp_polled.is_some_and(|t| t.elapsed() < LP_POLL) {
            return;
        }
        self.lp_polled = Some(Instant::now());
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let since = self.lp_before.unwrap_or(now.saturating_sub(at.elapsed().as_secs() + 180));
        if let Some(e) = crate::lp::history().into_iter().find(|e| e.time > since) {
            self.state().eog_lp = Some(e);
            self.ctx.request_repaint();
        }
    }

    fn reset_champ(&mut self) {
        self.mode = None;
        self.pos_override = None;
        let mut s = self.state();
        s.champ = None;
        s.build = None;
        s.build_key.clear();
        s.import_msg = None;
        s.enemy_champs.clear();
        s.assigned.clear();
        s.matchup = None;
        s.matchup_key.clear();
        s.matchups.clear();
    }

    /// Solo para capturas de pantalla (README): muestra la build de un campeón sin estar en la
    /// selección. `BP_UI_CHAMP=id:Alias:posición`, p. ej. `223:TahmKench:support`.
    fn preview(&mut self) {
        let Ok(v) = std::env::var("BP_UI_CHAMP") else { return };
        let mut it = v.splitn(3, ':');
        let (Some(id), Some(alias), Some(pos)) = (it.next(), it.next(), it.next()) else { return };
        let Ok(id) = id.parse::<i64>() else { return };
        self.state().champ = Some(ChampView { id, locked: true, mode: "ranked", pos: pos.to_string() });
        let tier = Config::load().build_tier;
        let key = format!("preview|{id}|{pos}|{tier}");
        if key == self.state().build_key {
            return;
        }
        self.state().build_key = key;
        let result = self.store.build(alias, pos, "ranked", &tier);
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
        let Some(lcu) = self.lcu.as_ref() else { return };
        let Ok(session) = lcu.get("/lol-champ-select/v1/session") else { return };
        let Some(pick) = import::my_pick(&session) else { return };
        if self.mode.is_none() {
            self.mode = Some(import::detect_mode(lcu).1);
        }
        if self.mastery_tries < 3 {
            match lcu.get("/lol-champion-mastery/v1/local-player/champion-mastery") {
                Ok(v) => {
                    self.mastery_tries = u8::MAX;
                    self.state().mastery = Some(Arc::new(logic::parse_mastery(&v)));
                }
                Err(_) => self.mastery_tries += 1,
            }
        }
        // Campeones del rival (visibles en el cliente al elegirlos) y posición asignada.
        let enemies: Vec<i64> = session["theirTeam"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m["championId"].as_i64().filter(|id| *id > 0))
            .collect();
        let assigned = match pick.assigned.as_str() {
            "top" => "top",
            "jungle" => "jungle",
            "middle" => "mid",
            "bottom" => "adc",
            "utility" => "support",
            _ => "",
        };
        {
            let mut s = self.state();
            if s.enemy_champs != enemies {
                s.enemy_champs = enemies;
            }
            if s.assigned != assigned {
                s.assigned = assigned.to_string();
            }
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
        if mode == "ranked" {
            self.game_role = crate::benchmark::role_index(&pos);
        }
        let tier = Config::load().build_tier;
        let key = format!("{champ_id}|{pos}|{mode}|{tier}");
        let support_items = self.gd.as_ref().map(|g| g.support_items.clone()).unwrap_or_default();
        let support_of = move |b: &Build, pos: &str| {
            if pos == "support" {
                b.last.iter().copied().find(|i| support_items.contains(i))
            } else {
                None
            }
        };
        {
            let mut s = self.state();
            if s.champ.as_ref().is_some_and(|old| old.id != champ_id) {
                s.import_msg = None;
            }
            s.champ = Some(ChampView { id: champ_id, locked: pick.locked > 0, mode, pos: pos.clone() });
            // Otro campeón o posición: la build contra el rival mostrada ya no vale.
            if !s.matchup_key.is_empty() && !s.matchup_key.starts_with(&format!("{champ_id}|{pos}|")) {
                s.matchup = None;
                s.matchup_key.clear();
            }
            if key == s.build_key {
                return;
            }
            s.build_key = key.clone();
            if let Some((_, b)) = s.builds.get(&key).filter(|(t, _)| t.elapsed() < BUILD_TTL) {
                let b = b.clone();
                s.support_item = support_of(&b, &pos);
                s.build = Some(Load::Ok(b));
                return;
            }
            s.build = Some(Load::Loading);
            s.support_item = None;
        }
        // OP.GG puede tardar: en otro hilo, y solo se guarda si sigue siendo la build pedida.
        let (opgg, alias) = (self.store.opgg.clone(), c.alias.clone());
        background(
            &self.shared,
            &self.ctx,
            move || opgg.build(&alias, &pos, mode, &tier).map(|b| (support_of(&b, &pos), b)),
            move |s, r| {
                if s.build_key != key {
                    return;
                }
                s.build = Some(match r {
                    Load::Ok((support, b)) => {
                        s.builds.insert(key, (Instant::now(), b.clone()));
                        s.support_item = support;
                        Load::Ok(b)
                    }
                    Load::Err(e) => Load::Err(e),
                    Load::Loading => Load::Loading,
                });
            },
        );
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
        self.load_recent();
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
            self.load_recent();
        }
    }

    /// Últimas partidas de cada jugador de la partida en curso (una vez por partida), para
    /// reconocer a los que juegan juntos. Solo en pantalla de carga / partida: ahí Riot muestra
    /// los nombres de los 10.
    fn load_recent(&mut self) {
        let (players, region) = {
            let s = self.state();
            (s.players.clone(), s.region.clone())
        };
        for p in players {
            let id = p.riot_id();
            {
                let mut s = self.state();
                if s.recent.contains_key(&id) {
                    continue;
                }
                s.recent.insert(id.clone(), Load::Loading);
            }
            let (opgg, region) = (self.store.opgg.clone(), region.clone());
            background(
                &self.shared,
                &self.ctx,
                move || opgg.matches(&p.game_name, &p.tag_line, &region, HISTORY).map(|m| m.into_iter().map(|m| m.id).collect()),
                move |s, r| {
                    s.recent.insert(id, r);
                    let list: Vec<(String, bool, Vec<String>)> = s
                        .players
                        .iter()
                        .filter_map(|p| match s.recent.get(&p.riot_id()) {
                            Some(Load::Ok(m)) => Some((p.riot_id(), p.blue, m.clone())),
                            _ => None,
                        })
                        .collect();
                    s.premades = logic::premade_groups(&list);
                },
            );
        }
    }

    /// Actualiza la lista de jugadores y pide en paralelo los perfiles que falten.
    fn set_players(&mut self, players: Vec<Player>) {
        let region = {
            let mut s = self.state();
            if s.players != players {
                s.players = players.clone();
            }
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
                let build = match &self.state().build {
                    Some(Load::Ok(b)) => Some(b.clone()),
                    _ => None,
                };
                let msg = self.import(build, false);
                self.state().import_msg = Some(msg);
            }
            Cmd::ApplySpells => {
                let build = match &self.state().build {
                    Some(Load::Ok(b)) => Some(b.clone()),
                    _ => None,
                };
                let msg = self.import(build, true);
                self.state().import_msg = Some(msg);
            }
            Cmd::LoadMatchup(enemy) => self.load_matchup(enemy),
            Cmd::ImportMatchup => {
                let (build, enemy) = {
                    let s = self.state();
                    // Solo si sigue siendo la del campeón y la posición actuales.
                    let current = s.champ.as_ref().is_some_and(|c| s.matchup_key.starts_with(&format!("{}|{}|", c.id, c.pos)));
                    match &s.matchup {
                        Some(MatchupView { enemy, matchup: Load::Ok(m), .. }) if current => (Some(m.build.clone()), *enemy),
                        _ => (None, 0),
                    }
                };
                let mut msg = self.import(build, false);
                if msg.0 {
                    let name = self.state().data.as_ref().map(|d| d.champ_name(enemy)).unwrap_or_default();
                    msg.1 = crate::i18n::tf("Importado contra {}", &[&name]);
                }
                self.state().import_msg = Some(msg);
            }
            Cmd::Search { name, tag, region } => {
                let seq = {
                    let mut s = self.state();
                    s.search_seq += 1;
                    s.search = Some(Load::Loading);
                    s.search_seq
                };
                background(
                    &self.shared,
                    &self.ctx,
                    move || profile_view(&opgg, &name, &tag, &region),
                    move |s, r| {
                        if s.search_seq == seq {
                            s.search = Some(r);
                        }
                    },
                );
            }
            Cmd::LoadOwn => {
                let cfg = Config::load();
                let Some((name, tag)) = cfg.own_riot_id.rsplit_once('#').map(|(a, b)| (a.to_string(), b.to_string()))
                else {
                    let mut s = self.state();
                    s.own_seq += 1;
                    s.own = None;
                    return;
                };
                let region = if cfg.own_region.is_empty() { self.state().region.clone() } else { cfg.own_region };
                let seq = {
                    let mut s = self.state();
                    s.own_seq += 1;
                    s.own = Some(Load::Loading);
                    s.own_seq
                };
                background(
                    &self.shared,
                    &self.ctx,
                    move || profile_view(&opgg, &name, &tag, &region),
                    move |s, r| {
                        if s.own_seq == seq {
                            s.own = Some(r);
                        }
                    },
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
                    move || opgg.game_detail(&region, &game_id, &created_at).map(Arc::new),
                    move |s, r| {
                        s.details.insert(id, r);
                    },
                );
            }
            Cmd::LoadMeta(pos) => {
                let busy = match self.state().meta.get(&pos) {
                    Some((_, Load::Loading)) => true,
                    Some((at, Load::Ok(_))) => at.elapsed() < META_TTL,
                    Some((at, Load::Err(_))) => at.elapsed() < Duration::from_secs(60),
                    None => false,
                };
                if busy {
                    return;
                }
                self.state().meta.insert(pos.clone(), (Instant::now(), Load::Loading));
                let p = pos.clone();
                background(
                    &self.shared,
                    &self.ctx,
                    move || opgg.tier_list(&p),
                    move |s, r| {
                        // Sin los datos de campeones no se pueden poner iconos: no guardar el
                        // resultado (se vuelve a pedir en unos segundos, cuando ya estén).
                        if s.data.is_none() {
                            s.meta.remove(&pos);
                            return;
                        }
                        let r = match r {
                            Load::Ok(list) => {
                                let lookup = s
                                    .data
                                    .as_ref()
                                    .map(|d| logic::champ_lookup(d.aliases.iter().map(|(id, a)| (*id, a.as_str()))))
                                    .unwrap_or_default();
                                let ids = logic::meta_ids(&list, &lookup);
                                Load::Ok(Arc::new(ids.into_iter().zip(list).collect()))
                            }
                            Load::Err(e) => Load::Err(e),
                            Load::Loading => Load::Loading,
                        };
                        s.meta.insert(pos, (Instant::now(), r));
                    },
                );
            }
        }
    }

    /// Build contra `enemy` para el campeón y la posición actuales: de la caché o de OP.GG, en
    /// otro hilo y solo se muestra si sigue siendo la pedida.
    fn load_matchup(&mut self, enemy: i64) {
        let Some(gd) = self.gd.as_ref() else { return };
        let Some(c) = self.state().champ.clone() else { return };
        let (Some(me), Some(them)) = (gd.champs.get(&c.id), gd.champs.get(&enemy)) else { return };
        let (alias, opponent, pos) = (me.alias.clone(), them.alias.clone(), c.pos.clone());
        let key = format!("{}|{}|{enemy}", c.id, c.pos);
        {
            let mut s = self.state();
            if s.matchup_key == key && matches!(s.matchup, Some(MatchupView { matchup: Load::Loading | Load::Ok(_), .. })) {
                return;
            }
            s.matchup_key = key.clone();
            if let Some((_, m, advantage)) = s.matchups.get(&key).filter(|(t, ..)| t.elapsed() < BUILD_TTL) {
                s.matchup = Some(MatchupView { enemy, matchup: Load::Ok(m.clone()), advantage: *advantage });
                return;
            }
            s.matchup = Some(MatchupView { enemy, matchup: Load::Loading, advantage: 0 });
        }
        let opgg = self.store.opgg.clone();
        background(
            &self.shared,
            &self.ctx,
            move || opgg.matchup(&alias, &opponent, &pos),
            move |s, r| {
                if s.matchup_key != key {
                    return;
                }
                let advantage = match &r {
                    Load::Ok(m) => s
                        .data
                        .as_ref()
                        .and_then(|d| logic::champ_id_by_name(d.aliases.iter().map(|(id, a)| (*id, a.as_str())), &m.lane_advantage))
                        .unwrap_or(0),
                    _ => 0,
                };
                if let Load::Ok(m) = &r {
                    s.matchups.insert(key, (Instant::now(), m.clone(), advantage));
                }
                s.matchup = Some(MatchupView { enemy, matchup: r, advantage });
            },
        );
    }

    /// Importación manual desde la ventana (todo o solo hechizos) de `build`.
    fn import(&mut self, build: Option<Build>, spells_only: bool) -> (bool, String) {
        let (Some(lcu), Some(gd), Some(b)) = (self.lcu.as_ref(), self.gd.as_ref(), build.as_ref()) else {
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
