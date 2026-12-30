//! Overlays sobre el juego (proceso de fondo, Win32 puro):
//!
//! - **Habilidades**: brillo bronce semitransparente (que late) sobre el botón de subir de nivel
//!   del HUD de la habilidad que toca subir cuando hay un punto disponible. Orden de OP.GG del campeón importado al bloquear (`set_plan`).
//! - **CS/min** (siempre en partida): arriba a la derecha, frente al rango de referencia.
//! - **Oro** (solo mientras se mantiene TAB): bajo el KDA de cada jugador en el marcador, su
//!   diferencia de oro (valor de los objetos) frente a su rival de calle, y encima del marcador
//!   la diferencia total entre los dos equipos.
//! - **Siguiente objeto** (Grieta y ARAM): bajo el CS/min, icono del siguiente objeto del núcleo
//!   de la build importada (primer objeto, botas y resto) que aún no se tiene, y "1/3".
//! - **Ctrl+Mayús+O** oculta o muestra todos los overlays hasta la siguiente partida.
//!
//! Datos: API oficial del juego (`127.0.0.1:2999/liveclientdata`). No lee memoria ni se inyecta.
//! Ventanas por capas, siempre encima, transparentes a los clics y que nunca toman el foco: solo se
//! ven con el juego en modo "sin bordes" o ventana.

use crate::benchmark;
use crate::config::Config;
use crate::import::skill_priority;
use crate::opgg::Build;
use serde_json::Value;
use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::ptr::null;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_LBUTTON, VK_SHIFT, VK_TAB};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const KEYS: [&str; 4] = ["Q", "W", "E", "R"];
/// Ciclo base: comprobar TAB (barato, sin red).
const TICK_MS: u32 = 50;
/// Cada cuántos ciclos se consulta la API para el overlay de habilidades (500 ms).
const SKILL_EVERY: u32 = 10;
/// Con TAB pulsado, cada cuántos ciclos se refresca el oro (1 s).
const STATS_EVERY: u32 = 20;
/// Refresco del CS/min.
const CS_EVERY: Duration = Duration::from_secs(2);
const CONFIG_EVERY: Duration = Duration::from_secs(5);
/// Reintento de identificar al jugador en la partida (la API no responde en la pantalla de carga).
const IDENTIFY_RETRY: Duration = Duration::from_secs(3);
/// Reintentos de las consultas al cliente (LCU) en segundo plano: espera inicial y máxima.
const LCU_RETRY: (Duration, Duration) = (Duration::from_secs(2), Duration::from_secs(30));
/// Ciclo del temporizador sin ventana del juego (no hay nada que mostrar).
const IDLE_MS: u32 = 1000;

/// Orden de subida, núcleo de objetos y posición (OP.GG) del último campeón importado.
struct Plan {
    /// Campeón (alias interno, p. ej. "MonkeyKing") al que corresponde el plan.
    champion: String,
    order: Vec<String>,
    position: String,
    /// Núcleo de objetos de la build, en orden de compra, y botas.
    core: Vec<i64>,
    boots: Option<i64>,
}

static PLAN: Mutex<Plan> = Mutex::new(Plan {
    champion: String::new(),
    order: Vec::new(),
    position: String::new(),
    core: Vec::new(),
    boots: None,
});

pub fn set_plan(champion: &str, build: &Build, position: &str) {
    let boots = build.boots.first().copied();
    // Se guarda en disco para que sobreviva a un reinicio de la app en mitad de la partida.
    let json = serde_json::json!({
        "champion": champion,
        "order": build.skill_order,
        "position": position,
        "core": build.core,
        "boots": boots,
    });
    let _ = std::fs::write(crate::log::data_dir().join("plan.json"), json.to_string());
    if let Ok(mut p) = PLAN.lock() {
        p.champion = champion.to_string();
        p.order = build.skill_order.clone();
        p.position = position.to_string();
        p.core = build.core.clone();
        p.boots = boots;
    }
}

/// Datos de la partida que no cambian (se leen una vez por partida).
struct Identity {
    /// Riot ID (o nombre) del jugador.
    me: String,
    /// Campeón (alias interno, p. ej. "MonkeyKing") y nombre visible.
    alias: String,
    name: String,
    /// Posición asignada (sin ella fuera de las colas con roles).
    position: Option<String>,
    /// Lado del jugador ("ORDER" o "CHAOS").
    team: String,
    map: Option<i64>,
    mode: &'static str,
}

/// Clave de un jugador de la lista: Riot ID (los bots lo tienen vacío), nombre o campeón.
fn player_id(p: &Value) -> &str {
    ["riotId", "summonerName", "championName"]
        .iter()
        .find_map(|k| p[*k].as_str().filter(|s| !s.is_empty()))
        .unwrap_or_default()
}

/// Identifica al jugador y la partida. None si la API aún no responde (pantalla de carga).
fn identify(agent: &ureq::Agent, active: &Value) -> Option<Identity> {
    let get = |p: &str| crate::lcu::live_get(agent, p).ok();
    let players = get("/liveclientdata/playerlist")?;
    let stats = get("/liveclientdata/gamestats")?;
    let me_id = ["riotId", "summonerName"].iter().find_map(|k| active[*k].as_str().filter(|s| !s.is_empty()))?;
    let me = players
        .as_array()?
        .iter()
        .find(|p| p["riotId"].as_str() == Some(me_id) || p["summonerName"].as_str() == Some(me_id))?;
    let alias = me["rawChampionName"].as_str().and_then(|r| r.strip_prefix("game_character_displayname_"));
    let mode = match stats["gameMode"].as_str() {
        Some("ARAM") => "aram",
        Some("URF") => "urf",
        _ => "ranked",
    };
    Some(Identity {
        me: me_id.to_string(),
        alias: alias.unwrap_or_default().to_string(),
        name: me["championName"].as_str().unwrap_or_default().to_string(),
        position: me["position"].as_str().filter(|p| !p.is_empty() && *p != "NONE").map(String::from),
        team: me["team"].as_str().unwrap_or_default().to_string(),
        map: stats["mapNumber"].as_i64(),
        mode,
    })
}

/// Si la app arranca con la partida ya empezada (o el plan es de otro campeón), pide a OP.GG el
/// orden de habilidades del campeón que se está jugando. En segundo plano: no bloquea el overlay.
fn ensure_plan(id: &Identity) {
    if id.alias.is_empty() || PLAN.lock().is_ok_and(|p| p.champion.eq_ignore_ascii_case(&id.alias)) {
        return;
    }
    let alias = id.alias.clone();
    let name = id.name.clone();
    let lane = id.position.as_deref().and_then(benchmark::role_index).map(|i| ["top", "jungle", "mid", "adc", "support"][i]);
    let mode = id.mode;
    crate::log!("Partida ya empezada: pidiendo a OP.GG el orden de habilidades de {name}");
    std::thread::spawn(move || {
        let Ok(mut store) = crate::import::Store::new() else { return };
        let pos = match lane {
            Some(l) if mode == "ranked" => l.to_string(),
            _ if mode == "ranked" => store.main_position(&alias, &name),
            _ => "mid".to_string(),
        };
        match store.build(&alias, &pos, mode, &crate::config::Config::load().build_tier) {
            Ok(b) => set_plan(&alias, &b, &pos),
            Err(e) => crate::log!("No se pudo obtener el orden de habilidades: {e}"),
        }
    });
}

/// Recupera el último plan guardado (al arrancar).
fn load_plan() {
    let Some(v) = std::fs::read_to_string(crate::log::data_dir().join("plan.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
    else {
        return;
    };
    if let Ok(mut p) = PLAN.lock() {
        p.champion = v["champion"].as_str().unwrap_or_default().to_string();
        p.order = v["order"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect();
        p.position = v["position"].as_str().unwrap_or_default().to_string();
        p.core = v["core"].as_array().into_iter().flatten().filter_map(Value::as_i64).collect();
        p.boots = v["boots"].as_i64();
    }
}

// ------------------------------------------------------------------- lógica del siguiente objeto

/// Objetos a resaltar, por orden: el primero del núcleo, las botas (menos prioritarias que el
/// primer objeto) y el resto del núcleo. Sin repetidos.
fn item_sequence(core: &[i64], boots: Option<i64>) -> Vec<i64> {
    let mut seq = Vec::new();
    let candidates = core.iter().take(1).copied().chain(boots).chain(core.iter().skip(1).copied());
    for id in candidates.filter(|&id| id > 0) {
        if !seq.contains(&id) {
            seq.push(id);
        }
    }
    seq
}

/// Siguiente objeto de la secuencia que el jugador aún no tiene, con los que ya tiene y el total.
/// Un objeto cuenta si su id está en el inventario (un componente no es el objeto). None si ya
/// los tiene todos o no hay secuencia.
fn next_item(seq: &[i64], inventory: &[i64]) -> Option<(i64, usize, usize)> {
    let owned = seq.iter().filter(|id| inventory.contains(id)).count();
    let next = seq.iter().copied().find(|id| !inventory.contains(id))?;
    Some((next, owned, seq.len()))
}

/// Ids de los objetos del jugador `me` en la lista de jugadores de la API.
fn inventory_of(players: &Value, me: &str) -> Option<Vec<i64>> {
    let p = players
        .as_array()?
        .iter()
        .find(|p| p["riotId"].as_str() == Some(me) || p["summonerName"].as_str() == Some(me))?;
    Some(p["items"].as_array().into_iter().flatten().filter_map(|it| it["itemID"].as_i64()).collect())
}

// ------------------------------------------------------------------------- lógica de habilidades

/// Reglas de subida de habilidades del campeón.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kit {
    Normal,
    /// La R empieza en rango 1 y sube sola; las básicas tienen 6 rangos.
    AutoUlt,
    /// Cuatro básicas de 6 rangos (sin definitiva).
    Udyr,
}

impl Kit {
    pub fn of(alias: &str) -> Kit {
        const AUTO_ULT: [&str; 4] = ["Jayce", "Elise", "Nidalee", "Karma"];
        if AUTO_ULT.iter().any(|a| a.eq_ignore_ascii_case(alias)) {
            Kit::AutoUlt
        } else if alias.eq_ignore_ascii_case("Udyr") {
            Kit::Udyr
        } else {
            Kit::Normal
        }
    }
}

/// ¿Se puede subir la habilidad `k` (0..4 = Q/W/E/R) con este nivel de campeón?
fn levelable(k: usize, level: u32, cur: [u32; 4], kit: Kit) -> bool {
    let basic_max = if kit == Kit::Normal { 5 } else { 6 };
    match (k, kit) {
        (3, Kit::AutoUlt) => false,
        (3, Kit::Normal) => {
            let max_r = match level {
                0..=5 => 0,
                6..=10 => 1,
                11..=15 => 2,
                _ => 3,
            };
            cur[3] < max_r
        }
        // Nivel n de una básica requiere nivel de campeón 2n-1.
        _ => cur[k] < basic_max && cur[k] < level.div_ceil(2),
    }
}

/// Habilidad recomendada (0..4) si hay algún punto sin gastar.
pub fn next_skill(order: &[String], level: u32, cur: [u32; 4], kit: Kit) -> Option<usize> {
    let spent = cur[0] + cur[1] + cur[2] + if kit == Kit::AutoUlt { 0 } else { cur[3] };
    if level <= spent {
        return None;
    }
    let levelable = |k: usize, level: u32, cur: [u32; 4]| levelable(k, level, cur, kit);
    // Recorre el orden de OP.GG: la primera entrada que el jugador aún no ha cubierto y que se
    // puede subir ahora. Así se adapta si el jugador se ha desviado del orden.
    let mut count = [0u32; 4];
    for s in order {
        let Some(k) = KEYS.iter().position(|key| key == s) else { continue };
        count[k] += 1;
        if cur[k] < count[k] && levelable(k, level, cur) {
            return Some(k);
        }
    }
    // Orden agotado o desconocido: la definitiva primero y luego por prioridad de maximizado.
    if levelable(3, level, cur) {
        return Some(3);
    }
    let prio = if order.is_empty() { vec!["Q", "W", "E"] } else { skill_priority(order) };
    prio.iter()
        .filter_map(|p| KEYS.iter().position(|k| k == p))
        .find(|&k| levelable(k, level, cur))
}

fn read_levels(active: &Value) -> Option<(u32, [u32; 4])> {
    let level = active["level"].as_u64()? as u32;
    let mut cur = [0u32; 4];
    for (i, k) in KEYS.iter().enumerate() {
        cur[i] = active["abilities"][k]["abilityLevel"].as_u64().unwrap_or(0) as u32;
    }
    Some((level, cur))
}

// ------------------------------------------------------------------------------ lógica de oro/CS

/// CS/min propio y referencia: (CS/min típico del rango, índice del rango).
#[derive(Clone, Copy, PartialEq)]
struct CsView {
    per_min: f32,
    bench: Option<(f32, usize)>,
    goal: Option<CsGoal>,
}

/// Siguiente hito de CS: minuto, CS que tendría el rango de referencia y si el ritmo actual llega.
#[derive(Clone, Copy, PartialEq, Debug)]
struct CsGoal {
    minute: u32,
    target: u32,
    on_pace: bool,
}

const CS_MILESTONES: [u32; 7] = [10, 15, 20, 25, 30, 35, 40];

/// Primer hito estrictamente posterior a `minutes` y el CS de referencia (`ref_cs` CS/min × hito).
/// None pasado el último hito.
fn cs_goal(minutes: f64, per_min: f32, ref_cs: f32) -> Option<CsGoal> {
    let minute = CS_MILESTONES.into_iter().find(|&m| m as f64 > minutes)?;
    let target = (ref_cs * minute as f32).round().max(0.0) as u32;
    let on_pace = (per_min * minute as f32).round() >= target as f32;
    Some(CsGoal { minute, target, on_pace })
}

/// Diferencia de oro entre equipos desde el lado del jugador: suma de las diferencias por fila del
/// marcador (solo las parejas ya vistas, como las etiquetas; las de diferencia 0 no suman nada).
/// None si no hay ninguna etiqueta. `mine_order`: el jugador está en el lado azul (ORDER).
fn team_diff(b: &Board, mine_order: bool) -> Option<i64> {
    let mut rows = b[0].iter().flatten().peekable();
    rows.peek()?;
    let order_sum: i64 = rows.sum();
    Some(if mine_order { order_sum } else { -order_sum })
}

/// Diferencia de oro de cada fila del marcador (TAB) frente a su rival de calle:
/// `[equipo azul (izquierda), equipo rojo (derecha)][fila]`, en el orden del marcador.
type Board = [[Option<i64>; 5]; 2];
/// Lo que pinta la capa del marcador: etiquetas, diferencia entre equipos, escala y desplazamiento.
type BoardView = (Option<Board>, Option<i64>, f32, (f32, f32));

/// Valor de los objetos de un jugador (lo que muestra el marcador; el oro sin gastar no se ve).
fn item_value(p: &Value, prices: &HashMap<i64, i64>) -> i64 {
    p["items"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|it| {
            let id = it["itemID"].as_i64().unwrap_or(0);
            prices.get(&id).copied().unwrap_or(0) * it["count"].as_i64().unwrap_or(1).max(1)
        })
        .sum()
}

/// Orden de filas del marcador: `order[lado][fila mostrada]` = fila original (orden de la API, que
/// es el del marcador). Cambia cuando el jugador reordena el marcador arrastrando.
type RowOrder = [[usize; 5]; 2];
const DEFAULT_ORDER: RowOrder = [[0, 1, 2, 3, 4]; 2];

/// ¿Se conoce ya algo del jugador? La API solo da los objetos de un rival mientras se le ve
/// (si no, la lista está vacía); `remember_items` conserva los últimos vistos.
fn seen(p: &Value) -> bool {
    // El abalorio (guardián) vale 0 y lo llevan todos: no cuenta.
    p["items"].as_array().is_some_and(|i| i.iter().any(|it| it["price"].as_i64().unwrap_or(1) > 0))
}

/// Sustituye la lista de objetos vacía de un jugador (no visible ahora) por la última conocida y
/// actualiza la memoria con las que sí llegan. Una vez visto un rival, su etiqueta ya no se oculta.
fn remember_items(memory: &mut HashMap<String, Value>, players: &[Value]) -> Vec<Value> {
    players
        .iter()
        .map(|p| {
            let key = format!("{}|{}", p["team"], player_id(p));
            let mut p = p.clone();
            if seen(&p) {
                memory.insert(key, p["items"].clone());
            } else if let Some(items) = memory.get(&key) {
                p["items"] = items.clone();
            }
            p
        })
        .collect()
}

/// Diferencia de oro de cada jugador frente al jugador que tiene a su altura en el otro lado del
/// marcador (misma fila mostrada, sin mirar roles). Lado azul (ORDER) a la izquierda y rojo (CHAOS)
/// a la derecha, en el orden de la API salvo que el jugador haya reordenado (`order`).
/// Mientras uno de los dos no se haya visto, su fila queda sin etiqueta.
fn board(players: &[Value], prices: &HashMap<i64, i64>, order: &RowOrder) -> Board {
    let mut teams: [Vec<&Value>; 2] = [
        players.iter().filter(|p| p["team"] == "ORDER").collect(),
        players.iter().filter(|p| p["team"] != "ORDER").collect(),
    ];
    for (t, team) in teams.iter_mut().enumerate() {
        let base = std::mem::take(team);
        *team = order[t].iter().filter_map(|&i| base.get(i).copied()).collect();
    }
    let mut out: Board = [[None; 5]; 2];
    for t in 0..2 {
        for (row, p) in teams[t].iter().enumerate().take(5) {
            // Siempre contra quien está a su altura en el otro lado del marcador (sea cual sea su rol).
            let rival = teams[1 - t].get(row);
            // Diferencia 0: sin etiqueta (en las dos filas, porque es simétrica).
            out[t][row] = rival
                .filter(|r| seen(p) && seen(r))
                .map(|r| item_value(p, prices) - item_value(r, prices))
                .filter(|d| *d != 0);
        }
    }
    out
}

/// Formato de oro compacto: 850, 1.2k, 12k.
fn kilo(v: i64) -> String {
    let a = v.unsigned_abs();
    if a < 1000 {
        a.to_string()
    } else if a < 10_000 {
        format!("{:.1}k", a as f64 / 1000.0)
    } else {
        format!("{}k", (a as f64 / 1000.0).round())
    }
}

/// Precio total y ruta del icono de cada objeto (del cliente de LoL, que está abierto durante la
/// partida).
fn load_items() -> Option<(HashMap<i64, i64>, HashMap<i64, String>)> {
    let (port, pw) = crate::lcu::read_lockfile()?;
    let lcu = crate::lcu::Lcu::new(port, &pw).ok()?;
    let items = lcu.get("/lol-game-data/assets/v1/items.json").ok()?;
    let list = items.as_array()?;
    let map: HashMap<i64, i64> =
        list.iter().filter_map(|i| Some((i["id"].as_i64()?, i["priceTotal"].as_i64()?))).collect();
    let icons: HashMap<i64, String> = list
        .iter()
        .filter_map(|i| Some((i["id"].as_i64()?, i["iconPath"].as_str().filter(|p| !p.is_empty())?.to_string())))
        .collect();
    (!map.is_empty()).then_some((map, icons))
}

/// Icono de un objeto ya decodificado: BGRA de arriba abajo, con la transparencia ya mezclada
/// sobre el fondo del overlay (se pinta opaco, como el resto de la ventana).
struct Icon {
    w: i32,
    h: i32,
    bgra: Vec<u8>,
}

/// Descarga (del cliente) y decodifica el icono de un objeto. Una vez por objeto y partida.
fn load_icon(path: &str) -> Option<Icon> {
    if !path.starts_with("/lol-game-data/assets/") || path.contains("..") {
        return None;
    }
    let (port, pw) = crate::lcu::read_lockfile()?;
    let lcu = crate::lcu::Lcu::new(port, &pw).ok()?;
    let bytes = lcu.get_bytes(path).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let (w, h) = (img.width() as i32, img.height() as i32);
    if w == 0 || h == 0 || w > 512 || h > 512 {
        return None;
    }
    let mix = |v: u8, bg: u8, a: u8| ((v as u32 * a as u32 + bg as u32 * (255 - a as u32)) / 255) as u8;
    let mut bgra = Vec::with_capacity((w * h * 4) as usize);
    for p in img.pixels() {
        let [r, g, b, a] = p.0;
        bgra.extend_from_slice(&[mix(b, BG.2, a), mix(g, BG.1, a), mix(r, BG.0, a), 0]);
    }
    Some(Icon { w, h, bgra })
}

/// Ficheros de ajustes del juego. `PersistedSettings.json` es el que el juego mantiene al día;
/// `game.cfg` puede quedarse con un valor antiguo.
fn settings_files() -> [PathBuf; 2] {
    let dir = crate::lcu::install_dir().join("Config");
    [dir.join("PersistedSettings.json"), dir.join("game.cfg")]
}

/// Escala del HUD elegida en el juego (Opciones → Interfaz), 0.0–1.0.
/// La resolución no hace falta leerla: se usa el tamaño real de la ventana del juego.
fn hud_scale(files: &[PathBuf; 2]) -> f32 {
    let [persisted, cfg] = files;
    let from_json = std::fs::read_to_string(persisted)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| {
            v["files"].as_array()?.iter().find_map(|f| {
                f["sections"].as_array()?.iter().filter(|s| s["name"] == "HUD").find_map(|s| {
                    s["settings"].as_array()?.iter().find(|x| x["name"] == "GlobalScale")?["value"]
                        .as_str()?
                        .parse()
                        .ok()
                })
            })
        });
    from_json
        .or_else(|| {
            std::fs::read_to_string(cfg).ok().and_then(|s| {
                s.lines().find_map(|l| l.trim().strip_prefix("GlobalScale=")).and_then(|v| v.trim().parse().ok())
            })
        })
        .unwrap_or(1.0)
}

/// Fecha de modificación de los ajustes del juego (para releer la escala del HUD si cambia).
fn settings_mtime(files: &[PathBuf; 2]) -> Option<std::time::SystemTime> {
    files.iter().filter_map(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok()).max()
}

/// ¿La partida en curso es de una cola clasificatoria? Lo dice el cliente (LCU); None si no responde.
fn ranked_game() -> Option<bool> {
    let (port, pw) = crate::lcu::read_lockfile()?;
    let lcu = crate::lcu::Lcu::new(port, &pw).ok()?;
    let gf = lcu.get("/lol-gameflow/v1/session").ok()?;
    Some(is_ranked_queue(&gf["gameData"]["queue"]))
}

fn is_ranked_queue(queue: &Value) -> bool {
    queue["isRanked"].as_bool().unwrap_or(false) || queue["type"].as_str().is_some_and(|t| t.starts_with("RANKED"))
}

/// Rango en solitario de la cuenta conectada al cliente (o el de la temporada anterior).
fn own_tier() -> Option<usize> {
    let (port, pw) = crate::lcu::read_lockfile()?;
    let lcu = crate::lcu::Lcu::new(port, &pw).ok()?;
    let r = lcu.get("/lol-ranked/v1/current-ranked-stats").ok()?;
    let solo = &r["queueMap"]["RANKED_SOLO_5x5"];
    ["tier", "previousSeasonEndTier", "highestPreviousSeasonEndTier"]
        .iter()
        .find_map(|k| solo[k].as_str().and_then(benchmark::tier_index))
}

/// Datos del cliente (LCU) de la partida en curso, que se leen en segundo plano: sus peticiones
/// pueden tardar segundos y no deben congelar los overlays.
#[derive(Default)]
struct LcuData {
    prices: Option<HashMap<i64, i64>>,
    ranked: Option<bool>,
    tier: Option<usize>,
    /// El rango propio solo se pide si la referencia de CS está en automático.
    want_tier: bool,
    /// Objetos cuyo icono hace falta (los del núcleo) e iconos ya decodificados que aún no ha
    /// recogido el hilo de los overlays.
    want_icons: Vec<i64>,
    icons: Vec<(i64, Icon)>,
}

/// Lanza el hilo que rellena `LcuData`, con reintentos espaciados. Termina cuando acaba la
/// partida (se suelta la otra referencia).
fn spawn_lcu_loader() -> Arc<Mutex<LcuData>> {
    let shared = Arc::new(Mutex::new(LcuData::default()));
    let data = Arc::clone(&shared);
    std::thread::spawn(move || {
        let (mut wait, mut next) = (LCU_RETRY.0, Instant::now());
        let (mut have_prices, mut have_ranked) = (false, false);
        // Rutas de los iconos (de items.json) y objetos ya resueltos (con icono o sin ruta).
        let mut icon_paths: HashMap<i64, String> = HashMap::new();
        let mut icons_done: Vec<i64> = Vec::new();
        while Arc::strong_count(&data) > 1 {
            std::thread::sleep(Duration::from_millis(500));
            let (want_tier, want_icons) = data
                .lock()
                .map(|d| (d.want_tier && d.tier.is_none(), d.want_icons.clone()))
                .unwrap_or_default();
            let pending: Vec<i64> = want_icons.into_iter().filter(|id| !icons_done.contains(id)).collect();
            if Instant::now() < next || (have_prices && have_ranked && !want_tier && pending.is_empty()) {
                continue;
            }
            let ranked = if have_ranked { None } else { ranked_game() };
            let items = if have_prices { None } else { load_items() };
            let prices = items.map(|(prices, paths)| {
                icon_paths = paths;
                prices
            });
            let tier = if want_tier { own_tier() } else { None };
            have_ranked |= ranked.is_some();
            have_prices |= prices.is_some();
            let tier_ok = !want_tier || tier.is_some();
            // Iconos del núcleo: hacen falta las rutas de items.json.
            let mut icons = Vec::new();
            let mut icons_ok = true;
            if have_prices {
                for id in pending {
                    match icon_paths.get(&id).map(|p| load_icon(p)) {
                        Some(Some(icon)) => icons.push((id, icon)),
                        Some(None) => {
                            icons_ok = false;
                            continue;
                        }
                        // Sin ruta: no hay icono que pedir.
                        None => {}
                    }
                    icons_done.push(id);
                }
            } else {
                icons_ok = pending.is_empty();
            }
            if let Ok(mut d) = data.lock() {
                d.ranked = d.ranked.or(ranked);
                d.tier = d.tier.or(tier);
                if prices.is_some() {
                    d.prices = prices;
                }
                d.icons.extend(icons);
            }
            if have_prices && have_ranked && tier_ok && icons_ok {
                wait = LCU_RETRY.0;
            } else {
                next = Instant::now() + wait;
                wait = (wait * 2).min(LCU_RETRY.1);
            }
        }
    });
    shared
}

// ------------------------------------------------------------------------------------ ventanas

thread_local! {
    /// Habilidad resaltada, escala (alto del juego / 1080) y tamaño de la ventana.
    static SKILL: Cell<(Option<usize>, f32, (i32, i32))> = const { Cell::new((None, 1.0, (0, 0))) };
    static CS: Cell<(Option<CsView>, f32)> = const { Cell::new((None, 1.0)) };
    /// Etiquetas, diferencia entre equipos (desde el lado del jugador), escala y desplazamiento del
    /// marcador respecto a su posición por defecto (1080 p).
    static BOARD: Cell<BoardView> = const { Cell::new((None, None, 1.0, (0.0, 0.0))) };
    /// Siguiente objeto del núcleo y escala.
    static ITEM: Cell<(Option<ItemView>, f32)> = const { Cell::new((None, 1.0)) };
    /// Iconos de objetos ya decodificados (los del núcleo de la partida en curso).
    static ICONS: std::cell::RefCell<HashMap<i64, Icon>> = std::cell::RefCell::new(HashMap::new());
}

/// Lo que pinta el overlay del siguiente objeto: id, objetos del núcleo que ya se tienen, total
/// y si ya está su icono.
#[derive(Clone, Copy, PartialEq, Debug)]
struct ItemView {
    id: i64,
    owned: usize,
    total: usize,
    icon: bool,
}

/// Estado de la partida en curso (se reinicia cuando desaparece la ventana del juego).
struct GameState {
    /// Datos del cliente que se cargan en segundo plano (`spawn_lcu_loader`).
    lcu: Arc<Mutex<LcuData>>,
    prices: Option<HashMap<i64, i64>>,
    /// Rango de referencia ya resuelto y el ajuste (`cs_target`) con el que se resolvió.
    target: Option<(String, usize)>,
    table: Option<benchmark::Table>,
    /// Jugador y partida (None hasta que responde la API) y último intento.
    ident: Option<Identity>,
    ident_try: Option<Instant>,
    /// Último CS/min calculado y cuándo.
    cs: Option<CsView>,
    cs_at: Option<Instant>,
    /// Ficheros de ajustes del juego (la ruta de instalación se lee una vez por partida).
    settings: [PathBuf; 2],
    /// Escala del HUD y fecha de los ajustes de la que se leyó (se relee si el jugador la cambia).
    hud: f32,
    hud_mtime: Option<std::time::SystemTime>,
    /// Últimos objetos conocidos de cada jugador: la API deja de darlos de un rival cuando no se
    /// le ve, y el marcador sigue mostrando los últimos vistos.
    last_items: HashMap<String, Value>,
    /// Ya se anotó en el log el primer cálculo del marcador de esta partida.
    board_logged: bool,
    /// Ya se comprobó que el plan de habilidades es del campeón que se juega.
    plan_checked: bool,
    /// Orden de filas del marcador, leído de la pantalla (`detect_order`) con los retratos que se
    /// guardaron al abrir el marcador por primera vez (`[lado][jugador]`, orden de la API).
    order: RowOrder,
    templates: Option<[[Feature; 5]; 2]>,
    /// Jugadores (Riot ID) de cada lado en el orden de la API cuando se guardaron los retratos.
    /// La API no garantiza el orden entre llamadas, así que todo se refiere a estos.
    ids: Option<[Vec<String>; 2]>,
    /// Jugadores de cada lado en la última lista recibida de la API.
    last_ids: [Vec<String>; 2],
    /// Desplazamiento del marcador desde el centro (1080 p): se puede arrastrar.
    offset: (f32, f32),
    /// Ciclo en el que volver a leer el orden (tras abrir el marcador o soltar el ratón).
    recheck_at: Option<u32>,
    mouse_was_down: bool,
    /// ¿Es una partida clasificatoria? (None: aún sin saber).
    ranked: Option<bool>,
    /// Objetos del jugador (ids), leídos con el CS (cada `CS_EVERY`).
    inventory: Option<Vec<i64>>,
    /// Objetos del núcleo a resaltar (`item_sequence`), del plan del campeón que se juega.
    item_seq: Vec<i64>,
}

impl GameState {
    fn new() -> GameState {
        let settings = settings_files();
        // Iconos de la partida anterior: fuera (RAM mínima).
        ICONS.with(|c| c.borrow_mut().clear());
        GameState {
            lcu: spawn_lcu_loader(),
            prices: None,
            target: None,
            table: None,
            ident: None,
            ident_try: None,
            cs: None,
            cs_at: None,
            hud: hud_scale(&settings),
            hud_mtime: settings_mtime(&settings),
            settings,
            last_items: HashMap::new(),
            board_logged: false,
            plan_checked: false,
            order: DEFAULT_ORDER,
            templates: None,
            ids: None,
            last_ids: Default::default(),
            offset: (0.0, 0.0),
            recheck_at: None,
            mouse_was_down: false,
            ranked: None,
            inventory: None,
            item_seq: Vec::new(),
        }
    }

    /// Recoge lo que haya cargado el hilo del cliente. Devuelve el rango propio si se conoce.
    /// Pide los iconos de `item_seq`.
    fn sync_lcu(&mut self, want_tier: bool) -> Option<usize> {
        let Ok(mut d) = self.lcu.lock() else { return None };
        d.want_tier = want_tier;
        if d.want_icons != self.item_seq {
            d.want_icons = self.item_seq.clone();
        }
        if !d.icons.is_empty() {
            let icons = std::mem::take(&mut d.icons);
            ICONS.with(|c| c.borrow_mut().extend(icons));
        }
        if self.prices.is_none() {
            self.prices = d.prices.take();
        }
        if self.ranked.is_none() && d.ranked == Some(true) {
            crate::log!("Partida clasificatoria (la diferencia de oro solo se muestra si se activa en Ajustes)");
        }
        self.ranked = d.ranked;
        d.tier
    }

    fn map(&self) -> Option<i64> {
        self.ident.as_ref().and_then(|i| i.map)
    }
}

struct Ticker {
    agent: ureq::Agent,
    cfg: Config,
    config_at: Instant,
    demo: bool,
    n: u32,
    tab_was_down: bool,
    game: Option<GameState>,
    skill_hwnd: HWND,
    cs_hwnd: HWND,
    board_hwnd: HWND,
    item_hwnd: HWND,
    /// Última vez que el juego tenía el foco.
    focused_at: Instant,
    started: Instant,
    /// Temporizador lento (sin ventana del juego).
    idle: bool,
    /// Overlays ocultos con Ctrl+Mayús+O (hasta la siguiente partida) y estado anterior de la tecla.
    hidden: bool,
    hotkey_was_down: bool,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

const CS_W: i32 = 250;
const CS_H: i32 = 30;
/// Alto extra de la línea del objetivo de CS.
const CS_GOAL_H: i32 = 18;
/// Overlay del siguiente objeto (1080 p): ancho, alto y lado del icono.
const ITEM_W: i32 = 84;
const ITEM_H: i32 = 40;
const ITEM_ICON: i32 = 32;
/// Color clave (transparente) de la capa del marcador.
const KEY: u32 = 0x00FF_00FF;

/// Posición de las etiquetas de oro en el marcador (TAB), medida sobre una captura a 2560×1440 y
/// expresada en píxeles de 1080 p relativos al centro del juego. El marcador escala con el alto
/// de la ventana y no depende de la escala del HUD.
/// x del centro de la columna KDA de cada lado (izquierda = azul, derecha = rojo).
const BOARD_KDA_X: [f32; 2] = [-300.75, 239.25];
/// y del centro del KDA de la primera fila y alto de fila (iguales en los dos lados).
const BOARD_ROW0_Y: f32 = -191.6;
const BOARD_ROW_H: f32 = 75.75;
/// Retratos del marcador: centro x de cada lado, desplazamiento vertical respecto al centro del
/// KDA y lado del cuadrado que se compara (parte alta del retrato, sin los indicadores de nivel).
const PORTRAIT_X: [f32; 2] = [-444.75, 93.4];
const PORTRAIT_DY: f32 = -10.0;
const PORTRAIT_SAMPLE: f32 = 22.0;
/// Distancia por debajo de la cual dos retratos se consideran el mismo, y ajuste medio por encima
/// del cual se considera que el marcador no está donde se busca.
const PORTRAIT_SAME: f32 = 0.6;
/// Centro del círculo del retrato respecto al centro del KDA de su fila (1080 p).
const PORTRAIT_CY: f32 = -0.6;
/// Distancia horizontal (1080 p) de cada retrato al abalorio de su fila.
const TRINKET_DX: f32 = 420.0;
/// Luminancia máxima (0–255) del fondo del marcador alrededor de los retratos.
const BOARD_BG_MAX: f32 = 40.0;
/// Contraste mínimo retrato/fondo para dar por visto el marcador.
const BOARD_MIN_CONTRAST: f32 = 25.0;
/// Radio (1080 p) de la búsqueda del marcador alrededor de su última posición conocida.
const BOARD_SEARCH_NEAR: f32 = 60.0;
/// Ciclos (50 ms) de espera antes de leer el marcador tras abrirlo o soltar el ratón.
const RECHECK_DELAY: u32 = 4;
/// Del centro del KDA a la parte superior de la etiqueta (justo debajo del texto del KDA).
const BOARD_BELOW: f32 = 9.0;
const LABEL_W: f32 = 64.0;
const LABEL_H: f32 = 15.0;
/// Centro horizontal del marcador (1080 p, relativo al centro del juego): entre el retrato de la
/// izquierda y el abalorio de la derecha.
const BOARD_CENTER_X: f32 = (PORTRAIT_X[0] + PORTRAIT_X[1] + TRINKET_DX) / 2.0;
/// Etiqueta de la diferencia entre equipos: parte superior respecto al KDA de la primera fila
/// (por encima de la cabecera del marcador) y ancho.
const TEAM_LABEL_DY: f32 = -95.0;
const TEAM_LABEL_W: f32 = 78.0;
/// Botones de subir habilidad del HUD (1080 p), medidos con escala de HUD 0 y 1 (interpolación
/// lineal): separación entre botones, centro vertical desde el borde inferior y ancho/alto.
/// El botón de la R queda casi centrado (`ARROW_R_X`); Q, W y E a su izquierda.
const ARROW_SPACING: [f32; 2] = [44.3, 67.1];
const ARROW_FROM_BOTTOM: [f32; 2] = [105.7, 158.8];
const ARROW_W: [f32; 2] = [31.7, 48.0];
const ARROW_H: [f32; 2] = [32.4, 49.1];
const ARROW_R_X: f32 = -1.2;
/// Brillo "fantasma" sobre el botón: opacidad que late entre estos valores (0–255) con este periodo.
const GHOST_ALPHA: (f32, f32) = (55.0, 140.0);
const GHOST_PERIOD: f32 = 1.2;
/// Si el juego pierde el foco, los overlays esperan esto antes de ocultarse (así se pueden
/// hacer capturas con Win+Shift+S, que roba el foco).
const FOCUS_GRACE: Duration = Duration::from_secs(2);

fn lerp(v: [f32; 2], t: f32) -> f32 {
    v[0] + (v[1] - v[0]) * t.clamp(0.0, 1.0)
}

fn sc(v: i32, scale: f32) -> i32 {
    (v as f32 * scale).round() as i32
}

fn sf(v: f32, scale: f32) -> i32 {
    (v * scale).round() as i32
}

unsafe fn create(
    hinst: windows_sys::Win32::Foundation::HINSTANCE,
    name: &str,
    proc_: WNDPROC,
    color_key: bool,
) -> HWND {
    let class = wide(name);
    let wc = WNDCLASSW {
        lpfnWndProc: proc_,
        hInstance: hinst,
        lpszClassName: class.as_ptr(),
        ..std::mem::zeroed()
    };
    RegisterClassW(&wc);
    let hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        class.as_ptr(),
        class.as_ptr(),
        WS_POPUP,
        0,
        0,
        0,
        0,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        hinst,
        null(),
    );
    if !hwnd.is_null() {
        if color_key {
            SetLayeredWindowAttributes(hwnd, KEY, 240, LWA_COLORKEY | LWA_ALPHA);
        } else {
            SetLayeredWindowAttributes(hwnd, 0, 235, LWA_ALPHA);
        }
    }
    hwnd
}

/// Diagnóstico (`bronzeplanner overlay-debug`): imprime lo que mostraría el marcador ahora.
pub fn debug() {
    let agent = match crate::lcu::live_agent() {
        Ok(a) => a,
        Err(e) => return println!("{e}"),
    };
    let prices = load_items().map(|(p, _)| p);
    println!("precios: {}", prices.as_ref().map_or(0, |p| p.len()));
    match crate::lcu::live_get(&agent, "/liveclientdata/playerlist") {
        Ok(v) => {
            let list = v.as_array().cloned().unwrap_or_default();
            let b = board(&remember_items(&mut HashMap::new(), &list), &prices.unwrap_or_default(), &DEFAULT_ORDER);
            println!("{b:?}");
        }
        Err(e) => println!("playerlist: {e}"),
    }
    println!("HUD: {}", hud_scale(&settings_files()));
}

/// Hilo de los overlays. `demo` los muestra con datos de ejemplo para comprobar el pintado.
pub fn run(demo: bool) {
    unsafe {
        // Coordenadas en píxeles físicos, como la ventana del juego.
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        if !demo {
            load_plan();
        }
        let agent = match crate::lcu::live_agent() {
            Ok(a) => a,
            Err(e) => {
                crate::log!("Overlays desactivados: {e}");
                return;
            }
        };
        let hinst = GetModuleHandleW(null());
        let skill_hwnd = create(hinst, "bronzePlannerSkills", Some(skill_proc), false);
        let cs_hwnd = create(hinst, "bronzePlannerCs", Some(cs_proc), false);
        let board_hwnd = create(hinst, "bronzePlannerBoard", Some(board_proc), true);
        let item_hwnd = create(hinst, "bronzePlannerItem", Some(item_proc), false);
        if skill_hwnd.is_null() || cs_hwnd.is_null() || board_hwnd.is_null() || item_hwnd.is_null() {
            crate::log!("No se pudieron crear las ventanas de los overlays");
            return;
        }
        let mut t = Ticker {
            agent,
            cfg: Config::load(),
            config_at: Instant::now(),
            demo,
            n: 0,
            tab_was_down: false,
            game: None,
            skill_hwnd,
            cs_hwnd,
            board_hwnd,
            item_hwnd,
            focused_at: Instant::now(),
            started: Instant::now(),
            idle: false,
            hidden: false,
            hotkey_was_down: false,
        };
        SetTimer(skill_hwnd, 1, TICK_MS, None);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_TIMER {
                t.tick();
            }
            DispatchMessageW(&msg);
        }
    }
}

fn key_down(vk: i32) -> bool {
    (unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000) != 0
}

fn tab_down() -> bool {
    key_down(VK_TAB as i32)
}

/// Tecla virtual de la O (Ctrl+Mayús+O oculta o muestra los overlays).
const VK_O: i32 = 0x4F;

fn hotkey_down() -> bool {
    key_down(VK_CONTROL as i32) && key_down(VK_SHIFT as i32) && key_down(VK_O)
}

impl Ticker {
    /// El juego tiene el foco, o lo ha tenido hace menos de `FOCUS_GRACE`.
    unsafe fn has_focus(&mut self, game: HWND) -> bool {
        if GetForegroundWindow() == game {
            self.focused_at = Instant::now();
        }
        self.focused_at.elapsed() < FOCUS_GRACE
    }

    /// Hace latir el brillo del botón de habilidad.
    unsafe fn pulse(&self) {
        if IsWindowVisible(self.skill_hwnd) == 0 {
            return;
        }
        let t = self.started.elapsed().as_secs_f32() / GHOST_PERIOD * std::f32::consts::TAU;
        let a = GHOST_ALPHA.0 + (GHOST_ALPHA.1 - GHOST_ALPHA.0) * (0.5 + 0.5 * t.sin());
        SetLayeredWindowAttributes(self.skill_hwnd, 0, a as u8, LWA_ALPHA);
    }

    unsafe fn hide_all(&mut self) {
        show_skill(self.skill_hwnd, None, [0; 4], 0.0);
        show_cs(self.cs_hwnd, None, [0; 4]);
        show_board(self.board_hwnd, None, None, [0; 4], (0.0, 0.0));
        show_item(self.item_hwnd, None, None, [0; 4]);
    }

    unsafe fn tick(&mut self) {
        self.n = self.n.wrapping_add(1);
        if self.demo {
            self.tick_demo();
            return;
        }
        if self.config_at.elapsed() >= CONFIG_EVERY {
            self.cfg = Config::load();
            self.config_at = Instant::now();
        }
        // Solo con el juego en primer plano; sin partida no hay peticiones de red.
        let class = wide("RiotWindowClass");
        let game = FindWindowW(class.as_ptr(), null());
        // Sin juego no hay nada que hacer: temporizador lento.
        if game.is_null() != self.idle {
            self.idle = game.is_null();
            SetTimer(self.skill_hwnd, 1, if self.idle { IDLE_MS } else { TICK_MS }, None);
        }
        if game.is_null() {
            self.game = None;
            self.hide_all();
            return;
        }
        let area = match client_rect(game) {
            Some(a) if IsIconic(game) == 0 && self.has_focus(game) => a,
            _ => {
                self.hide_all();
                return;
            }
        };
        if self.game.is_none() {
            // Partida nueva: los overlays vuelven a verse.
            self.hidden = false;
        }
        let g = self.game.get_or_insert_with(GameState::new);
        // Ctrl+Mayús+O: ocultar/mostrar todo (al pulsar, no mientras se mantiene).
        let hotkey = hotkey_down();
        if hotkey && !self.hotkey_was_down {
            self.hidden = !self.hidden;
            crate::log!("Overlays {} (Ctrl+Mayús+O)", if self.hidden { "ocultos" } else { "visibles" });
        }
        self.hotkey_was_down = hotkey;
        if self.hidden {
            // Sin capturas ni peticiones mientras están ocultos.
            g.recheck_at = None;
            self.tab_was_down = false;
            self.hide_all();
            return;
        }
        let fixed_target = benchmark::tier_index(&self.cfg.cs_target).is_some();
        let own_tier = g.sync_lcu(self.cfg.cs_overlay && !fixed_target);

        // Marcador (TAB): oro de cada jugador frente a su rival de calle (solo en la Grieta y ARAM).
        let mut tab = self.cfg.gold_overlay && tab_down() && matches!(g.map(), Some(11 | 12));
        // En clasificatorias solo si el jugador lo ha activado. Si no se sabe la cola, no se
        // muestra (el cliente se consulta en segundo plano).
        if tab && !self.cfg.gold_in_ranked {
            tab = g.ranked == Some(false);
        }
        // Releer el orden del marcador poco después de abrirlo (cuando ya se ha dibujado) y tras
        // soltar el ratón (posible reordenación).
        let mouse = (GetAsyncKeyState(VK_LBUTTON as i32) as u16 & 0x8000) != 0;
        if tab && (!self.tab_was_down || (g.mouse_was_down && !mouse)) {
            g.recheck_at = Some(self.n.wrapping_add(RECHECK_DELAY));
        }
        g.mouse_was_down = mouse;
        let reordered = tab && g.recheck_at == Some(self.n) && {
            g.recheck_at = None;
            detect_order(g, area)
        };
        if tab && (!self.tab_was_down || reordered || self.n.is_multiple_of(STATS_EVERY)) {
            let players = crate::lcu::live_get(&self.agent, "/liveclientdata/playerlist");
            if let Some(list) = players.as_ref().ok().and_then(|p| p.as_array()) {
                g.last_ids = side_ids(list);
            }
            let b = g.prices.as_ref().zip(players.as_ref().ok().and_then(|p| p.as_array())).map(|(prices, list)| {
                let list = align(&remember_items(&mut g.last_items, list), g.ids.as_ref());
                board(&list, prices, &g.order)
            });
            if !g.board_logged {
                g.board_logged = true;
                match (&b, &players) {
                    (Some(b), _) => {
                        let n = b.iter().flatten().filter(|d| d.is_some()).count();
                        crate::log!("Marcador (TAB): {n} etiquetas de oro")
                    }
                    (None, Err(e)) => crate::log!("Marcador (TAB): sin datos de jugadores: {e}"),
                    (None, Ok(_)) => crate::log!("Marcador (TAB): sin precios de objetos del cliente"),
                }
            }
            // Diferencia entre equipos, solo si ya se ha localizado el marcador en pantalla.
            let mine_order = g.ident.as_ref().map(|i| i.team == "ORDER");
            let team = mine_order
                .filter(|_| self.cfg.team_gold && g.templates.is_some())
                .zip(b.as_ref())
                .and_then(|(mine, b)| team_diff(b, mine));
            show_board(self.board_hwnd, b, team, area, g.offset);
        } else if !tab {
            g.recheck_at = None;
            show_board(self.board_hwnd, None, None, area, (0.0, 0.0));
        }
        self.tab_was_down = tab;

        // Habilidades (cada 500 ms) y CS/min (siempre visible, cada `CS_EVERY`).
        if self.n.is_multiple_of(SKILL_EVERY) {
            // Una sola petición del jugador activo por ciclo.
            let ident_due = g.ident.is_none() && g.ident_try.is_none_or(|t| t.elapsed() >= IDENTIFY_RETRY);
            let active = (self.cfg.skill_overlay || ident_due)
                .then(|| crate::lcu::live_get(&self.agent, "/liveclientdata/activeplayer").ok())
                .flatten();
            // Identificar al jugador (en la pantalla de carga la API aún no responde: se reintenta).
            if ident_due {
                g.ident_try = Some(Instant::now());
                g.ident = active.as_ref().and_then(|a| identify(&self.agent, a));
            }
            // Solo en la Grieta y ARAM.
            let want_item = self.cfg.next_item && matches!(g.map(), Some(11 | 12));
            if !g.plan_checked && (self.cfg.skill_overlay || want_item) {
                if let Some(id) = &g.ident {
                    g.plan_checked = true;
                    ensure_plan(id);
                }
            }
            // Núcleo del plan, solo si es del campeón que se juega (el plan puede llegar tarde).
            g.item_seq = match (&g.ident, want_item) {
                (Some(id), true) if !id.alias.is_empty() => PLAN
                    .lock()
                    .ok()
                    .filter(|p| p.champion.eq_ignore_ascii_case(&id.alias))
                    .map(|p| item_sequence(&p.core, p.boots))
                    .unwrap_or_default(),
                _ => Vec::new(),
            };
            // Escala del HUD cambiada desde las opciones del juego.
            let mtime = settings_mtime(&g.settings);
            if mtime != g.hud_mtime {
                g.hud_mtime = mtime;
                g.hud = hud_scale(&g.settings);
            }
            if !self.cfg.cs_overlay {
                g.cs = None;
            }
            if g.item_seq.is_empty() {
                g.inventory = None;
            }
            // CS y objetos propios salen de la misma lista de jugadores (una petición cada `CS_EVERY`).
            if (self.cfg.cs_overlay || !g.item_seq.is_empty()) && g.cs_at.is_none_or(|t| t.elapsed() >= CS_EVERY) {
                g.cs_at = Some(Instant::now());
                let players = g
                    .ident
                    .is_some()
                    .then(|| crate::lcu::live_get(&self.agent, "/liveclientdata/playerlist").ok())
                    .flatten();
                if self.cfg.cs_overlay {
                    g.cs = players.as_ref().and_then(|p| read_cs(&self.agent, g, p, &self.cfg, own_tier));
                }
                if !g.item_seq.is_empty() {
                    let me = g.ident.as_ref().map(|i| i.me.as_str()).unwrap_or_default();
                    g.inventory = players.as_ref().and_then(|p| inventory_of(p, me));
                }
            }
            show_cs(self.cs_hwnd, g.cs, area);
            let item = g.inventory.as_ref().and_then(|inv| next_item(&g.item_seq, inv)).map(|(id, owned, total)| {
                let icon = ICONS.with(|c| c.borrow().contains_key(&id));
                ItemView { id, owned, total, icon }
            });
            show_item(self.item_hwnd, item, g.cs, area);

            let next = if self.cfg.skill_overlay {
                let (order, plan_champ) = PLAN.lock().map(|p| (p.order.clone(), p.champion.clone())).unwrap_or_default();
                let kit = Kit::of(g.ident.as_ref().map_or(&plan_champ, |i| &i.alias));
                active.as_ref().and_then(read_levels).and_then(|(level, cur)| next_skill(&order, level, cur, kit))
            } else {
                None
            };
            show_skill(self.skill_hwnd, next, area, g.hud);
        }
        self.pulse();
    }

    unsafe fn tick_demo(&mut self) {
        let area = [0, 0, GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)];
        let order: Vec<String> = "Q E W Q Q R Q E Q E R E E W W".split(' ').map(String::from).collect();
        show_skill(self.skill_hwnd, next_skill(&order, 6, [3, 1, 1, 0], Kit::Normal), area, hud_scale(&settings_files()));
        self.pulse();
        let goal = cs_goal(12.4, 6.8, 7.1);
        let cs = Some(CsView { per_min: 6.8, bench: Some((7.1, 5)), goal });
        show_cs(self.cs_hwnd, cs, area);
        // Sin cliente no hay icono: se ve el hueco y el progreso.
        show_item(self.item_hwnd, Some(ItemView { id: 3006, owned: 1, total: 4, icon: false }), cs, area);
        let b: Board = [
            [Some(1250), Some(-300), Some(0), Some(2400), Some(-850)],
            [Some(-1250), Some(300), Some(0), Some(-2400), Some(850)],
        ];
        let show = tab_down() || self.n < 100;
        show_board(self.board_hwnd, show.then_some(b), show.then(|| team_diff(&b, true)).flatten(), area, (0.0, 0.0));
    }
}

/// CS/min del jugador y la referencia de su rango objetivo y rol (solo en la Grieta).
/// `own`: rango propio (del cliente, en segundo plano), solo necesario con la referencia en automático.
/// `players`: lista de jugadores de la API, ya pedida en este ciclo.
fn read_cs(agent: &ureq::Agent, g: &mut GameState, players: &Value, cfg: &Config, own: Option<usize>) -> Option<CsView> {
    let id = g.ident.as_ref()?;
    let stats = crate::lcu::live_get(agent, "/liveclientdata/gamestats").ok()?;
    let me = players
        .as_array()?
        .iter()
        .find(|p| p["riotId"].as_str() == Some(&id.me) || p["summonerName"].as_str() == Some(&id.me))?;
    let minutes = stats["gameTime"].as_f64().unwrap_or(0.0) / 60.0;
    if minutes < 1.0 {
        return None;
    }
    let per_min = (me["scores"]["creepScore"].as_f64().unwrap_or(0.0) / minutes) as f32;
    let bench = if id.map == Some(11) {
        let pos = id.position.clone().or_else(|| PLAN.lock().ok().map(|p| p.position.clone()));
        pos.as_deref().and_then(benchmark::role_index).map(|role| {
            let target = cs_target(&mut g.target, &cfg.cs_target, own);
            let table = g.table.get_or_insert_with(|| benchmark::load().0);
            (table[target][role].0, target)
        })
    } else {
        None
    };
    let goal = bench.filter(|_| cfg.cs_goal).and_then(|(ref_cs, _)| cs_goal(minutes, per_min, ref_cs));
    Some(CsView { per_min, bench, goal })
}

/// Rango de referencia del CS. Se recalcula si cambia el ajuste; en automático no se guarda
/// mientras no se conozca el rango propio (el cliente puede tardar en responder).
fn cs_target(cache: &mut Option<(String, usize)>, setting: &str, own: Option<usize>) -> usize {
    if let Some((_, t)) = cache.as_ref().filter(|(s, _)| s == setting) {
        return *t;
    }
    let fixed = benchmark::tier_index(setting).is_some();
    let t = benchmark::target_tier(setting, if fixed { None } else { own });
    if fixed || own.is_some() {
        *cache = Some((setting.to_string(), t));
    }
    t
}

/// Rasgo de un retrato: luminancia media en una rejilla de `GRID`×`GRID`, normalizada (media 0,
/// desviación 1) para que no le afecten pequeños cambios de brillo.
type Feature = Vec<f32>;
const GRID: usize = 8;

/// Copia de la zona del juego en pantalla (BGRA, de arriba abajo), como la de OBS: no lee nada
/// del juego. Sin `CAPTUREBLT`, así no salen nuestros overlays.
struct Shot<'a> {
    px: &'a [u8],
    w: usize,
    h: usize,
}

/// Captura la zona y llama a `f` con los píxeles directamente sobre el DIB (sin copiarlos).
unsafe fn capture<R>(area: [i32; 4], f: impl FnOnce(&Shot) -> R) -> Option<R> {
    let (w, h) = (area[2], area[3]);
    let screen = GetDC(std::ptr::null_mut());
    if screen.is_null() {
        return None;
    }
    let mem = CreateCompatibleDC(screen);
    let mut info: BITMAPINFO = std::mem::zeroed();
    info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = w;
    info.bmiHeader.biHeight = -h;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
    let bmp = if mem.is_null() {
        std::ptr::null_mut()
    } else {
        CreateDIBSection(mem, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0)
    };
    let mut out = None;
    if !bmp.is_null() && !bits.is_null() {
        let old = SelectObject(mem, bmp);
        if BitBlt(mem, 0, 0, w, h, screen, area[0], area[1], SRCCOPY) != 0 {
            GdiFlush();
            let px = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize);
            out = Some(f(&Shot { px, w: w as usize, h: h as usize }));
        }
        SelectObject(mem, old);
        DeleteObject(bmp);
    }
    if !mem.is_null() {
        DeleteDC(mem);
    }
    ReleaseDC(std::ptr::null_mut(), screen);
    out
}

/// Rasgos de los 10 retratos (`[lado][fila]`) con el marcador desplazado `offset` (1080 p).
fn portraits_at(shot: &Shot, offset: (f32, f32)) -> Option<[[Feature; 5]; 2]> {
    let scale = (shot.h as f32 / 1080.0).max(0.5);
    let size = sf(PORTRAIT_SAMPLE, scale).max(GRID as i32);
    let (cx, cy) = (shot.w as f32 / 2.0 / scale + offset.0, shot.h as f32 / 2.0 / scale + offset.1);
    let mut out: [[Feature; 5]; 2] = Default::default();
    for (side, col) in out.iter_mut().enumerate() {
        for (row, slot) in col.iter_mut().enumerate() {
            let left = sf(cx + PORTRAIT_X[side] - PORTRAIT_SAMPLE / 2.0, scale);
            let top = sf(cy + BOARD_ROW0_Y + PORTRAIT_DY + row as f32 * BOARD_ROW_H - PORTRAIT_SAMPLE / 2.0, scale);
            if left < 0 || top < 0 || left + size > shot.w as i32 || top + size > shot.h as i32 {
                return None;
            }
            *slot = feature(shot.px, shot.w, left as usize, top as usize, size as usize);
        }
    }
    Some(out)
}

/// Busca el marcador en toda la captura, sin saber nada de antes: sus 10 retratos forman siempre
/// una rejilla de 2×5 con distancias fijas, y cada retrato es un círculo más claro que el fondo
/// oscuro del marcador que lo rodea. Devuelve el desplazamiento desde el centro (1080 p) y la
/// puntuación (contraste medio retrato/fondo), o None si no hay marcador visible.
/// `hint`: última posición conocida; se busca primero a su alrededor y, si no está, en toda la
/// captura.
fn find_board(shot: &Shot, hint: Option<(f32, f32)>) -> Option<((f32, f32), f32)> {
    let scale = (shot.h as f32 / 1080.0).max(0.5);
    let (w, h) = (shot.w, shot.h);
    // Imagen integral de la luminancia: media de cualquier rectángulo en tiempo constante.
    // En u32 con aritmética modular: la suma de un rectángulo siempre cabe (4K × 255 < 2³²), así
    // que las restas dan el valor exacto aunque los acumulados den la vuelta.
    let mut integral = vec![0u32; (w + 1) * (h + 1)];
    for y in 0..h {
        let mut row = 0u32;
        for x in 0..w {
            let i = (y * w + x) * 4;
            let p = &shot.px[i..i + 3];
            row = row.wrapping_add((p[0] as u32 * 29 + p[1] as u32 * 150 + p[2] as u32 * 77) >> 8);
            integral[(y + 1) * (w + 1) + x + 1] = integral[y * (w + 1) + x + 1].wrapping_add(row);
        }
    }
    // Media de un rectángulo dado en unidades de 1080 p relativas al centro de la pantalla.
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    let mean = |x0: f32, y0: f32, x1: f32, y1: f32| -> Option<f32> {
        let px = |v: f32, c: f32| (c + v * scale).round() as i64;
        let (a, b, c, d) = (px(x0, cx), px(y0, cy), px(x1, cx), px(y1, cy));
        if a < 0 || b < 0 || c > w as i64 || d > h as i64 || c <= a || d <= b {
            return None;
        }
        let (a, b, c, d) = (a as usize, b as usize, c as usize, d as usize);
        let at = |x: usize, y: usize| integral[y * (w + 1) + x];
        let sum = at(c, d).wrapping_sub(at(a, d)).wrapping_sub(at(c, b)).wrapping_add(at(a, b));
        Some(sum as f32 / ((c - a) * (d - b)) as f32)
    };
    // Contraste de un retrato centrado en (x, y): su parte alta frente al fondo de encima y de
    // los lados (abajo están los indicadores de nivel y a la izquierda los hechizos).
    let portrait = |x: f32, y: f32| -> Option<f32> {
        let inside = mean(x - 12.0, y - 16.0, x + 12.0, y + 4.0)?;
        let above = mean(x - 12.0, y - 36.0, x + 12.0, y - 30.0)?;
        let left = mean(x - 34.0, y - 18.0, x - 29.0, y - 4.0)?;
        let right = mean(x + 29.0, y - 18.0, x + 34.0, y - 4.0)?;
        // El marcador tiene un fondo azul muy oscuro: si alrededor no lo es, no es un retrato.
        let around = above.max(left).max(right);
        if around > BOARD_BG_MAX {
            return Some(-100.0);
        }
        Some(inside - around)
    };
    // Rejilla de 2×5 elementos claros sobre fondo oscuro: (media, peor).
    let grid = |ox: f32, oy: f32| -> Option<(f32, f32)> {
        let mut total = 0.0;
        let mut worst = f32::MAX;
        for px in PORTRAIT_X {
            for row in 0..5 {
                let s = portrait(px + ox, BOARD_ROW0_Y + PORTRAIT_CY + row as f32 * BOARD_ROW_H + oy)?;
                total += s;
                worst = worst.min(s);
            }
        }
        Some((total / 10.0, worst))
    };
    // Los retratos y, 420 unidades a la derecha, los abalorios (amarillos) forman la misma rejilla.
    // Exigir las dos evita confundir una con la otra.
    let score = |ox: f32, oy: f32| -> Option<f32> {
        let (mean, worst) = grid(ox, oy)?;
        let (trinkets, _) = grid(ox + TRINKET_DX, oy)?;
        // Todos los retratos tienen que destacar; uno sin contraste descarta la posición.
        Some(mean + worst + trinkets.min(mean))
    };
    // Rejilla de búsqueda: paso de 3 unidades desde la esquina superior izquierda. La búsqueda
    // local recorre los mismos puntos que la completa, así que si encuentra el marcador el
    // resultado es el mismo.
    const STEP: f32 = 3.0;
    let (half_w, half_h) = (w as f32 / 2.0 / scale, h as f32 / 2.0 / scale);
    let (nx, ny) = ((2.0 * half_w / STEP) as i64, (2.0 * half_h / STEP) as i64);
    let search = |ix: (i64, i64), iy: (i64, i64)| -> Option<((f32, f32), f32)> {
        let mut best: Option<((f32, f32), f32)> = None;
        for j in iy.0.max(0)..=iy.1.min(ny) {
            let oy = -half_h + j as f32 * STEP;
            for i in ix.0.max(0)..=ix.1.min(nx) {
                let ox = -half_w + i as f32 * STEP;
                if let Some(sc) = score(ox, oy) {
                    if best.is_none_or(|(_, b)| sc > b) {
                        best = Some(((ox, oy), sc));
                    }
                }
            }
        }
        best.filter(|(_, sc)| *sc >= BOARD_MIN_CONTRAST)
    };
    let near = hint.and_then(|(hx, hy)| {
        let idx = |v: f32, half: f32| ((v + half) / STEP).round() as i64;
        let r = (BOARD_SEARCH_NEAR / STEP) as i64;
        let (cx, cy) = (idx(hx, half_w), idx(hy, half_h));
        search((cx - r, cx + r), (cy - r, cy + r))
    });
    let ((bx, by), coarse) = near.or_else(|| search((0, nx), (0, ny)))?;
    // Ajuste fino con los bordes de cada círculo (fondo oscuro fuera, retrato claro dentro).
    let edges = |ox: f32, oy: f32| -> Option<f32> {
        let mut total = 0.0;
        for px in PORTRAIT_X {
            for row in 0..5 {
                let (x, y) = (px + ox, BOARD_ROW0_Y + PORTRAIT_CY + row as f32 * BOARD_ROW_H + oy);
                total += mean(x - 8.0, y - 23.0, x + 8.0, y - 19.0)? - mean(x - 8.0, y - 30.0, x + 8.0, y - 27.0)?;
                total += mean(x - 23.0, y - 6.0, x - 19.0, y + 2.0)? - mean(x - 30.0, y - 6.0, x - 27.0, y + 2.0)?;
                total += mean(x + 19.0, y - 6.0, x + 23.0, y + 2.0)? - mean(x + 27.0, y - 6.0, x + 30.0, y + 2.0)?;
            }
        }
        Some(total)
    };
    let mut fine = ((bx, by), f32::MIN);
    for i in -12..=12 {
        for j in -12..=12 {
            let o = (bx + i as f32 * 0.5, by + j as f32 * 0.5);
            if let Some(e) = edges(o.0, o.1) {
                if e > fine.1 {
                    fine = (o, e);
                }
            }
        }
    }
    Some((fine.0, coarse))
}

/// Rasgo de un cuadrado de `size`×`size` píxeles (BGRA) con esquina en (`x0`, `y0`).
fn feature(px: &[u8], stride_px: usize, x0: usize, y0: usize, size: usize) -> Feature {
    let mut f = vec![0f32; GRID * GRID];
    let mut n = vec![0u32; GRID * GRID];
    for y in 0..size {
        for x in 0..size {
            let i = ((y0 + y) * stride_px + x0 + x) * 4;
            let Some(p) = px.get(i..i + 3) else { continue };
            let lum = 0.114 * p[0] as f32 + 0.587 * p[1] as f32 + 0.299 * p[2] as f32;
            let cell = (y * GRID / size) * GRID + x * GRID / size;
            f[cell] += lum;
            n[cell] += 1;
        }
    }
    for (v, c) in f.iter_mut().zip(&n) {
        *v /= (*c).max(1) as f32;
    }
    let mean = f.iter().sum::<f32>() / f.len() as f32;
    let sd = (f.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / f.len() as f32).sqrt().max(1.0);
    f.iter().map(|v| (v - mean) / sd).collect()
}

fn distance(a: &Feature, b: &Feature) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return f32::MAX / 16.0;
    }
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f32>() / a.len() as f32
}

/// Todas las permutaciones de 0..n (n ≤ 5: como mucho 120).
fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for p in permutations(n - 1) {
        for i in 0..=p.len() {
            let mut q = p.clone();
            q.insert(i, n - 1);
            out.push(q);
        }
    }
    out
}

/// Asigna cada fila mostrada al jugador cuyo retrato guardado se le parece más (asignación de
/// coste mínimo). En empates (p. ej. varios rivales aún sin ver, todos con "?") se queda con el
/// orden actual (`current`). Devuelve el orden y la distancia de cada fila a su jugador.
fn assign(rows: &[Feature], templates: &[Feature], current: &[usize]) -> (Vec<usize>, Vec<f32>) {
    let n = rows.len().min(templates.len());
    let cost = |p: &Vec<usize>| {
        p.iter()
            .enumerate()
            .map(|(r, &t)| distance(&rows[r], &templates[t]) + if current.get(r) == Some(&t) { 0.0 } else { 0.01 })
            .sum::<f32>()
    };
    let best = permutations(n).into_iter().min_by(|a, b| cost(a).total_cmp(&cost(b))).unwrap_or_default();
    let d = best.iter().enumerate().map(|(r, &t)| distance(&rows[r], &templates[t])).collect();
    (best, d)
}

/// Localiza el marcador (puede haberse arrastrado) y lee su orden comparando los retratos con
/// los guardados al abrirlo por primera vez (en el centro y en el orden de la API). `moved`:
/// desplazamiento del ratón en el último arrastre (1080 p). Devuelve true si algo cambió.
fn detect_order(g: &mut GameState, area: [i32; 4]) -> bool {
    unsafe { capture(area, |shot| detect_order_in(g, shot)) }.unwrap_or(false)
}

/// ¿Se acepta el orden `perm` de un lado? Solo si cada fila que cambia de jugador se parece de
/// verdad a su retrato guardado: con retratos grises (muertos) o desconocidos, un cambio por
/// descarte podría intercambiar jugadores.
fn accept_order(perm: &[usize], dist: &[f32], current: &[usize]) -> bool {
    perm.iter().zip(dist).zip(current).all(|((p, d), c)| p == c || *d < PORTRAIT_SAME)
}

fn detect_order_in(g: &mut GameState, shot: &Shot) -> bool {
    let Some(templates) = g.templates.as_mut() else {
        // Primera vez: localizar el marcador y guardar los retratos (en el orden de la API).
        if let Some((offset, score)) = find_board(shot, Some(g.offset)) {
            if let Some(rows) = portraits_at(shot, offset) {
                g.templates = Some(rows);
                g.ids = Some(g.last_ids.clone());
                g.order = DEFAULT_ORDER;
                g.offset = offset;
                debug_log(&format!("retratos guardados en ({:.1}, {:.1}) contraste {score:.1}: {:?}", offset.0, offset.1, g.last_ids), Some(shot));
                return true;
            }
        }
        debug_log("marcador no encontrado al guardar retratos", Some(shot));
        return false;
    };
    let before = (g.order, g.offset);
    let Some((offset, score)) = find_board(shot, Some(g.offset)) else {
        debug_log("marcador no encontrado en la pantalla", Some(shot));
        return false;
    };
    g.offset = offset;
    let Some(rows) = portraits_at(shot, offset) else { return false };
    for side in 0..2 {
        let (perm, dist) = assign(&rows[side], &templates[side], &g.order[side]);
        debug_log(&format!("lado {side}: filas→jugador {perm:?} distancias {dist:.2?}"), None);
        if perm.len() != 5 || !accept_order(&perm, &dist, &g.order[side]) {
            continue;
        }
        for (row, &player) in perm.iter().enumerate() {
            g.order[side][row] = player;
        }
        // Actualizar retratos que han cambiado (un "?" que ya se ve, el nivel...): los parecidos
        // siempre; uno muy distinto solo si es el único del lado (asignado por descarte).
        let far = dist.iter().filter(|d| **d >= PORTRAIT_SAME).count();
        for (row, &player) in perm.iter().enumerate() {
            if dist[row] < PORTRAIT_SAME || far == 1 {
                templates[side][player] = rows[side][row].clone();
            }
        }
    }
    debug_log(
        &format!("marcador en ({:.1}, {:.1}) ajuste {score:.3} · orden {:?} · jugadores {:?}", g.offset.0, g.offset.1, g.order, g.ids),
        Some(shot),
    );
    (g.order, g.offset) != before
}

/// Riot ID de los jugadores de cada lado, en el orden de la lista.
fn side_ids(players: &[Value]) -> [Vec<String>; 2] {
    let id = |p: &Value| player_id(p).to_string();
    [
        players.iter().filter(|p| p["team"] == "ORDER").map(id).collect(),
        players.iter().filter(|p| p["team"] != "ORDER").map(id).collect(),
    ]
}

/// Reordena la lista de la API para que cada lado siga el orden de `ids` (el de cuando se
/// guardaron los retratos). Los jugadores que no estén en `ids` van al final.
fn align(players: &[Value], ids: Option<&[Vec<String>; 2]>) -> Vec<Value> {
    let Some(ids) = ids else { return players.to_vec() };
    let mut out = Vec::new();
    for (side, order) in ids.iter().enumerate() {
        let mut team: Vec<&Value> = players.iter().filter(|p| (p["team"] == "ORDER") == (side == 0)).collect();
        let key = |p: &&Value| {
            let id = player_id(p);
            order.iter().position(|x| x == id).unwrap_or(usize::MAX)
        };
        team.sort_by_key(key);
        out.extend(team.into_iter().cloned());
    }
    out
}

/// Diagnóstico del marcador: solo si existe el fichero `overlay-debug` en la carpeta de datos.
/// Anota en el log y guarda la última captura en `overlay-shot.png`.
fn debug_log(msg: &str, shot: Option<&Shot>) {
    let dir = crate::log::data_dir();
    if !dir.join("overlay-debug").exists() {
        return;
    }
    crate::log!("[overlay] {msg}");
    if let Some(s) = shot {
        let mut rgba = s.px.to_vec();
        for p in rgba.as_chunks_mut::<4>().0 {
            p.swap(0, 2);
            p[3] = 255;
        }
        if let Some(img) = image::RgbaImage::from_raw(s.w as u32, s.h as u32, rgba) {
            let _ = img.save(dir.join("overlay-shot.png"));
        }
    }
}

/// Área cliente del juego en pantalla: [x, y, ancho, alto].
unsafe fn client_rect(game: HWND) -> Option<[i32; 4]> {
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    if GetClientRect(game, &mut r) == 0 || r.right < 400 || r.bottom < 300 {
        return None;
    }
    let mut p = POINT { x: 0, y: 0 };
    ClientToScreen(game, &mut p);
    Some([p.x, p.y, r.right, r.bottom])
}

/// Coloca y muestra (sin activar) una ventana; repinta si `changed`. `radius` 0 = sin redondear.
unsafe fn place(hwnd: HWND, rect: [i32; 4], radius: i32, changed: bool) {
    let [x, y, w, h] = rect;
    let visible = IsWindowVisible(hwnd) != 0;
    SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | if visible { 0 } else { SWP_SHOWWINDOW });
    if changed || !visible {
        if radius > 0 {
            SetWindowRgn(hwnd, CreateRoundRectRgn(0, 0, w + 1, h + 1, radius, radius), 1);
        }
        InvalidateRect(hwnd, null(), 0);
    }
}

unsafe fn hide(hwnd: HWND) {
    if IsWindowVisible(hwnd) != 0 {
        ShowWindow(hwnd, SW_HIDE);
    }
}

fn scale_of(area: [i32; 4]) -> f32 {
    (area[3] as f32 / 1080.0).max(0.5)
}

/// Brillo bronce semitransparente justo encima del botón de subir la habilidad recomendada. Los
/// botones suben y crecen con la escala del HUD (`hud`, 0–1).
unsafe fn show_skill(hwnd: HWND, next: Option<usize>, area: [i32; 4], hud: f32) {
    let Some(k) = next else {
        hide(hwnd);
        SKILL.with(|c| c.set((None, c.get().1, c.get().2)));
        return;
    };
    let scale = scale_of(area);
    let (bw, bh) = (lerp(ARROW_W, hud), lerp(ARROW_H, hud));
    let cx = area[2] as f32 / 2.0 / scale + ARROW_R_X + (k as f32 - 3.0) * lerp(ARROW_SPACING, hud);
    let cy = area[3] as f32 / scale - lerp(ARROW_FROM_BOTTOM, hud);
    let x = area[0] + sf(cx - bw / 2.0, scale);
    let y = area[1] + sf(cy - bh / 2.0, scale);
    let (w, h) = (sf(bw, scale), sf(bh, scale));
    // El tamaño cambia con la escala del HUD: hay que rehacer la región redondeada.
    let state = (Some(k), scale, (w, h));
    let changed = SKILL.with(|c| c.replace(state) != state);
    place(hwnd, [x, y, w, h], sc(5, scale), changed);
}

/// CS/min: arriba a la derecha, debajo del KDA/CS/tiempo del HUD. Siempre visible en partida.
unsafe fn show_cs(hwnd: HWND, cs: Option<CsView>, area: [i32; 4]) {
    let Some(v) = cs else {
        hide(hwnd);
        CS.with(|c| c.set((None, c.get().1)));
        return;
    };
    let scale = scale_of(area);
    // Con objetivo de CS, una segunda línea más baja.
    let (w, h) = (sc(CS_W, scale), sc(CS_H + if v.goal.is_some() { CS_GOAL_H } else { 0 }, scale));
    let x = area[0] + area[2] - w - sc(8, scale);
    // Debajo de la barra superior derecha del HUD (y del contador de FPS si está activo).
    let y = area[1] + sc(62, scale);
    let changed = CS.with(|c| c.replace((Some(v), scale)) != (Some(v), scale));
    place(hwnd, [x, y, w, h], sc(8, scale), changed);
}

/// Siguiente objeto del núcleo: justo debajo del CS/min (o en su sitio si no se ve), alineado a
/// la derecha. `cs`: lo que muestra el overlay de CS (para saber su alto).
unsafe fn show_item(hwnd: HWND, item: Option<ItemView>, cs: Option<CsView>, area: [i32; 4]) {
    let Some(v) = item else {
        hide(hwnd);
        ITEM.with(|c| c.set((None, c.get().1)));
        return;
    };
    let scale = scale_of(area);
    let (w, h) = (sc(ITEM_W, scale), sc(ITEM_H, scale));
    let x = area[0] + area[2] - w - sc(8, scale);
    let below_cs = cs.map_or(0, |v| CS_H + if v.goal.is_some() { CS_GOAL_H } else { 0 } + 6);
    let y = area[1] + sc(62 + below_cs, scale);
    let changed = ITEM.with(|c| c.replace((Some(v), scale)) != (Some(v), scale));
    place(hwnd, [x, y, w, h], sc(8, scale), changed);
}

/// Capa del marcador: cubre el juego (transparente salvo las etiquetas) mientras se pulsa TAB.
/// `offset`: cuánto se ha arrastrado el marcador desde el centro (1080 p).
/// `team`: diferencia de oro entre equipos, que se pinta centrada encima del marcador.
unsafe fn show_board(hwnd: HWND, b: Option<Board>, team: Option<i64>, area: [i32; 4], offset: (f32, f32)) {
    let Some(b) = b else {
        hide(hwnd);
        BOARD.with(|c| {
            let (_, _, scale, offset) = c.get();
            c.set((None, None, scale, offset))
        });
        return;
    };
    let state = (Some(b), team, scale_of(area), offset);
    let changed = BOARD.with(|c| c.replace(state) != state);
    place(hwnd, area, 0, changed);
}

// ------------------------------------------------------------------------------------- pintado

fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

const BG: (u8, u8, u8) = (16, 20, 28);
/// Bronce claro: destaca sobre el verde azulado de las flechas del HUD.
const BRONZE: (u8, u8, u8) = (255, 170, 60);
const BLUE: (u8, u8, u8) = (90, 165, 255);
const RED: (u8, u8, u8) = (235, 85, 85);
const TEXT: (u8, u8, u8) = (225, 228, 235);
const DIM: (u8, u8, u8) = (120, 130, 145);

fn c(t: (u8, u8, u8)) -> u32 {
    rgb(t.0, t.1, t.2)
}

unsafe fn font(px: i32, bold: bool) -> HFONT {
    let face = wide("Segoe UI");
    CreateFontW(
        px,
        0,
        0,
        0,
        if bold { FW_BOLD } else { FW_SEMIBOLD } as i32,
        0,
        0,
        0,
        DEFAULT_CHARSET as u32,
        OUT_DEFAULT_PRECIS as u32,
        CLIP_DEFAULT_PRECIS as u32,
        // Sin ClearType: en la capa con color clave los bordes de color se verían.
        ANTIALIASED_QUALITY as u32,
        DEFAULT_PITCH as u32,
        face.as_ptr(),
    )
}

/// Procedimiento común: nunca activarse ni recibir clics; fondo `bg` y pintar con `paint`.
unsafe fn common_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    bg: u32,
    paint: unsafe fn(HDC),
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_NCHITTEST => HTTRANSPARENT as LRESULT,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut full = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetClientRect(hwnd, &mut full);
            let brush = CreateSolidBrush(bg);
            FillRect(hdc, &full, brush);
            DeleteObject(brush);
            SetBkMode(hdc, TRANSPARENT as _);
            paint(hdc);
            EndPaint(hwnd, &ps);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn skill_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    common_proc(hwnd, msg, wparam, lparam, c(BRONZE), paint_skill)
}

unsafe extern "system" fn cs_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    common_proc(hwnd, msg, wparam, lparam, c(BG), paint_cs)
}

unsafe extern "system" fn item_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    common_proc(hwnd, msg, wparam, lparam, c(BG), paint_item)
}

unsafe extern "system" fn board_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    common_proc(hwnd, msg, wparam, lparam, KEY, paint_board)
}

unsafe fn draw_text(hdc: HDC, text: &str, mut r: RECT, color: (u8, u8, u8), flags: u32) {
    SetTextColor(hdc, c(color));
    let mut t: Vec<u16> = text.encode_utf16().collect();
    DrawTextW(hdc, t.as_mut_ptr(), t.len() as i32, &mut r, flags | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
}

unsafe fn text_width(hdc: HDC, text: &str) -> i32 {
    let t: Vec<u16> = text.encode_utf16().collect();
    let mut s = SIZE { cx: 0, cy: 0 };
    GetTextExtentPoint32W(hdc, t.as_ptr(), t.len() as i32, &mut s);
    s.cx
}

unsafe fn paint_skill(hdc: HDC) {
    // Todo el botón en bronce; la transparencia (que late) la pone `Ticker::pulse`.
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    GetClientRect(WindowFromDC(hdc), &mut r);
    let bronze = CreateSolidBrush(c(BRONZE));
    FillRect(hdc, &r, bronze);
    DeleteObject(bronze);
}

/// "CS 6.8/min  −0.3  Esmeralda 7.1"
unsafe fn paint_cs(hdc: HDC) {
    let (Some(v), scale) = CS.with(|c| c.get()) else { return };
    let s = |x: i32| sc(x, scale);
    let f = font(s(18), true);
    let old = SelectObject(hdc, f);
    let row = |x: i32| RECT { left: x, top: 0, right: s(CS_W), bottom: s(CS_H) };
    let mut x = s(10);
    let head = format!("CS {:.1}/min", v.per_min);
    draw_text(hdc, &head, row(x), TEXT, 0);
    x += text_width(hdc, &head) + s(10);
    if let Some((ref_cs, tier)) = v.bench {
        let d = v.per_min - ref_cs;
        let (txt, color) = if d >= 0.0 { (format!("+{d:.1}"), BLUE) } else { (format!("−{:.1}", -d), RED) };
        draw_text(hdc, &txt, row(x), color, 0);
        x += text_width(hdc, &txt) + s(8);
        draw_text(hdc, &format!("{} {ref_cs:.1}", benchmark::tier_name(tier)), row(x), DIM, 0);
    }
    SelectObject(hdc, old);
    DeleteObject(f);
    // "→15′ 98": CS del rango de referencia en el siguiente hito (azul si el ritmo actual llega).
    if let Some(goal) = v.goal {
        let f = font(s(15), true);
        let old = SelectObject(hdc, f);
        let line = |x: i32| RECT { left: x, top: s(CS_H) - s(6), right: s(CS_W), bottom: s(CS_H + CS_GOAL_H) - s(4) };
        let head = format!("→{}′", goal.minute);
        draw_text(hdc, &head, line(s(10)), DIM, 0);
        let x = s(10) + text_width(hdc, &head) + s(6);
        draw_text(hdc, &goal.target.to_string(), line(x), if goal.on_pace { BLUE } else { TEXT }, 0);
        SelectObject(hdc, old);
        DeleteObject(f);
    }
}

/// Icono del siguiente objeto (con borde bronce) y "1/3": objetos del núcleo que ya se tienen.
unsafe fn paint_item(hdc: HDC) {
    let (Some(v), scale) = ITEM.with(|c| c.get()) else { return };
    let s = |x: i32| sc(x, scale);
    let (side, left, top) = (s(ITEM_ICON), s(6), (s(ITEM_H) - s(ITEM_ICON)) / 2);
    // Borde bronce de 1 px alrededor del icono.
    let frame = CreateSolidBrush(c(BRONZE));
    let r = RECT { left: left - 1, top: top - 1, right: left + side + 1, bottom: top + side + 1 };
    FillRect(hdc, &r, frame);
    DeleteObject(frame);
    let drawn = ICONS.with(|cache| {
        let cache = cache.borrow();
        let Some(icon) = cache.get(&v.id) else { return false };
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = icon.w;
        info.bmiHeader.biHeight = -icon.h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        SetStretchBltMode(hdc, HALFTONE);
        SetBrushOrgEx(hdc, 0, 0, std::ptr::null_mut());
        StretchDIBits(
            hdc,
            left,
            top,
            side,
            side,
            0,
            0,
            icon.w,
            icon.h,
            icon.bgra.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        ) != 0
    });
    if !drawn {
        // Icono aún sin cargar (o sin ruta): hueco oscuro.
        let dark = CreateSolidBrush(rgb(8, 10, 14));
        FillRect(hdc, &RECT { left, top, right: left + side, bottom: top + side }, dark);
        DeleteObject(dark);
    }
    let f = font(s(17), true);
    let old = SelectObject(hdc, f);
    let tr = RECT { left: left + side + s(6), top: 0, right: s(ITEM_W) - s(4), bottom: s(ITEM_H) };
    draw_text(hdc, &format!("{}/{}", v.owned, v.total), tr, TEXT, DT_CENTER);
    SelectObject(hdc, old);
    DeleteObject(f);
}

/// Una etiqueta por jugador bajo su KDA: moneda + "+1.2k" (azul) o "−850" (rojo).
unsafe fn paint_board(hdc: HDC) {
    let (Some(b), team, scale, (ox, oy)) = BOARD.with(|c| c.get()) else { return };
    let s = |v: i32| sc(v, scale);
    let mut full = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    GetClientRect(WindowFromDC(hdc), &mut full);
    let (cx, cy) = (full.right / 2 + sf(ox, scale), full.bottom / 2 + sf(oy, scale));
    let f = font(sf(13.0, scale), true);
    let old_font = SelectObject(hdc, f);
    let bg = CreateSolidBrush(c(BG));
    let coin_brush = CreateSolidBrush(rgb(232, 190, 70));
    let rim = CreatePen(PS_SOLID, 1, rgb(160, 115, 30));
    for (t, team) in b.iter().enumerate() {
        for (row, diff) in team.iter().enumerate() {
            let Some(d) = *diff else { continue };
            let top = cy + sf(BOARD_ROW0_Y + row as f32 * BOARD_ROW_H + BOARD_BELOW, scale);
            let left = cx + sf(BOARD_KDA_X[t] - LABEL_W / 2.0, scale);
            let r = RECT { left, top, right: left + sf(LABEL_W, scale), bottom: top + sf(LABEL_H, scale) };
            FillRect(hdc, &r, bg);
            let coin = s(10);
            let ccy = top + sf(LABEL_H, scale) / 2;
            let ob = SelectObject(hdc, coin_brush);
            let op = SelectObject(hdc, rim);
            Ellipse(hdc, left + s(5), ccy - coin / 2, left + s(5) + coin, ccy + coin / 2 + 1);
            SelectObject(hdc, ob);
            SelectObject(hdc, op);
            let (sign, color) = match d {
                d if d > 0 => ("+", BLUE),
                d if d < 0 => ("−", RED),
                _ => ("", TEXT),
            };
            let tr = RECT { left: left + s(5) + coin + s(4), ..r };
            draw_text(hdc, &format!("{sign}{}", kilo(d)), tr, color, 0);
        }
    }
    // Diferencia entre equipos: "Σ +1.2k", centrada encima del marcador.
    if let Some(d) = team {
        let x = cx + sf(BOARD_CENTER_X - TEAM_LABEL_W / 2.0, scale);
        let top = cy + sf(BOARD_ROW0_Y + TEAM_LABEL_DY, scale);
        let r = RECT { left: x, top, right: x + sf(TEAM_LABEL_W, scale), bottom: top + sf(LABEL_H, scale) };
        FillRect(hdc, &r, bg);
        let (sign, color) = match d {
            d if d > 0 => ("+", BLUE),
            d if d < 0 => ("−", RED),
            _ => ("", TEXT),
        };
        draw_text(hdc, &format!("Σ {sign}{}", kilo(d)), r, color, DT_CENTER);
    }
    SelectObject(hdc, old_font);
    DeleteObject(f);
    DeleteObject(bg);
    DeleteObject(coin_brush);
    DeleteObject(rim);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn order() -> Vec<String> {
        "Q E W Q Q R Q E Q E R E E W W".split(' ').map(String::from).collect()
    }

    #[test]
    fn follows_order() {
        let n = Kit::Normal;
        assert_eq!(next_skill(&order(), 1, [0, 0, 0, 0], n), Some(0));
        assert_eq!(next_skill(&order(), 2, [1, 0, 0, 0], n), Some(2));
        assert_eq!(next_skill(&order(), 6, [3, 1, 1, 0], n), Some(3));
        // Sin puntos libres no se muestra nada.
        assert_eq!(next_skill(&order(), 3, [1, 1, 1, 0], n), None);
    }

    #[test]
    fn adapts_to_deviation_and_limits() {
        let n = Kit::Normal;
        // Subió W en vez de E a nivel 2: sigue pidiendo E.
        assert_eq!(next_skill(&order(), 3, [1, 1, 0, 0], n), Some(2));
        // Q a 3 requiere nivel 5: a nivel 4 toca la siguiente del orden que sí se puede (W).
        assert_eq!(next_skill(&order(), 4, [2, 0, 1, 0], n), Some(1));
        // Orden vacío: R si se puede, si no prioridad por defecto.
        assert_eq!(next_skill(&[], 6, [2, 2, 1, 0], n), Some(3));
        assert_eq!(next_skill(&[], 1, [0, 0, 0, 0], n), Some(0));
    }

    #[test]
    fn special_kits() {
        let jayce = Kit::of("Jayce");
        assert_eq!(jayce, Kit::AutoUlt);
        // Nivel 1 con la R ya en rango 1: hay un punto libre (y no es la R).
        assert_eq!(next_skill(&order(), 1, [0, 0, 0, 1], jayce), Some(0));
        // Nivel 6, todo gastado en básicas (la R sube sola): nada.
        assert_eq!(next_skill(&order(), 6, [3, 2, 1, 2], jayce), None);
        // Básicas hasta rango 6: a nivel 11 se puede subir Q de 5 a 6.
        assert_eq!(next_skill(&["Q".to_string()], 11, [5, 3, 2, 3], jayce), Some(0));
        assert!(!levelable(0, 11, [5, 0, 0, 0], Kit::Normal));
        // Udyr: la R es una básica más (desde nivel 1).
        assert_eq!(Kit::of("udyr"), Kit::Udyr);
        assert_eq!(next_skill(&["R".to_string()], 1, [0, 0, 0, 0], Kit::Udyr), Some(3));
        assert_eq!(next_skill(&order(), 2, [0, 0, 0, 2], Kit::Udyr), None);
    }

    #[test]
    fn order_change_needs_a_real_match() {
        let cur = [0, 1, 2, 3, 4];
        // Intercambio con retratos que se parecen: se acepta.
        assert!(accept_order(&[1, 0, 2, 3, 4], &[0.1, 0.2, 0.0, 0.0, 0.0], &cur));
        // Dos muertos (retratos grises, lejos de los guardados) "intercambiados": se rechaza.
        assert!(!accept_order(&[0, 1, 2, 4, 3], &[0.0, 0.0, 0.0, 0.9, 0.8], &cur));
        // Un retrato lejano que no cambia de jugador no impide nada.
        assert!(accept_order(&cur, &[0.0, 0.0, 0.0, 0.9, 0.0], &cur));
    }

    #[test]
    fn bot_ids_do_not_collapse() {
        let bots = vec![
            json!({"team": "CHAOS", "riotId": "", "summonerName": "", "championName": "Annie"}),
            json!({"team": "CHAOS", "riotId": "", "summonerName": "", "championName": "Garen"}),
        ];
        assert_eq!(side_ids(&bots)[1], ["Annie", "Garen"]);
        assert_eq!(cs_target(&mut None, "auto", None), benchmark::target_tier("auto", None));
    }

    #[test]
    fn cs_goal_milestones() {
        // Minuto 12.4 con referencia 6.5 CS/min: hito 15, 97.5 → 98.
        let g = cs_goal(12.4, 6.0, 6.5).unwrap();
        assert_eq!((g.minute, g.target, g.on_pace), (15, 98, false));
        // Ritmo igual o mejor que la referencia: llega.
        assert!(cs_goal(12.4, 6.5, 6.5).unwrap().on_pace);
        assert!(cs_goal(12.4, 7.2, 6.5).unwrap().on_pace);
        // Estrictamente posterior: en el minuto 10 exacto, el siguiente es el 15.
        assert_eq!(cs_goal(10.0, 5.0, 5.0).unwrap().minute, 15);
        assert_eq!(cs_goal(1.0, 5.0, 5.0).unwrap().minute, 10);
        assert_eq!(cs_goal(39.9, 5.0, 5.0).unwrap(), CsGoal { minute: 40, target: 200, on_pace: true });
        // Pasado el último hito, nada.
        assert_eq!(cs_goal(40.0, 5.0, 5.0), None);
        assert_eq!(cs_goal(55.0, 5.0, 5.0), None);
    }

    #[test]
    fn team_gold_from_my_side() {
        let b: Board = [
            [Some(1250), Some(-300), None, Some(2400), Some(-850)],
            [Some(-1250), Some(300), None, Some(-2400), Some(850)],
        ];
        assert_eq!(team_diff(&b, true), Some(2500));
        assert_eq!(team_diff(&b, false), Some(-2500));
        // Sin ninguna pareja vista, sin etiqueta.
        assert_eq!(team_diff(&[[None; 5]; 2], true), None);
        // Desde la lista de jugadores: azul 600 + 1100, rojo 450 + 1100 (la jungla roja sin pareja).
        let prices: HashMap<i64, i64> = [(1055, 450), (3006, 1100), (2003, 50)].into_iter().collect();
        let players = vec![
            json!({"team": "ORDER", "items": [{"itemID": 1055, "count": 1}, {"itemID": 2003, "count": 3}]}),
            json!({"team": "ORDER", "items": [{"itemID": 3006, "count": 1}, {"itemID": 3006, "count": 1}]}),
            json!({"team": "CHAOS", "items": [{"itemID": 1055, "count": 1}]}),
            json!({"team": "CHAOS", "items": [{"itemID": 3006, "count": 1}]}),
            json!({"team": "CHAOS", "items": [{"itemID": 3006, "count": 1}]}),
        ];
        let b = board(&players, &prices, &DEFAULT_ORDER);
        assert_eq!(team_diff(&b, true), Some((600 + 2200) - (450 + 1100)));
        assert_eq!(team_diff(&b, false), Some((450 + 1100) - (600 + 2200)));
        assert_eq!(kilo(team_diff(&b, false).unwrap()), "1.2k");
    }

    #[test]
    fn next_core_item() {
        // Núcleo 6655 → 3157 → 4645 y botas 3020: primer objeto, botas y el resto.
        let seq = item_sequence(&[6655, 3157, 4645], Some(3020));
        assert_eq!(seq, [6655, 3020, 3157, 4645]);
        // Sin nada (o solo componentes y consumibles): el primer objeto del núcleo.
        assert_eq!(next_item(&seq, &[]), Some((6655, 0, 4)));
        assert_eq!(next_item(&seq, &[1056, 2003, 1001, 3340]), Some((6655, 0, 4)));
        // Con el primero: las botas (las de nivel 1 no son las botas de la build).
        assert_eq!(next_item(&seq, &[6655, 1001]), Some((3020, 1, 4)));
        assert_eq!(next_item(&seq, &[6655, 3020]), Some((3157, 2, 4)));
        // Desviado del orden: el primero que falte, con el progreso real.
        assert_eq!(next_item(&seq, &[3157, 3020]), Some((6655, 2, 4)));
        // Núcleo completo: nada que mostrar.
        assert_eq!(next_item(&seq, &[4645, 3157, 3020, 6655, 3340]), None);
        // Sin botas, sin núcleo, repetidos e ids inválidos.
        assert_eq!(item_sequence(&[3078, 6610], None), [3078, 6610]);
        assert_eq!(item_sequence(&[], Some(3047)), [3047]);
        assert_eq!(item_sequence(&[3078, 3078, 0], Some(3078)), [3078]);
        assert_eq!(next_item(&[], &[3078]), None);
        // Inventario del jugador desde la lista de la API.
        let players = json!([
            {"riotId": "otro#1", "items": [{"itemID": 3006}]},
            {"riotId": "yo#EUW", "items": [{"itemID": 6655, "count": 1}, {"itemID": 1001}]},
        ]);
        assert_eq!(inventory_of(&players, "yo#EUW"), Some(vec![6655, 1001]));
        assert_eq!(inventory_of(&players, "nadie"), None);
    }

    #[test]
    fn cs_target_cache() {
        let mut cache = None;
        // Automático sin rango propio aún: no se guarda.
        cs_target(&mut cache, "auto", None);
        assert!(cache.is_none());
        let t = cs_target(&mut cache, "auto", Some(1));
        assert_eq!(cache, Some(("auto".to_string(), t)));
        // Cambio del ajuste a mitad de partida: se recalcula.
        let fixed = cs_target(&mut cache, "diamond", Some(1));
        assert_eq!(Some(fixed), benchmark::tier_index("diamond"));
    }

    /// Localiza el marcador en capturas reales a pantalla completa. `BP_SHOTS` = lista separada
    /// por ';' de `ruta=dx,dy` (desplazamiento esperado en 1080 p, aproximado).
    /// `BP_SHOTS=... cargo test find_board_real -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn find_board_real_screenshots() {
        for item in std::env::var("BP_SHOTS").expect("BP_SHOTS").split(';') {
            let (path, exp) = item.rsplit_once('=').unwrap();
            let (ex, ey) = exp.split_once(',').unwrap();
            let (ex, ey): (f32, f32) = (ex.parse().unwrap(), ey.parse().unwrap());
            let img = image::open(path).unwrap().to_rgba8();
            let (w, h) = (img.width() as usize, img.height() as usize);
            let mut px = img.into_raw();
            for p in px.as_chunks_mut::<4>().0 {
                p.swap(0, 2);
            }
            let shot = Shot { px: &px, w, h };
            let t0 = std::time::Instant::now();
            let found = find_board(&shot, None);
            println!("{path}: {found:?} en {:?}", t0.elapsed());
            // Buscando primero cerca de la posición conocida sale lo mismo.
            let t0 = std::time::Instant::now();
            let near = find_board(&shot, Some((ex, ey)));
            println!("{path} (cerca): {near:?} en {:?}", t0.elapsed());
            assert_eq!(found, near);
            let ((ox, oy), _) = found.expect("marcador no encontrado");
            assert!((ox - ex).abs() < 4.0 && (oy - ey).abs() < 4.0, "esperado ({ex}, {ey})");
        }
    }

    #[test]
    fn align_keeps_identity_when_api_order_changes() {
        let p = |team: &str, id: &str| json!({"team": team, "riotId": id});
        let first = vec![p("ORDER", "a"), p("ORDER", "b"), p("CHAOS", "x")];
        let ids = side_ids(&first);
        let later = vec![p("CHAOS", "x"), p("ORDER", "b"), p("ORDER", "a")];
        let aligned = align(&later, Some(&ids));
        let names: Vec<&str> = aligned.iter().map(|v| v["riotId"].as_str().unwrap()).collect();
        assert_eq!(names, ["a", "b", "x"]);
    }

    #[test]
    fn assignment_follows_portraits() {
        // Retratos guardados de 5 jugadores; el marcador muestra al 0 y al 3 intercambiados.
        let t: Vec<Feature> = (0..5).map(|i| (0..64).map(|j| ((i * 7 + j * 3) % 11) as f32).collect()).collect();
        let rows = vec![t[3].clone(), t[1].clone(), t[2].clone(), t[0].clone(), t[4].clone()];
        let (perm, d) = assign(&rows, &t, &[0, 1, 2, 3, 4]);
        assert_eq!(perm, vec![3, 1, 2, 0, 4]);
        assert!(d.iter().all(|x| *x == 0.0));
        // Retratos idénticos ("?"): se mantiene el orden actual.
        let q: Vec<Feature> = vec![t[0].clone(); 5];
        assert_eq!(assign(&q, &q, &[4, 3, 2, 1, 0]).0, vec![4, 3, 2, 1, 0]);
        assert_eq!(permutations(5).len(), 120);
    }

    #[test]
    fn ranked_queues() {
        use serde_json::json;
        assert!(is_ranked_queue(&json!({"id": 420, "type": "RANKED_SOLO_5x5", "isRanked": true})));
        assert!(is_ranked_queue(&json!({"id": 440, "type": "RANKED_FLEX_SR"})));
        assert!(!is_ranked_queue(&json!({"id": 400, "type": "NORMAL", "isRanked": false})));
        assert!(!is_ranked_queue(&json!({"id": 450, "type": "ARAM_UNRANKED_5x5", "isRanked": false})));
        assert!(!is_ranked_queue(&json!(null)));
    }

    #[test]
    fn gold_vs_lane_opponent() {
        let prices: HashMap<i64, i64> = [(1055, 450), (3006, 1100), (2003, 50)].into_iter().collect();
        let players = vec![
            json!({"team": "ORDER", "position": "TOP", "items": [{"itemID": 1055, "count": 1}, {"itemID": 2003, "count": 3}]}),
            json!({"team": "ORDER", "position": "MIDDLE", "items": [{"itemID": 3006, "count": 1}]}),
            json!({"team": "CHAOS", "position": "MIDDLE", "items": [{"itemID": 1055, "count": 1}]}),
            json!({"team": "CHAOS", "position": "TOP", "items": [{"itemID": 3006, "count": 1}]}),
            json!({"team": "CHAOS", "position": "JUNGLE", "items": []}),
        ];
        // Cada fila contra la misma fila del otro lado, sin mirar roles.
        let b = board(&players, &prices, &DEFAULT_ORDER);
        assert_eq!(b[0][0], Some(600 - 450)); // fila 1: top azul vs mid rojo
        assert_eq!(b[1][0], Some(450 - 600));
        assert_eq!(b[0][1], None); // fila 2: 1100 vs 1100 = 0, sin etiqueta
        // Jungla roja sin objetos y sin nadie enfrente: sin etiqueta.
        assert_eq!(b[1][2], None);
        assert_eq!(b[0][2], None);
        // Reordenado: el top rojo sube a la fila 1 y pasa a compararse con el top azul.
        let mut order = DEFAULT_ORDER;
        order[1].swap(0, 1);
        let r = board(&players, &prices, &order);
        assert_eq!(r[0][0], Some(600 - 1100));
        assert_eq!(r[1][0], Some(1100 - 600));
        assert_eq!(r[1][1], Some(450 - 1100));
        // Memoria: el rival deja de verse (lista vacía) pero conserva sus últimos objetos.
        let mut mem = HashMap::new();
        let first = vec![json!({"team": "CHAOS", "riotId": "a#1", "items": [{"itemID": 1055, "count": 1}]})];
        remember_items(&mut mem, &first);
        let later = vec![json!({"team": "CHAOS", "riotId": "a#1", "items": []})];
        assert!(seen(&remember_items(&mut mem, &later)[0]));
        // Diferencia 0 o solo el abalorio (precio 0): sin etiqueta.
        let same = vec![
            json!({"team": "ORDER", "position": "TOP", "items": [{"itemID": 1055, "price": 450, "count": 1}]}),
            json!({"team": "CHAOS", "position": "TOP", "items": [{"itemID": 1055, "price": 450, "count": 1}]}),
            json!({"team": "ORDER", "position": "MIDDLE", "items": [{"itemID": 3340, "price": 0, "count": 1}]}),
            json!({"team": "CHAOS", "position": "MIDDLE", "items": [{"itemID": 1055, "price": 450, "count": 1}]}),
        ];
        let z = board(&same, &prices, &DEFAULT_ORDER);
        assert_eq!((z[0][0], z[1][0], z[0][1], z[1][1]), (None, None, None, None));
        assert_eq!(kilo(-850), "850");
        assert_eq!(kilo(1250), "1.2k");
        assert_eq!(kilo(12_400), "12k");
    }
}
