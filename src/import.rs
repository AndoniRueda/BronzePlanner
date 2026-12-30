//! Lógica compartida por el proceso de fondo y la ventana: datos del juego, builds de OP.GG
//! (con caché) e importación de runas, objetos y hechizos al cliente.

use crate::config::Config;
use crate::lcu::Lcu;
use crate::log;
use crate::opgg::{normalize, Build, OpGg};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Prefijo de las páginas de runas y sets de objetos que crea la app (para reconocerlos y reemplazarlos).
pub const PREFIX: &str = "BP ";
/// Objetos por bloque de 4º/5º/6º objeto: principal + 2 alternativas.
const ITEMS_PER_SLOT: usize = 3;
const CACHE_TTL: Duration = Duration::from_secs(6 * 3600);
/// Tras un fallo de OP.GG no se vuelve a pedir lo mismo hasta pasado este tiempo.
const FAIL_TTL: Duration = Duration::from_secs(60);
pub const FLASH: i64 = 4;
pub const POSITIONS: [&str; 5] = ["top", "jungle", "mid", "adc", "support"];

/// (nombre normalizado, posición, % de partidas en esa posición).
type LaneMeta = Vec<(String, String, f64)>;

/// Cliente de OP.GG con caché de builds y de posiciones.
pub struct Store {
    pub opgg: OpGg,
    builds: HashMap<String, (Instant, Build)>,
    /// Builds que fallaron hace poco (con el error), para no repetir la petición en cada evento.
    failed: HashMap<String, (Instant, String)>,
    lane_meta: Option<(Instant, LaneMeta)>,
    lane_meta_failed: Option<Instant>,
}

impl Store {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            opgg: OpGg::new()?,
            builds: HashMap::new(),
            failed: HashMap::new(),
            lane_meta: None,
            lane_meta_failed: None,
        })
    }

    /// `tier`: filtro de rango de `Config::build_tier` ("" = el de OP.GG por defecto).
    pub fn build(&mut self, alias: &str, pos: &str, mode: &str, tier: &str) -> Result<Build, String> {
        let key = format!("{alias}|{pos}|{mode}|{tier}");
        if let Some((t, b)) = self.builds.get(&key) {
            if t.elapsed() < CACHE_TTL {
                return Ok(b.clone());
            }
        }
        if let Some((t, e)) = self.failed.get(&key) {
            if t.elapsed() < FAIL_TTL {
                return Err(e.clone());
            }
        }
        match self.opgg.build(alias, pos, mode, tier) {
            Ok(b) => {
                self.failed.remove(&key);
                self.builds.insert(key, (Instant::now(), b.clone()));
                Ok(b)
            }
            Err(e) => {
                self.failed.insert(key, (Instant::now(), e.clone()));
                Err(e)
            }
        }
    }

    /// Posición más habitual del campeón según OP.GG (para partidas a ciegas).
    pub fn main_position(&mut self, alias: &str, name: &str) -> String {
        let fresh = matches!(&self.lane_meta, Some((t, _)) if t.elapsed() < CACHE_TTL);
        let failed_recently = self.lane_meta_failed.is_some_and(|t| t.elapsed() < FAIL_TTL);
        if !fresh && !failed_recently {
            match self.opgg.lane_meta() {
                Ok(m) => {
                    self.lane_meta = Some((Instant::now(), m));
                    self.lane_meta_failed = None;
                }
                Err(e) => {
                    log!("No se pudo obtener la meta de posiciones: {e}");
                    self.lane_meta_failed = Some(Instant::now());
                }
            }
        }
        let keys = [normalize(alias), normalize(english_name(alias)), normalize(name)];
        self.lane_meta
            .as_ref()
            .and_then(|(_, m)| {
                m.iter()
                    .filter(|(n, _, _)| keys.contains(n))
                    .max_by(|a, b| a.2.total_cmp(&b.2))
                    .map(|(_, lane, _)| lane.clone())
            })
            .unwrap_or_else(|| "mid".into())
    }

    /// Posición OP.GG a partir de la asignada en la selección de campeón.
    pub fn position(&mut self, champ: &Champ, assigned: &str, mode: &str) -> String {
        if mode != "ranked" {
            // En ARAM/URF la posición es irrelevante, pero OP.GG la exige.
            return "mid".into();
        }
        match assigned {
            "top" => "top".into(),
            "jungle" => "jungle".into(),
            "middle" => "mid".into(),
            "bottom" => "adc".into(),
            "utility" => "support".into(),
            _ => self.main_position(&champ.alias, &champ.name),
        }
    }
}

/// Nombre inglés (el que usa OP.GG en sus listas) a partir del alias interno del campeón. El
/// nombre del cliente viene en su idioma; el alias coincide con el inglés salvo en estos casos.
pub fn english_name(alias: &str) -> &str {
    match alias {
        "MonkeyKing" => "Wukong",
        "Nunu" => "Nunu & Willump",
        "Renata" => "Renata Glasc",
        _ => alias,
    }
}

#[derive(Debug, Clone)]
pub struct Champ {
    pub alias: String,
    pub name: String,
}

/// Datos del cliente que no cambian durante la sesión.
pub struct GameData {
    pub summoner_id: i64,
    pub champs: HashMap<i64, Champ>,
    /// Mejoras finales del objeto de support (Trineo del solsticio, Tonada sanguina...).
    pub support_items: HashSet<i64>,
}

impl GameData {
    pub fn load(lcu: &Lcu) -> Result<Self, String> {
        let summoner = lcu.get("/lol-summoner/v1/current-summoner")?;
        let summoner_id = summoner["summonerId"].as_i64().ok_or("el cliente no devolvió el invocador")?;
        let champs = lcu
            .get("/lol-game-data/assets/v1/champion-summary.json")?
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| {
                Some((
                    c["id"].as_i64().filter(|id| *id > 0)?,
                    Champ { alias: c["alias"].as_str()?.to_string(), name: c["name"].as_str()?.to_string() },
                ))
            })
            .collect();
        // Se construyen desde otro objeto y exigen completar la misión de support.
        let support_items = lcu
            .get("/lol-game-data/assets/v1/items.json")?
            .as_array()
            .into_iter()
            .flatten()
            .filter(|i| {
                i["requiredBuffCurrencyName"].as_str().is_some_and(|b| b.contains("Quest_Completion"))
                    && i["from"].as_array().is_some_and(|f| !f.is_empty())
                    && i["categories"].as_array().is_some_and(|c| c.iter().any(|x| x == "GoldPer"))
            })
            .filter_map(|i| i["id"].as_i64())
            .collect();
        Ok(Self { summoner_id, champs, support_items })
    }

    pub fn support_item(&self, b: &Build) -> Option<i64> {
        b.last.iter().copied().find(|i| self.support_items.contains(i))
    }
}

/// Modo de juego de la sala actual: (nombre del cliente, modo OP.GG o None si no hay datos).
pub fn detect_mode(lcu: &Lcu) -> (String, Option<&'static str>) {
    // Sin respuesta no se sabe el modo: no importar nada antes que una build de otro modo.
    let Ok(gf) = lcu.get("/lol-gameflow/v1/session") else { return ("?".into(), None) };
    let game_mode = gf["gameData"]["queue"]["gameMode"].as_str().unwrap_or("CLASSIC").to_string();
    let mode = match game_mode.as_str() {
        "CLASSIC" => Some("ranked"),
        "ARAM" => Some("aram"),
        "URF" | "ARURF" | "PICKURF" => Some("urf"),
        "NEXUSBLITZ" => Some("nexus_blitz"),
        // Otros modos (herramienta de práctica, personalizadas...): según el mapa.
        _ => match gf["gameData"]["queue"]["mapId"].as_i64().or(gf["map"]["id"].as_i64()) {
            Some(11) => Some("ranked"),
            Some(12) => Some("aram"),
            _ => None,
        },
    };
    (game_mode, mode)
}

/// Mi estado en la selección de campeón.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MyPick {
    /// Campeón bloqueado (0 si aún no).
    pub locked: i64,
    /// Campeón en hover (0 si ninguno).
    pub hover: i64,
    /// Posición asignada por el cliente (top, jungle, middle, bottom, utility o vacío).
    pub assigned: String,
}

pub fn my_pick(session: &Value) -> Option<MyPick> {
    let me = session["localPlayerCellId"].as_i64()?;
    let member = session["myTeam"].as_array()?.iter().find(|m| m["cellId"] == me)?;
    // Acción de pick propia: si no está completada, el campeón solo está en hover.
    let pick = session["actions"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|turn| turn.as_array().into_iter().flatten())
        .find(|a| a["actorCellId"] == me && a["type"] == "pick");
    let (locked, hover) = match pick {
        // Tras un intercambio de campeón, myTeam tiene el nuevo y la acción conserva el original.
        Some(a) if a["completed"].as_bool() == Some(true) => {
            let swapped = member["championId"].as_i64().filter(|id| *id > 0);
            (swapped.or(a["championId"].as_i64()).unwrap_or(0), 0)
        }
        Some(a) => (0, a["championId"].as_i64().unwrap_or(0)),
        None => (member["championId"].as_i64().unwrap_or(0), 0),
    };
    let hover = if hover > 0 { hover } else { member["championPickIntent"].as_i64().unwrap_or(0) };
    Some(MyPick { locked, hover, assigned: member["assignedPosition"].as_str().unwrap_or("").to_string() })
}

/// Partes de una importación.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Parts {
    pub runes: bool,
    pub items: bool,
    pub spells: bool,
}

impl Parts {
    pub fn from_cfg(cfg: &Config) -> Self {
        Self { runes: cfg.import_runes, items: cfg.import_items, spells: cfg.import_spells }
    }

    /// Las de `self` que no estén en `done`.
    pub fn minus(self, done: Parts) -> Parts {
        Parts { runes: self.runes && !done.runes, items: self.items && !done.items, spells: self.spells && !done.spells }
    }

    pub fn union(self, o: Parts) -> Parts {
        Parts { runes: self.runes || o.runes, items: self.items || o.items, spells: self.spells || o.spells }
    }
}

/// Importa al cliente lo que esté activado en la configuración.
pub fn import(
    lcu: &Lcu,
    gd: &GameData,
    b: &Build,
    champ_id: i64,
    pos: &str,
    mode: &str,
    cfg: &Config,
) -> Result<(), String> {
    let (_, errors) = import_parts(lcu, gd, b, champ_id, pos, mode, cfg.flash_on_f, Parts::from_cfg(cfg));
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

/// Importa solo las partes pedidas. Devuelve las que se aplicaron y los errores de las demás,
/// para poder reintentar solo lo que falló sin pisar lo que el usuario cambie mientras tanto.
#[allow(clippy::too_many_arguments)]
pub fn import_parts(
    lcu: &Lcu,
    gd: &GameData,
    b: &Build,
    champ_id: i64,
    pos: &str,
    mode: &str,
    flash_on_f: bool,
    want: Parts,
) -> (Parts, Vec<String>) {
    let name = gd.champs.get(&champ_id).map(|c| c.name.as_str()).unwrap_or("?");
    let title = if mode == "ranked" { format!("{PREFIX}{name} {pos}") } else { format!("{PREFIX}{name} {mode}") };
    let mut done = Parts::default();
    let mut errors = Vec::new();
    if want.runes {
        match apply_runes(lcu, b, &title) {
            Ok(()) => done.runes = true,
            Err(e) => errors.push(crate::i18n::tf("runas: {}", &[&e])),
        }
    }
    if want.items {
        let support = if pos == "support" { gd.support_item(b) } else { None };
        match apply_items(lcu, gd.summoner_id, b, &title, champ_id, mode, support) {
            Ok(()) => done.items = true,
            Err(e) => errors.push(crate::i18n::tf("objetos: {}", &[&e])),
        }
    }
    if want.spells {
        match apply_spells(lcu, &b.spells, flash_on_f) {
            Ok(()) => done.spells = true,
            Err(e) => errors.push(crate::i18n::tf("hechizos: {}", &[&e])),
        }
    }
    (done, errors)
}

fn apply_runes(lcu: &Lcu, b: &Build, title: &str) -> Result<(), String> {
    let pages = lcu.get("/lol-perks/v1/pages")?;
    let pages = pages.as_array().cloned().unwrap_or_default();
    for p in &pages {
        if p["name"].as_str().is_some_and(|n| n.starts_with(PREFIX)) && p["isDeletable"] != false {
            if let Some(id) = p["id"].as_i64() {
                lcu.request("DELETE", &format!("/lol-perks/v1/pages/{id}"), None)?;
            }
        }
    }
    let body = json!({
        "name": title.chars().take(25).collect::<String>(),
        "primaryStyleId": b.primary_style,
        "subStyleId": b.sub_style,
        "selectedPerkIds": b.perks,
        "current": true,
    });
    match lcu.request("POST", "/lol-perks/v1/pages", Some(&body)) {
        Ok(_) => Ok(()),
        Err(first) => {
            // Solo si de verdad no quedan huecos se reemplaza la página seleccionada (como U.GG o
            // Porofessor). Con cualquier otro error (p. ej. una runa que ya no existe) no se toca nada.
            let editable = pages
                .iter()
                .filter(|p| p["isDeletable"] == true && !p["name"].as_str().is_some_and(|n| n.starts_with(PREFIX)))
                .count() as i64;
            let owned = lcu.get("/lol-perks/v1/inventory").ok().and_then(|i| i["ownedPageCount"].as_i64());
            if owned.is_none_or(|owned| editable < owned) {
                return Err(first);
            }
            let current = pages.iter().find(|p| {
                p["current"] == true
                    && p["isDeletable"] == true
                    && !p["name"].as_str().is_some_and(|n| n.starts_with(PREFIX))
            });
            let Some(p) = current else { return Err(first) };
            let id = p["id"].as_i64().unwrap_or(0);
            log!("Sin huecos para runas; reemplazando la página seleccionada \"{}\"", p["name"].as_str().unwrap_or(""));
            lcu.request("DELETE", &format!("/lol-perks/v1/pages/{id}"), None)?;
            lcu.request("POST", "/lol-perks/v1/pages", Some(&body)).map(|_| ())
        }
    }
}

fn apply_items(
    lcu: &Lcu,
    summoner_id: i64,
    b: &Build,
    title: &str,
    champ_id: i64,
    mode: &str,
    support_item: Option<i64>,
) -> Result<(), String> {
    let path = format!("/lol-item-sets/v1/item-sets/{summoner_id}/sets");
    let mut sets = lcu.get(&path)?;
    // Se reescribe el documento entero: con una respuesta inesperada se perderían los sets del usuario.
    if !sets.is_object() {
        return Err("respuesta inesperada del cliente al leer los sets de objetos".into());
    }
    let mut list: Vec<Value> = sets["itemSets"].as_array().cloned().unwrap_or_default();
    // Solo se conserva un set propio: el del campeón actual. Los del usuario no se tocan.
    list.retain(|s| !s["title"].as_str().is_some_and(|t| t.starts_with(PREFIX)));

    let blocks: Vec<Value> = item_blocks(b, support_item)
        .iter()
        .filter(|(_, ids)| !ids.is_empty())
        .map(|(name, ids)| block(name, ids))
        .collect();

    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    list.push(json!({
        "title": title,
        "type": "custom",
        "map": "any",
        "mode": "any",
        "sortrank": 0,
        "startedFrom": "blank",
        "uid": format!("{:08x}-b0b0-4000-8000-{:012x}", champ_id, now & 0xffff_ffff_ffff),
        "associatedChampions": [champ_id],
        "associatedMaps": [match mode {
            "aram" => 12,
            "nexus_blitz" => 21,
            _ => 11,
        }],
        "preferredItemSlots": [],
        "blocks": blocks,
    }));
    sets["itemSets"] = Value::Array(list);
    sets["timestamp"] = json!(now as u64);
    if sets.get("accountId").is_none() {
        sets["accountId"] = json!(summoner_id);
    }
    lcu.request("PUT", &path, Some(&sets)).map(|_| ())
}

/// Hechizos en orden (D, F) con Destello en la tecla elegida.
pub fn spell_order(spells: &[i64], flash_on_f: bool) -> Option<(i64, i64)> {
    let (a, b) = (*spells.first()?, *spells.get(1)?);
    Some(match (a == FLASH, b == FLASH, flash_on_f) {
        (true, _, true) | (_, true, false) => (b, a),
        _ => (a, b),
    })
}

fn apply_spells(lcu: &Lcu, spells: &[i64], flash_on_f: bool) -> Result<(), String> {
    let Some((d, f)) = spell_order(spells, flash_on_f) else { return Ok(()) };
    let body = json!({ "spell1Id": d, "spell2Id": f });
    lcu.request("PATCH", "/lol-champ-select/v1/session/my-selection", Some(&body)).map(|_| ())
}

/// Estructura del set (como U.GG): iniciales, núcleo de 3 en orden de compra y, para cada
/// hueco siguiente, la opción principal más hasta 2 alternativas.
///
/// Inventario: support = objeto de support + botas + 4 legendarios; resto = botas + 5 legendarios.
pub fn item_blocks(b: &Build, support_item: Option<i64>) -> Vec<(String, Vec<i64>)> {
    let boots = b.boots.first().copied();
    let core = |i: usize| b.core.get(i).copied();
    // Núcleo y legendario con el que empieza el 4º objeto.
    let (core_block, first_after_core): (Vec<Option<i64>>, usize) = if support_item.is_some() {
        (vec![support_item, core(0), boots], 2)
    } else {
        (vec![core(0), boots, core(1)], 3)
    };
    let core_block: Vec<i64> = core_block.into_iter().flatten().collect();

    // Huecos 4º-6º: legendario nº k. Si k <= 3 la opción principal sale del núcleo de OP.GG y las
    // alternativas de la lista de 4º legendario; si k >= 4, todo sale de la lista de ese número.
    let slots: Vec<(Option<i64>, &[i64])> = (first_after_core..first_after_core + 3)
        .map(|k| match k {
            1..=3 => (core(k - 1), b.fourth.as_slice()),
            4 => (None, b.fourth.as_slice()),
            5 => (None, b.fifth.as_slice()),
            _ => (None, b.sixth.as_slice()),
        })
        .collect();
    // Build principal: núcleo + opción principal de cada hueco. No se ofrece como alternativa.
    let mut main: Vec<i64> = core_block.clone();
    main.extend(slots.iter().filter_map(|(p, _)| *p));

    let mut out = vec![(skill_hint(&b.skill_order), b.starters.clone()), (crate::i18n::t("Núcleo").to_string(), core_block)];
    for (n, (primary, pool)) in slots.iter().enumerate() {
        // Opciones más populares para ese hueco, como en U.GG: una alternativa puede repetirse
        // entre huecos si no hay nada mejor.
        let mut ids: Vec<i64> = primary.iter().copied().collect();
        for id in pool.iter() {
            if ids.len() >= ITEMS_PER_SLOT {
                break;
            }
            if !main.contains(id) && !ids.contains(id) {
                ids.push(*id);
            }
        }
        out.push((crate::i18n::tf("{}º objeto", &[&(n + 4)]), ids));
    }
    out
}

/// Bloque de la tienda; los IDs repetidos se agrupan como cantidad (p. ej. 2 pociones).
fn block(name: &str, ids: &[i64]) -> Value {
    let mut items: Vec<(i64, u32)> = Vec::new();
    for id in ids {
        match items.iter_mut().find(|(i, _)| i == id) {
            Some((_, n)) => *n += 1,
            None => items.push((*id, 1)),
        }
    }
    json!({
        "type": name,
        "hideIfSummonerSpell": "",
        "showIfSummonerSpell": "",
        "items": items.iter().map(|(id, n)| json!({ "id": id.to_string(), "count": n })).collect::<Vec<_>>(),
    })
}

/// Prioridad de subida: la habilidad que antes llega a su último punto se maximiza primero.
pub fn skill_priority(order: &[String]) -> Vec<&'static str> {
    let mut prio: Vec<(&'static str, usize)> = ["Q", "W", "E"]
        .into_iter()
        .map(|k| (k, order.iter().rposition(|s| s == k).unwrap_or(usize::MAX)))
        .collect();
    prio.sort_by_key(|(_, i)| *i);
    prio.into_iter().map(|(k, _)| k).collect()
}

/// Título del bloque de iniciales: "Max Q>E>W · Inicio E-Q-W" (corto para que no se corte en la tienda).
fn skill_hint(order: &[String]) -> String {
    if order.is_empty() {
        return crate::i18n::t("Iniciales").into();
    }
    let max = skill_priority(order).join(">");
    let start = order.iter().take(3).map(String::as_str).collect::<Vec<_>>().join("-");
    crate::i18n::tf("Max {} · Inicio {}", &[&max, &start])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skill_hint_works() {
        crate::i18n::set("es");
        let o: Vec<String> = "E Q W Q Q R Q E Q E R E E W W".split(' ').map(String::from).collect();
        assert_eq!(skill_hint(&o), "Max Q>E>W · Inicio E-Q-W");
    }

    fn session(actions: Value, member_champ: i64, intent: i64) -> Value {
        json!({
            "localPlayerCellId": 2,
            "myTeam": [
                {"cellId": 1, "championId": 99, "assignedPosition": "top"},
                {"cellId": 2, "championId": member_champ, "championPickIntent": intent, "assignedPosition": "jungle"}
            ],
            "actions": actions
        })
    }

    #[test]
    fn pick_hover_locked_and_swap() {
        // Hover: acción sin completar.
        let s = session(json!([[{"actorCellId": 2, "type": "pick", "championId": 103, "completed": false}]]), 0, 0);
        let p = my_pick(&s).unwrap();
        assert_eq!((p.locked, p.hover, p.assigned.as_str()), (0, 103, "jungle"));
        // Bloqueado.
        let s = session(json!([[{"actorCellId": 2, "type": "pick", "championId": 103, "completed": true}]]), 103, 0);
        assert_eq!(my_pick(&s).unwrap().locked, 103);
        // Intercambio: la acción conserva Ahri (103) y myTeam tiene Lee Sin (64).
        let s = session(json!([[{"actorCellId": 2, "type": "pick", "championId": 103, "completed": true}]]), 64, 0);
        assert_eq!(my_pick(&s).unwrap().locked, 64);
        // Sin acciones (ARAM): el campeón asignado.
        let s = session(json!([]), 22, 0);
        assert_eq!(my_pick(&s).unwrap().locked, 22);
        // Intención de pick sin hover.
        let s = session(json!([[{"actorCellId": 2, "type": "pick", "championId": 0, "completed": false}]]), 0, 157);
        assert_eq!(my_pick(&s).unwrap().hover, 157);
        // Sin mi celda: nada.
        assert!(my_pick(&json!({"localPlayerCellId": 7, "myTeam": []})).is_none());
    }

    #[test]
    fn parts_arithmetic() {
        let all = Parts { runes: true, items: true, spells: true };
        let done = Parts { runes: true, items: false, spells: true };
        assert_eq!(all.minus(done), Parts { runes: false, items: true, spells: false });
        assert_eq!(all.minus(all), Parts::default());
        assert_eq!(done.union(Parts { items: true, ..Default::default() }), all);
    }

    #[test]
    fn spells_flash_position() {
        assert_eq!(spell_order(&[4, 14], false), Some((4, 14)));
        assert_eq!(spell_order(&[4, 14], true), Some((14, 4)));
        assert_eq!(spell_order(&[14, 4], false), Some((4, 14)));
        assert_eq!(spell_order(&[14, 4], true), Some((14, 4)));
        assert_eq!(spell_order(&[11, 14], true), Some((11, 14)));
        assert_eq!(spell_order(&[4], true), None);
    }

    fn tahm() -> Build {
        // Datos reales de OP.GG para Tahm Kench support (rango por defecto + platino+).
        Build {
            starters: vec![2003, 2003],
            boots: vec![3047],
            core: vec![3084, 3075, 3065],
            fourth: vec![2502, 3075, 3065],
            fifth: vec![3110, 3742, 2502, 3143, 3083],
            sixth: vec![2525, 4401, 2501, 2504],
            last: vec![3084, 3876, 3869],
            ..Default::default()
        }
    }

    #[test]
    fn support_blocks() {
        let blocks = item_blocks(&tahm(), Some(3876));
        let ids: Vec<&Vec<i64>> = blocks.iter().map(|(_, i)| i).collect();
        assert_eq!(ids[1], &vec![3876, 3084, 3047]); // support, 1er legendario, botas
        assert_eq!(ids[2], &vec![3075, 2502]); // 4º: Espinas + alternativa
        assert_eq!(ids[3], &vec![3065, 2502]); // 5º: Semblante + la misma alternativa (no hay otra mejor)
        assert_eq!(ids[4], &vec![2502]); // 6º = 4º legendario de OP.GG sin la build principal
        assert_eq!(blocks.len(), 5);
    }

    #[test]
    fn non_support_blocks() {
        let blocks = item_blocks(&tahm(), None);
        let ids: Vec<&Vec<i64>> = blocks.iter().map(|(_, i)| i).collect();
        assert_eq!(ids[1], &vec![3084, 3047, 3075]); // legendario, botas, legendario
        assert_eq!(ids[2], &vec![3065, 2502]); // 4º: 3er legendario + opciones
        assert_eq!(ids[3], &vec![2502]); // 5º: lista de 4º legendario sin la build principal
        assert_eq!(ids[4], &vec![3110, 3742, 2502]); // 6º: lista de 5º legendario
    }

    #[test]
    fn block_groups_counts() {
        let b = block("x", &[1056, 2003, 2003]);
        assert_eq!(b["items"][1]["count"], 2);
        assert_eq!(b["items"][1]["id"], "2003");
    }

    /// Muestra los bloques reales de OP.GG: `cargo test live_blocks -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_blocks() {
        let o = OpGg::new().unwrap();
        for (c, p, sup) in [("TahmKench", "support", Some(3876)), ("MonkeyKing", "top", None)] {
            let b = o.build(c, p, "ranked", "").unwrap();
            println!("{c} {p}: hechizos {:?}", b.spells);
            for (name, ids) in item_blocks(&b, sup) {
                println!("  {name}: {ids:?}");
            }
        }
    }
}
