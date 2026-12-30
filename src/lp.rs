//! Historial de LP: el proceso de fondo mira cada minuto las clasificatorias del cliente y, cuando
//! cambia el número de partidas jugadas, apunta cuántos LP se ganaron o perdieron. Solo datos
//! propios y oficiales; se guardan en `lp.json` (últimas 200 partidas).

use crate::log::data_dir;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MAX_ENTRIES: usize = 200;
const QUEUES: [&str; 2] = ["RANKED_SOLO_5x5", "RANKED_FLEX_SR"];
const TIERS: [&str; 10] =
    ["IRON", "BRONZE", "SILVER", "GOLD", "PLATINUM", "EMERALD", "DIAMOND", "MASTER", "GRANDMASTER", "CHALLENGER"];

/// Estado de una cola en un momento dado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    pub tier: String,
    /// I..IV (vacío en Maestro o superior).
    pub division: String,
    pub lp: i64,
    pub wins: i64,
    pub losses: i64,
}

/// Una partida clasificatoria terminada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// Segundos desde 1970 (UTC).
    pub time: u64,
    pub queue: String,
    pub win: bool,
    /// LP ganados (+) o perdidos (−), contando los cambios de división.
    pub delta: i64,
    /// Rango tras la partida.
    pub after: Standing,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct File {
    last: Vec<(String, Standing)>,
    entries: Vec<Entry>,
}

fn path() -> std::path::PathBuf {
    data_dir().join("lp.json")
}

fn load() -> File {
    std::fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn save(f: &File) {
    if let Ok(s) = serde_json::to_string(f) {
        let tmp = path().with_extension("json.tmp");
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(&tmp, path());
        }
    }
}

/// Partidas registradas, la más reciente primero.
pub fn history() -> Vec<Entry> {
    let mut e = load().entries;
    e.reverse();
    e
}

/// Puntos en una escala continua (para restar LP a través de divisiones y tiers).
fn ladder(s: &Standing) -> Option<i64> {
    let tier = TIERS.iter().position(|t| *t == s.tier)? as i64;
    if tier >= 7 {
        // Maestro o superior: no hay divisiones, los LP se acumulan.
        return Some(7 * 400 + s.lp);
    }
    let div = match s.division.as_str() {
        "IV" => 0,
        "III" => 1,
        "II" => 2,
        "I" => 3,
        _ => return None,
    };
    Some(tier * 400 + div * 100 + s.lp)
}

fn standings(stats: &Value) -> Vec<(String, Standing)> {
    stats["queues"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|q| {
            let queue = q["queueType"].as_str()?;
            if !QUEUES.contains(&queue) {
                return None;
            }
            let tier = q["tier"].as_str().unwrap_or("");
            if tier.is_empty() || tier == "NONE" {
                return None;
            }
            Some((
                queue.to_string(),
                Standing {
                    tier: tier.to_string(),
                    division: q["division"].as_str().filter(|d| *d != "NA").unwrap_or("").to_string(),
                    lp: q["leaguePoints"].as_i64().unwrap_or(0),
                    wins: q["wins"].as_i64().unwrap_or(0),
                    losses: q["losses"].as_i64().unwrap_or(0),
                },
            ))
        })
        .collect()
}

/// Compara la foto anterior con la nueva y añade una entrada por cada cola con una partida más.
fn update(file: &mut File, now: Vec<(String, Standing)>, time: u64) -> bool {
    let mut changed = false;
    for (queue, after) in &now {
        let before = file.last.iter().find(|(q, _)| q == queue).map(|(_, s)| s.clone());
        if let Some(before) = before {
            let played = (after.wins + after.losses) - (before.wins + before.losses);
            // Exactamente una partida nueva: con más (o menos, nueva temporada) no se sabe repartir.
            if played == 1 {
                let delta = match (ladder(&before), ladder(after)) {
                    (Some(b), Some(a)) => a - b,
                    _ => after.lp - before.lp,
                };
                file.entries.push(Entry { time, queue: queue.clone(), win: after.wins > before.wins, delta, after: after.clone() });
                changed = true;
            }
            if before != *after {
                changed = true;
            }
        } else {
            changed = true;
        }
    }
    if changed {
        file.last = now;
        let excess = file.entries.len().saturating_sub(MAX_ENTRIES);
        file.entries.drain(..excess);
    }
    changed
}

/// Hilo del proceso de fondo. Solo hace algo con el cliente abierto (una petición por minuto).
pub fn run() {
    loop {
        if let Some((port, pw)) = crate::lcu::read_lockfile() {
            if let Ok(stats) = crate::lcu::Lcu::new(port, &pw).and_then(|l| l.get("/lol-ranked/v1/current-ranked-stats")) {
                let now = standings(&stats);
                if !now.is_empty() {
                    let mut file = load();
                    let time = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
                    if update(&mut file, now, time) {
                        save(&file);
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_secs(60));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(tier: &str, div: &str, lp: i64, w: i64, l: i64) -> Standing {
        Standing { tier: tier.into(), division: div.into(), lp, wins: w, losses: l }
    }

    #[test]
    fn records_wins_losses_and_promotions() {
        let mut f = File::default();
        let q = "RANKED_SOLO_5x5".to_string();
        assert!(update(&mut f, vec![(q.clone(), st("GOLD", "II", 80, 10, 10))], 1));
        assert!(f.entries.is_empty(), "la primera foto no es una partida");
        // Victoria con ascenso de división: 80 -> II, 5 en I = +25.
        update(&mut f, vec![(q.clone(), st("GOLD", "I", 5, 11, 10))], 2);
        assert_eq!(f.entries.last().map(|e| (e.win, e.delta)), Some((true, 25)));
        // Derrota.
        update(&mut f, vec![(q.clone(), st("GOLD", "I", 0, 11, 11))], 3);
        assert_eq!(f.entries.last().map(|e| (e.win, e.delta)), Some((false, -5)));
        // Sin cambios: nada nuevo.
        assert!(!update(&mut f, vec![(q.clone(), st("GOLD", "I", 0, 11, 11))], 4));
        // Dos partidas de golpe (app cerrada): no se inventa el reparto.
        update(&mut f, vec![(q, st("GOLD", "I", 40, 13, 11))], 5);
        assert_eq!(f.entries.len(), 2);
    }

    #[test]
    fn parses_ranked_stats() {
        let v: Value = serde_json::json!({"queues": [
            {"queueType": "RANKED_SOLO_5x5", "tier": "MASTER", "division": "NA", "leaguePoints": 120, "wins": 50, "losses": 40},
            {"queueType": "RANKED_FLEX_SR", "tier": "", "division": "NA"},
            {"queueType": "CHERRY", "tier": "GOLD", "division": "I"}
        ]});
        let s = standings(&v);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].1.division, "");
        assert_eq!(ladder(&s[0].1), Some(7 * 400 + 120));
    }
}
