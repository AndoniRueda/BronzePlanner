//! Lógica sin interfaz de las funciones de la ventana (cruces de datos, limpieza de textos...),
//! separada para poder probarla.

use crate::opgg::{normalize, Counter, MetaChamp};
use serde_json::Value;
use std::collections::HashMap;

/// Tabla nombre normalizado -> id de campeón, a partir de los alias del cliente
/// ("MonkeyKing") y de su nombre en inglés ("Wukong"), que es el que usa OP.GG.
pub fn champ_lookup<'a>(aliases: impl IntoIterator<Item = (i64, &'a str)>) -> HashMap<String, i64> {
    let mut map = HashMap::new();
    for (id, alias) in aliases {
        map.insert(normalize(alias), id);
        map.insert(normalize(crate::import::english_name(alias)), id);
    }
    map
}

/// Id de cada campeón de la tier list (0 si no se reconoce el nombre).
pub fn meta_ids(meta: &[MetaChamp], lookup: &HashMap<String, i64>) -> Vec<i64> {
    meta.iter().map(|m| lookup.get(&normalize(&m.name)).copied().unwrap_or(0)).collect()
}

/// Id del campeón con ese nombre de OP.GG (en inglés, p. ej. "Wukong" o "Dr. Mundo").
pub fn champ_id_by_name<'a>(aliases: impl IntoIterator<Item = (i64, &'a str)>, name: &str) -> Option<i64> {
    if name.trim().is_empty() {
        return None;
    }
    champ_lookup(aliases).get(&normalize(name)).copied()
}

/// Filtro de rango de las builds (`Config::build_tier`) -> nombre visible.
/// "" y "emerald_plus" son lo mismo (el valor por defecto de OP.GG).
pub fn build_tier_name(tier: &str) -> &'static str {
    use crate::i18n::t;
    match tier {
        "all" => t("Todos los rangos"),
        "gold_plus" => t("Oro+"),
        "platinum_plus" => t("Platino+"),
        "diamond_plus" => t("Diamante+"),
        "master_plus" => t("Maestro+"),
        _ => t("Esmeralda+"),
    }
}

/// Sugerencias de baneo: los 3 campeones de tier 1 o 2 más baneados de la posición.
pub fn ban_suggestions(meta: &[(i64, MetaChamp)]) -> Vec<&(i64, MetaChamp)> {
    let mut strong: Vec<&(i64, MetaChamp)> = meta.iter().filter(|(_, m)| (1..=2).contains(&m.tier)).collect();
    strong.sort_by(|a, b| b.1.ban_rate.total_cmp(&a.1.ban_rate));
    strong.truncate(3);
    strong
}

/// Enfrentamientos a mostrar: primero los campeones que ha elegido el rival, luego el resto por
/// número de partidas, hasta `n`.
pub fn pick_counters<'a>(list: &'a [Counter], enemies: &[i64], n: usize) -> Vec<&'a Counter> {
    let mut out: Vec<&Counter> = list.iter().filter(|c| enemies.contains(&c.champion_id)).collect();
    out.extend(list.iter().filter(|c| !enemies.contains(&c.champion_id)));
    out.truncate(n);
    out
}

/// Grupos de jugadores que han jugado juntos: dos jugadores del mismo equipo con al menos 2
/// partidas en común entre sus últimas partidas. Devuelve Riot ID -> número de grupo (0, 1...),
/// solo para los que están en un grupo de 2 o más.
pub fn premade_groups(players: &[(String, bool, Vec<String>)]) -> HashMap<String, usize> {
    let n = players.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    for a in 0..n {
        for b in a + 1..n {
            let (pa, pb) = (&players[a], &players[b]);
            if pa.1 != pb.1 {
                continue;
            }
            let shared = pa.2.iter().filter(|m| pb.2.contains(m)).count();
            if shared >= 2 {
                let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
                parent[rb] = ra;
            }
        }
    }
    let roots: Vec<usize> = (0..n).map(|i| root(&mut parent, i)).collect();
    let mut groups: HashMap<usize, usize> = HashMap::new();
    let mut out = HashMap::new();
    for i in 0..n {
        if roots.iter().filter(|r| **r == roots[i]).count() < 2 {
            continue;
        }
        let next = groups.len();
        let g = *groups.entry(roots[i]).or_insert(next);
        out.insert(players[i].0.clone(), g);
    }
    out
}

/// Notas de la versión (Markdown sencillo) como texto plano: sin `**`, viñetas "• ", enlaces
/// reducidos a su texto y sin las líneas de sumas SHA256 / firmas `.sig`.
pub fn clean_notes(md: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in md.lines() {
        let lower = line.to_lowercase();
        if lower.contains("sha256") || lower.contains(".sig") {
            continue;
        }
        let mut l = strip_links(&line.replace("**", "")).trim_end().to_string();
        let trimmed = l.trim_start();
        if let Some(rest) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            l = format!("• {rest}");
        } else if trimmed.starts_with('#') {
            l = trimmed.trim_start_matches('#').trim().to_string();
        }
        if l.is_empty() && out.last().is_none_or(|p| p.is_empty()) {
            continue;
        }
        out.push(l);
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

/// `[texto](url)` -> `texto`.
fn strip_links(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let Some(close) = after.find("](") else { break };
        let Some(end) = after[close + 2..].find(')') else { break };
        out.push_str(&rest[..open]);
        out.push_str(&after[..close]);
        rest = &after[close + 2 + end + 1..];
    }
    out.push_str(rest);
    out
}

/// Resumen de la partida terminada (`/lol-end-of-game/v1/eog-stats-block`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Eog {
    pub win: bool,
    pub champion_id: i64,
    pub kills: i64,
    pub deaths: i64,
    pub assists: i64,
    pub cs: i64,
    pub seconds: i64,
    pub damage: i64,
    pub vision: i64,
    /// Grieta del Invocador (modo CLASSIC): solo ahí tiene sentido la tabla de CS.
    pub rift: bool,
    pub ranked: bool,
    /// Rol (índice de `benchmark`) si el cliente lo indica.
    pub role: Option<usize>,
}

impl Eog {
    pub fn cs_per_min(&self) -> f64 {
        self.cs as f64 * 60.0 / self.seconds.max(60) as f64
    }

    pub fn kda(&self) -> f64 {
        (self.kills + self.assists) as f64 / self.deaths.max(1) as f64
    }
}

pub fn parse_eog(v: &Value) -> Option<Eog> {
    let me = &v["localPlayer"];
    let st = &me["stats"];
    if !st.is_object() {
        return None;
    }
    let n = |k: &str| st[k].as_i64().or_else(|| st[k].as_f64().map(|f| f as i64)).unwrap_or(0);
    let team_win = v["teams"].as_array().into_iter().flatten().find(|t| t["isPlayerTeam"] == true).and_then(|t| t["isWinningTeam"].as_bool());
    let queue = v["queueType"].as_str().unwrap_or("");
    let role = ["selectedPosition", "detectedTeamPosition", "teamPosition", "position"]
        .iter()
        .find_map(|k| me[k].as_str().and_then(crate::benchmark::role_index));
    Some(Eog {
        win: if st.get("WIN").is_some() { n("WIN") > 0 } else { team_win.unwrap_or(false) },
        champion_id: me["championId"].as_i64().unwrap_or(0),
        kills: n("CHAMPIONS_KILLED"),
        deaths: n("NUM_DEATHS"),
        assists: n("ASSISTS"),
        cs: n("MINIONS_KILLED") + n("NEUTRAL_MINIONS_KILLED"),
        seconds: v["gameLength"].as_i64().unwrap_or(0),
        damage: n("TOTAL_DAMAGE_DEALT_TO_CHAMPIONS"),
        vision: n("VISION_SCORE"),
        rift: v["gameMode"].as_str().is_none_or(|m| m == "CLASSIC"),
        ranked: v["ranked"].as_bool().unwrap_or(false) || queue.contains("RANKED"),
        role,
    })
}

/// Maestría por campeón: id -> (nivel, puntos).
pub fn parse_mastery(v: &Value) -> HashMap<i64, (i64, i64)> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            Some((m["championId"].as_i64()?, (m["championLevel"].as_i64().unwrap_or(0), m["championPoints"].as_i64().unwrap_or(0))))
        })
        .collect()
}

/// "I".."IV" -> 1..4 (0 si no hay división).
pub fn roman(div: &str) -> i64 {
    match div {
        "I" => 1,
        "II" => 2,
        "III" => 3,
        "IV" => 4,
        _ => 0,
    }
}

/// Suma de LP y número de partidas desde `since` (segundos Unix).
pub fn net_lp_since(entries: &[crate::lp::Entry], since: u64) -> (i64, usize) {
    entries.iter().filter(|e| e.time >= since).fold((0, 0), |(lp, n), e| (lp + e.delta, n + 1))
}

/// Segundos Unix de la medianoche local de hoy.
pub fn local_midnight() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    // SAFETY: GetLocalTime solo escribe en la estructura que se le pasa.
    let t = unsafe {
        let mut t: windows_sys::Win32::Foundation::SYSTEMTIME = std::mem::zeroed();
        windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t);
        t
    };
    let since = t.wHour as u64 * 3600 + t.wMinute as u64 * 60 + t.wSecond as u64;
    now.saturating_sub(since)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(name: &str, tier: i64, ban: f64) -> MetaChamp {
        MetaChamp { name: name.into(), tier, rank: 1, win_rate: 0.5, pick_rate: 0.1, ban_rate: ban }
    }

    #[test]
    fn meta_names_to_ids() {
        let lookup = champ_lookup([(62, "MonkeyKing"), (36, "DrMundo"), (888, "Renata"), (20, "Nunu"), (1, "Annie")]);
        let list = [meta("Wukong", 1, 0.0), meta("Dr. Mundo", 2, 0.0), meta("Renata Glasc", 3, 0.0), meta("Nunu & Willump", 3, 0.0), meta("Annie", 4, 0.0), meta("Nadie", 5, 0.0)];
        assert_eq!(meta_ids(&list, &lookup), vec![62, 36, 888, 20, 1, 0]);
    }

    #[test]
    fn champ_by_english_name() {
        let aliases = [(62, "MonkeyKing"), (36, "DrMundo"), (238, "Zed")];
        assert_eq!(champ_id_by_name(aliases, "Zed"), Some(238));
        assert_eq!(champ_id_by_name(aliases, "Wukong"), Some(62));
        assert_eq!(champ_id_by_name(aliases, "Dr. Mundo"), Some(36));
        assert_eq!(champ_id_by_name(aliases, ""), None);
        assert_eq!(champ_id_by_name(aliases, "Nadie"), None);
    }

    #[test]
    fn build_tier_names() {
        crate::i18n::set("es");
        assert_eq!(build_tier_name(""), "Esmeralda+");
        assert_eq!(build_tier_name("emerald_plus"), "Esmeralda+");
        assert_eq!(build_tier_name("diamond_plus"), "Diamante+");
        assert_eq!(build_tier_name("all"), "Todos los rangos");
        // Todos los filtros de OP.GG tienen nombre propio.
        for t in crate::opgg::BUILD_TIERS {
            assert!(!build_tier_name(t).is_empty());
        }
    }

    #[test]
    fn bans_are_strong_and_most_banned() {
        let list: Vec<(i64, MetaChamp)> = vec![
            (1, meta("a", 1, 0.10)),
            (2, meta("b", 3, 0.50)),
            (3, meta("c", 2, 0.30)),
            (4, meta("d", 1, 0.05)),
            (5, meta("e", 2, 0.20)),
            (6, meta("f", 0, 0.90)),
        ];
        let ids: Vec<i64> = ban_suggestions(&list).iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, vec![3, 5, 1]);
        assert!(ban_suggestions(&[]).is_empty());
    }

    #[test]
    fn counters_enemy_first() {
        let c = |id, play| Counter { champion_id: id, my_win_rate: 0.5, play };
        let list = [c(1, 900), c(2, 800), c(3, 700), c(4, 600), c(5, 500), c(6, 400), c(7, 300)];
        let ids: Vec<i64> = pick_counters(&list, &[7, 2], 5).iter().map(|c| c.champion_id).collect();
        assert_eq!(ids, vec![2, 7, 1, 3, 4]);
    }

    #[test]
    fn premades() {
        let p = |id: &str, blue, m: &[&str]| (id.to_string(), blue, m.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let players = [
            p("a", true, &["1", "2", "3"]),
            p("b", true, &["2", "3", "9"]),
            p("c", true, &["3", "4"]),
            p("d", true, &["4", "5", "6"]),
            p("e", true, &["5", "6"]),
            p("f", false, &["1", "2"]),
            p("g", false, &["7"]),
        ];
        let g = premade_groups(&players);
        assert_eq!(g.get("a"), g.get("b"));
        assert_eq!(g.get("d"), g.get("e"));
        assert_ne!(g.get("a"), g.get("d"));
        assert_eq!((g["a"], g["d"]), (0, 1));
        // 1 partida en común no basta, ni compartir partidas con el otro equipo.
        assert!(!g.contains_key("c") && !g.contains_key("f") && !g.contains_key("g"));
    }

    #[test]
    fn notes_as_plain_text() {
        let md = "## Novedades\r\n\r\n- **Historial de LP** en el perfil\r\n* Ver [la web](https://x.y/z) y [otra](u)\r\n\r\n\r\nSHA256: abcd\r\nFirma: bronzeplanner.exe.sig\r\n";
        assert_eq!(clean_notes(md), "Novedades\n\n• Historial de LP en el perfil\n• Ver la web y otra");
        assert_eq!(strip_links("sin [enlace"), "sin [enlace");
    }

    #[test]
    fn end_of_game_block() {
        let v = serde_json::json!({
            "gameLength": 1800, "gameMode": "CLASSIC", "queueType": "RANKED_SOLO_5x5",
            "localPlayer": {"championId": 103, "detectedTeamPosition": "MIDDLE", "stats": {
                "CHAMPIONS_KILLED": 7, "NUM_DEATHS": 2, "ASSISTS": 5, "MINIONS_KILLED": 180, "NEUTRAL_MINIONS_KILLED": 15,
                "TOTAL_DAMAGE_DEALT_TO_CHAMPIONS": 24043, "VISION_SCORE": 21, "WIN": 1}},
            "teams": [{"isPlayerTeam": true, "isWinningTeam": true}]
        });
        let e = parse_eog(&v).unwrap();
        assert!(e.win && e.rift && e.ranked);
        assert_eq!((e.kills, e.deaths, e.assists, e.cs, e.damage, e.vision, e.role), (7, 2, 5, 195, 24043, 21, Some(2)));
        assert!((e.cs_per_min() - 6.5).abs() < 1e-9);
        assert_eq!(e.kda(), 6.0);
        let lose = serde_json::json!({"gameMode": "ARAM", "localPlayer": {"stats": {"LOSE": 1}},
            "teams": [{"isPlayerTeam": true, "isWinningTeam": false}]});
        let e = parse_eog(&lose).unwrap();
        assert!(!e.win && !e.rift && !e.ranked);
        assert!(parse_eog(&serde_json::json!({})).is_none());
    }

    #[test]
    fn mastery_and_lp() {
        let m = parse_mastery(&serde_json::json!([{"championId": 103, "championLevel": 7, "championPoints": 123456}, {"x": 1}]));
        assert_eq!(m.get(&103), Some(&(7, 123456)));
        assert_eq!(m.len(), 1);
        assert_eq!((roman("I"), roman("IV"), roman("")), (1, 4, 0));
        let st = crate::lp::Standing { tier: "GOLD".into(), division: "I".into(), lp: 10, wins: 1, losses: 1 };
        let e = |time, delta| crate::lp::Entry { time, queue: "RANKED_SOLO_5x5".into(), win: delta > 0, delta, after: st.clone() };
        assert_eq!(net_lp_since(&[e(300, 20), e(200, -15), e(50, 30)], 100), (5, 2));
    }
}
