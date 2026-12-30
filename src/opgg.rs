//! Cliente del servidor MCP público de OP.GG (JSON-RPC sobre HTTP).

use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

const ENDPOINT: &str = "https://mcp-api.op.gg/mcp";
/// Rangos adicionales de los que se sacan alternativas de objetos.
const EXTRA_TIERS: [&str; 2] = ["platinum_plus", "diamond_plus"];
const CLIENT_APP: &str = concat!("BronzePlanner/", env!("CARGO_PKG_VERSION"));
/// Filtros de rango que acepta OP.GG para las builds ("" = su valor por defecto, Esmeralda+).
pub const BUILD_TIERS: [&str; 6] = ["all", "gold_plus", "platinum_plus", "emerald_plus", "diamond_plus", "master_plus"];

#[derive(Debug, Clone, Default)]
pub struct Build {
    pub primary_style: i64,
    pub sub_style: i64,
    /// 4 primarias + 2 secundarias + 3 fragmentos, en el orden que espera el cliente.
    pub perks: Vec<i64>,
    pub starters: Vec<i64>,
    pub boots: Vec<i64>,
    pub core: Vec<i64>,
    /// Opciones de 4º, 5º y 6º legendario por popularidad (pueden repetir objetos del núcleo).
    pub fourth: Vec<i64>,
    pub fifth: Vec<i64>,
    pub sixth: Vec<i64>,
    /// "Últimos objetos comprados": de aquí sale la mejora de support más popular.
    pub last: Vec<i64>,
    /// Hechizos de invocador recomendados (p. ej. [4, 14]).
    pub spells: Vec<i64>,
    /// Orden de subida nivel a nivel, p. ej. ["Q","E","W","Q",...].
    pub skill_order: Vec<String>,
    /// Fiabilidad de los datos: estadísticas del campeón en esa posición y del núcleo de objetos.
    pub stats: BuildStats,
    /// Campeones contra los que este gana (más partidas primero) y los que le ganan a él.
    pub strong_against: Vec<Counter>,
    pub weak_against: Vec<Counter>,
}

/// Estadísticas de OP.GG del campeón en una posición. Tasas entre 0 y 1.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuildStats {
    pub play: i64,
    pub win_rate: f64,
    pub pick_rate: f64,
    pub ban_rate: f64,
    /// Tier de OP.GG (1 = OP ... 5 = débil) y puesto en la posición.
    pub tier: i64,
    pub rank: i64,
    /// Partidas y tasa de victoria con el núcleo de objetos recomendado.
    pub core_play: i64,
    pub core_win_rate: f64,
}

/// Enfrentamiento: `my_win_rate` es la tasa de victoria del campeón analizado contra `champion_id`.
#[derive(Debug, Clone, PartialEq)]
pub struct Counter {
    pub champion_id: i64,
    pub my_win_rate: f64,
    pub play: i64,
}

/// Campeón de la tier list de una posición.
#[derive(Debug, Clone, PartialEq)]
pub struct MetaChamp {
    /// Nombre en inglés de OP.GG (comparar con `normalize`).
    pub name: String,
    pub tier: i64,
    pub rank: i64,
    pub win_rate: f64,
    pub pick_rate: f64,
    pub ban_rate: f64,
}

#[derive(Clone)]
pub struct OpGg {
    agent: ureq::Agent,
}

impl OpGg {
    pub fn new() -> Result<Self, String> {
        let tls = native_tls::TlsConnector::new().map_err(|e| e.to_string())?;
        let agent = ureq::AgentBuilder::new()
            .tls_connector(Arc::new(tls))
            .timeout(Duration::from_secs(15))
            .user_agent(CLIENT_APP)
            .build();
        Ok(Self { agent })
    }

    fn call_tool(&self, name: &str, mut args: Value) -> Result<Value, String> {
        args["client_app"] = json!(CLIENT_APP);
        let body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": name, "arguments": args },
        });
        let resp = self
            .agent
            .post(ENDPOINT)
            .set("Content-Type", "application/json")
            .set("Accept", "application/json, text/event-stream")
            .send_string(&body.to_string())
            .map_err(|e| format!("OP.GG: {e}"))?
            .into_string()
            .map_err(|e| format!("OP.GG: {e}"))?;
        let v: Value = serde_json::from_str(&resp).map_err(|e| format!("OP.GG respuesta no JSON: {e}"))?;
        if let Some(err) = v.get("error") {
            return Err(format!("OP.GG error: {}", err["message"].as_str().unwrap_or("desconocido")));
        }
        let text = v["result"]["content"][0]["text"].as_str().ok_or("OP.GG: respuesta sin contenido")?;
        if v["result"]["isError"].as_bool() == Some(true) {
            return Err(format!("OP.GG error: {text}"));
        }
        // Casi todas las herramientas responden en su formato de objetos; algunas, en JSON.
        if text.trim_start().starts_with('{') {
            return serde_json::from_str(text).map_err(|e| format!("OP.GG formato inesperado: {e}"));
        }
        crate::pyobj::parse(text).map_err(|e| format!("OP.GG formato inesperado: {e}"))
    }

    /// `champion`: alias interno (p. ej. "MonkeyKing"); `position`: top|jungle|mid|adc|support;
    /// `mode`: ranked|aram|urf|nexus_blitz.
    /// `tier`: rangos de los que salen los datos ("" = el de OP.GG por defecto, Esmeralda+; si no,
    /// uno de `BUILD_TIERS`).
    pub fn build(&self, champion: &str, position: &str, mode: &str, tier: &str) -> Result<Build, String> {
        // OP.GG solo da 3 objetos por lista; otro rango aporta alternativas distintas.
        // Se pide en paralelo para no añadir latencia; si falla, se ignora.
        let (main, extras) = std::thread::scope(|s| {
            let handles: Vec<_> =
                EXTRA_TIERS.iter().map(|t| s.spawn(move || self.extra_items(champion, position, mode, t))).collect();
            let main = self.main_build(champion, position, mode, tier);
            (main, handles.into_iter().filter_map(|h| h.join().ok().and_then(Result::ok)).collect::<Vec<_>>())
        });
        let mut b = main?;
        for v in extras {
            let d = &v["data"];
            merge(&mut b.fourth, first_ids(&d["fourth_items"]));
            merge(&mut b.fifth, first_ids(&d["fifth_items"]));
            merge(&mut b.sixth, first_ids(&d["sixth_items"]));
        }
        Ok(b)
    }

    fn extra_items(&self, champion: &str, position: &str, mode: &str, tier: &str) -> Result<Value, String> {
        self.call_tool(
            "lol_get_champion_analysis",
            json!({
                "champion": champion.to_uppercase(),
                "position": position,
                "game_mode": mode,
                "tier": tier,
                "desired_output_fields": [
                    "data.fourth_items[].{ids[]}",
                    "data.fifth_items[].{ids[]}",
                    "data.sixth_items[].{ids[]}",
                ],
            }),
        )
    }

    fn main_build(&self, champion: &str, position: &str, mode: &str, tier: &str) -> Result<Build, String> {
        let mut args = json!({
                "champion": champion.to_uppercase(),
                "position": position,
                "game_mode": mode,
                "desired_output_fields": [
                    "data.runes.{primary_page_id,primary_rune_ids[],secondary_page_id,secondary_rune_ids[],stat_mod_ids[]}",
                    "data.starter_items.{ids[]}",
                    "data.boots.{ids[]}",
                    "data.core_items.{ids[]}",
                    "data.fourth_items[].{ids[]}",
                    "data.fifth_items[].{ids[]}",
                    "data.sixth_items[].{ids[]}",
                    "data.last_items[].{ids[]}",
                    "data.skill_masteries.builds[].{order[]}",
                    "data.summoner_spells.{ids[]}",
                    "data.summary.average_stats.{play,win_rate,pick_rate,ban_rate,tier,rank}",
                    "data.core_items.{play,win}",
                    "data.strong_counters[].{champion_id,my_win_rate,play}",
                    "data.weak_counters[].{champion_id,my_win_rate,play}",
                ],
        });
        if BUILD_TIERS.contains(&tier) {
            args["tier"] = json!(tier);
        }
        let v = self.call_tool("lol_get_champion_analysis", args)?;
        let d = &v["data"];
        let r = &d["runes"];
        let avg = &d["summary"]["average_stats"];
        let core_play = d["core_items"]["play"].as_i64().unwrap_or(0);
        let stats = BuildStats {
            play: avg["play"].as_i64().unwrap_or(0),
            win_rate: avg["win_rate"].as_f64().unwrap_or(0.0),
            pick_rate: avg["pick_rate"].as_f64().unwrap_or(0.0),
            ban_rate: avg["ban_rate"].as_f64().unwrap_or(0.0),
            tier: avg["tier"].as_i64().unwrap_or(0),
            rank: avg["rank"].as_i64().unwrap_or(0),
            core_play,
            core_win_rate: if core_play > 0 {
                d["core_items"]["win"].as_i64().unwrap_or(0) as f64 / core_play as f64
            } else {
                0.0
            },
        };
        let mut perks = ints(&r["primary_rune_ids"]);
        perks.extend(ints(&r["secondary_rune_ids"]));
        perks.extend(ints(&r["stat_mod_ids"]));
        let b = Build {
            primary_style: r["primary_page_id"].as_i64().unwrap_or(0),
            sub_style: r["secondary_page_id"].as_i64().unwrap_or(0),
            perks,
            starters: ints(&d["starter_items"]["ids"]),
            boots: ints(&d["boots"]["ids"]),
            core: ints(&d["core_items"]["ids"]),
            fourth: first_ids(&d["fourth_items"]),
            fifth: first_ids(&d["fifth_items"]),
            sixth: first_ids(&d["sixth_items"]),
            last: first_ids(&d["last_items"]),
            spells: ints(&d["summoner_spells"]["ids"]),
            skill_order: d["skill_masteries"]["builds"][0]["order"]
                .as_array()
                .map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect())
                .unwrap_or_default(),
            stats,
            strong_against: counters(&d["strong_counters"]),
            weak_against: counters(&d["weak_counters"]),
        };
        if b.perks.len() != 9 || b.primary_style == 0 || b.sub_style == 0 {
            return Err(crate::i18n::tf("OP.GG no tiene datos suficientes para {} {} ({})", &[&champion, &position, &mode]));
        }
        Ok(b)
    }

    /// Tabla (nombre normalizado, posición, % de partidas en esa posición) para deducir
    /// la posición en partidas sin rol asignado.
    /// Build y consejo de OP.GG para `champion` contra `opponent` en una línea (alias internos).
    pub fn matchup(&self, champion: &str, opponent: &str, position: &str) -> Result<Matchup, String> {
        let v = self.call_tool(
            "lol_get_lane_matchup_guide",
            json!({
                "my_champion": champion.to_uppercase(),
                "opponent_champion": opponent.to_uppercase(),
                "position": position,
            }),
        )?;
        parse_matchup(&v["data"])
            .ok_or_else(|| crate::i18n::tf("OP.GG no tiene datos suficientes para {} {} ({})", &[&champion, &opponent, &position]))
    }

    /// Tier list de una posición (top|jungle|mid|adc|support), en el orden de OP.GG.
    pub fn tier_list(&self, position: &str) -> Result<Vec<MetaChamp>, String> {
        let v = self.call_tool(
            "lol_list_lane_meta_champions",
            json!({
                "position": position,
                "desired_output_fields": [format!("data.positions.{position}[].{{champion,tier,rank,win_rate,pick_rate,ban_rate,is_rip}}")],
            }),
        )?;
        Ok(v["data"]["positions"][position]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|e| e["is_rip"].as_bool() != Some(true))
            .filter_map(|e| {
                Some(MetaChamp {
                    name: e["champion"].as_str()?.to_string(),
                    tier: e["tier"].as_i64().unwrap_or(0),
                    rank: e["rank"].as_i64().unwrap_or(0),
                    win_rate: e["win_rate"].as_f64().unwrap_or(0.0),
                    pick_rate: e["pick_rate"].as_f64().unwrap_or(0.0),
                    ban_rate: e["ban_rate"].as_f64().unwrap_or(0.0),
                })
            })
            .collect())
    }

    pub fn lane_meta(&self) -> Result<Vec<(String, String, f64)>, String> {
        let lanes = ["top", "jungle", "mid", "adc", "support"];
        let fields: Vec<String> = lanes.iter().map(|l| format!("data.positions.{l}[].{{champion,role_rate}}")).collect();
        let v = self.call_tool(
            "lol_list_lane_meta_champions",
            json!({ "position": "all", "desired_output_fields": fields }),
        )?;
        let mut out = Vec::new();
        for lane in lanes {
            for e in v["data"]["positions"][lane].as_array().into_iter().flatten() {
                if let Some(name) = e["champion"].as_str() {
                    out.push((normalize(name), lane.to_string(), e["role_rate"].as_f64().unwrap_or(0.0)));
                }
            }
        }
        Ok(out)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Profile {
    pub game_name: String,
    pub tag_line: String,
    pub level: i64,
    /// Clasificatoria en solitario: (tier, división, LP, victorias, derrotas, en racha).
    pub solo: Option<Rank>,
    pub flex: Option<Rank>,
    /// Campeones más jugados en ranked: (id, nombre, partidas, victorias).
    pub champions: Vec<(i64, String, i64, i64)>,
    /// Rango final de la temporada anterior (tier, división).
    pub prev_season: Option<(String, i64)>,
}

#[derive(Debug, Clone, Default)]
pub struct Rank {
    pub tier: String,
    pub division: i64,
    pub lp: i64,
    pub wins: i64,
    pub losses: i64,
    pub hot_streak: bool,
}

impl Rank {
    pub fn winrate(&self) -> f64 {
        let total = self.wins + self.losses;
        if total == 0 { 0.0 } else { self.wins as f64 * 100.0 / total as f64 }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Match {
    /// Identificador y fecha de OP.GG (necesarios para pedir el detalle).
    pub id: String,
    pub created_at: String,
    pub game_type: String,
    pub duration_s: i64,
    pub champion_id: i64,
    pub items: Vec<i64>,
    pub spells: Vec<i64>,
    pub kills: i64,
    pub deaths: i64,
    pub assists: i64,
    pub cs: i64,
    pub win: bool,
}

impl OpGg {
    /// Perfil por Riot ID. `region`: código de OP.GG (EUW, NA, KR...).
    pub fn profile(&self, game_name: &str, tag_line: &str, region: &str) -> Result<Profile, String> {
        let v = self.call_tool(
            "lol_get_summoner_profile",
            json!({
                "game_name": game_name,
                "tag_line": tag_line,
                "region": region,
                "desired_output_fields": [
                    "data.summoner.{game_name,tagline,level}",
                    "data.summoner.league_stats[].{game_type,win,lose,is_hot_streak}",
                    "data.summoner.league_stats[].tier_info.{tier,division,lp}",
                    "data.summoner.ranked_most_champions.my_champion_stats[].{id,champion_name,play,win}",
                    "data.summoner.previous_seasons[].tier_info.{tier,division}",
                ],
            }),
        )?;
        let s = &v["data"]["summoner"];
        let rank = |kind: &str| {
            s["league_stats"].as_array()?.iter().find(|l| l["game_type"] == kind).and_then(|l| {
                Some(Rank {
                    tier: l["tier_info"]["tier"].as_str()?.to_string(),
                    division: l["tier_info"]["division"].as_i64().unwrap_or(0),
                    lp: l["tier_info"]["lp"].as_i64().unwrap_or(0),
                    wins: l["win"].as_i64().unwrap_or(0),
                    losses: l["lose"].as_i64().unwrap_or(0),
                    hot_streak: l["is_hot_streak"].as_bool().unwrap_or(false),
                })
            })
        };
        Ok(Profile {
            game_name: s["game_name"].as_str().unwrap_or(game_name).to_string(),
            tag_line: s["tagline"].as_str().unwrap_or(tag_line).to_string(),
            level: s["level"].as_i64().unwrap_or(0),
            solo: rank("SOLORANKED"),
            flex: rank("FLEXRANKED"),
            champions: s["ranked_most_champions"]["my_champion_stats"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|c| {
                    (
                        c["id"].as_i64().unwrap_or(0),
                        c["champion_name"].as_str().unwrap_or("").to_string(),
                        c["play"].as_i64().unwrap_or(0),
                        c["win"].as_i64().unwrap_or(0),
                    )
                })
                .collect(),
            prev_season: s["previous_seasons"][0]["tier_info"]["tier"]
                .as_str()
                .map(|t| (t.to_string(), s["previous_seasons"][0]["tier_info"]["division"].as_i64().unwrap_or(0))),
        })
    }

    /// Últimas partidas del jugador (solo sus propios datos en cada partida).
    pub fn matches(&self, game_name: &str, tag_line: &str, region: &str, limit: u32) -> Result<Vec<Match>, String> {
        let v = self.call_tool(
            "lol_list_summoner_matches",
            json!({
                "game_name": game_name,
                "tag_line": tag_line,
                "region": region,
                "limit": limit,
                "desired_output_fields": [
                    "data.game_history[].{id,created_at,game_length_second,game_type}",
                    "data.game_history[].participants[].{champion_id,items[],spells[]}",
                    "data.game_history[].participants[].stats.{kill,death,assist,result,minion_kill,neutral_minion_kill}",
                ],
            }),
        )?;
        Ok(v["data"]["game_history"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|g| {
                let p = &g["participants"][0];
                let st = &p["stats"];
                Some(Match {
                    id: g["id"].as_str()?.to_string(),
                    created_at: g["created_at"].as_str().unwrap_or("").to_string(),
                    game_type: g["game_type"].as_str().unwrap_or("").to_string(),
                    duration_s: g["game_length_second"].as_i64().unwrap_or(0),
                    champion_id: p["champion_id"].as_i64()?,
                    items: ints(&p["items"]),
                    spells: ints(&p["spells"]),
                    kills: st["kill"].as_i64().unwrap_or(0),
                    deaths: st["death"].as_i64().unwrap_or(0),
                    assists: st["assist"].as_i64().unwrap_or(0),
                    cs: st["minion_kill"].as_i64().unwrap_or(0) + st["neutral_minion_kill"].as_i64().unwrap_or(0),
                    win: st["result"] == "WIN",
                })
            })
            .collect())
    }
}

#[derive(Debug, Clone, Default)]
pub struct GameDetail {
    pub game_type: String,
    pub duration_s: i64,
    /// Rango medio de la partida (tier, división).
    pub avg_tier: Option<(String, i64)>,
    pub teams: Vec<TeamDetail>,
}

#[derive(Debug, Clone, Default)]
pub struct TeamDetail {
    pub blue: bool,
    pub win: bool,
    pub kills: i64,
    pub gold: i64,
    pub players: Vec<PlayerDetail>,
}

#[derive(Debug, Clone, Default)]
pub struct PlayerDetail {
    pub game_name: String,
    pub tag_line: String,
    pub champion_id: i64,
    pub level: i64,
    pub items: Vec<i64>,
    pub spells: Vec<i64>,
    pub keystone: i64,
    pub sub_style: i64,
    pub kills: i64,
    pub deaths: i64,
    pub assists: i64,
    pub damage: i64,
    pub gold: i64,
    pub cs: i64,
    pub wards: i64,
    /// OP Score de OP.GG (0-10) y su puesto entre los 10 jugadores.
    pub op_score: f64,
    pub op_rank: i64,
}

impl PlayerDetail {
    pub fn kda(&self) -> f64 {
        (self.kills + self.assists) as f64 / self.deaths.max(1) as f64
    }
}

impl OpGg {
    /// Detalle de una partida del historial (los 10 jugadores).
    pub fn game_detail(&self, region: &str, game_id: &str, created_at: &str) -> Result<GameDetail, String> {
        let v = self.call_tool(
            "lol_get_summoner_game_detail",
            json!({
                "region": region,
                "game_id": game_id,
                "created_at": created_at,
                "desired_output_fields": [
                    "data.game_detail.{game_length_second,game_type}",
                    "data.game_detail.average_tier_info.{tier,division}",
                    "data.game_detail.teams[].{key}",
                    "data.game_detail.teams[].game_stat.{is_win,champion_kill,gold_earned}",
                    "data.game_detail.teams[].participants[].{champion_id,items[],spells[]}",
                    "data.game_detail.teams[].participants[].summoner.{game_name,tagline}",
                    "data.game_detail.teams[].participants[].rune.{primary_rune_id,secondary_page_id}",
                    "data.game_detail.teams[].participants[].stats.{kill,death,assist,champion_level,total_damage_dealt_to_champions,gold_earned,minion_kill,neutral_minion_kill,ward_place,op_score,op_score_rank}",
                ],
            }),
        )?;
        let g = &v["data"]["game_detail"];
        let teams = g["teams"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|t| TeamDetail {
                blue: t["key"] == "BLUE",
                win: t["game_stat"]["is_win"].as_bool().unwrap_or(false),
                kills: t["game_stat"]["champion_kill"].as_i64().unwrap_or(0),
                gold: t["game_stat"]["gold_earned"].as_i64().unwrap_or(0),
                players: t["participants"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|p| {
                        let st = &p["stats"];
                        let n = |k: &str| st[k].as_i64().unwrap_or(0);
                        PlayerDetail {
                            game_name: p["summoner"]["game_name"].as_str().unwrap_or("").to_string(),
                            tag_line: p["summoner"]["tagline"].as_str().unwrap_or("").to_string(),
                            champion_id: p["champion_id"].as_i64().unwrap_or(0),
                            level: n("champion_level"),
                            items: ints(&p["items"]),
                            spells: ints(&p["spells"]),
                            keystone: p["rune"]["primary_rune_id"].as_i64().unwrap_or(0),
                            sub_style: p["rune"]["secondary_page_id"].as_i64().unwrap_or(0),
                            kills: n("kill"),
                            deaths: n("death"),
                            assists: n("assist"),
                            damage: n("total_damage_dealt_to_champions"),
                            gold: n("gold_earned"),
                            cs: n("minion_kill") + n("neutral_minion_kill"),
                            wards: n("ward_place"),
                            op_score: st["op_score"].as_f64().unwrap_or(0.0),
                            op_rank: n("op_score_rank"),
                        }
                    })
                    .collect(),
            })
            .collect::<Vec<_>>();
        if teams.is_empty() {
            return Err(crate::i18n::t("OP.GG no tiene el detalle de esta partida").into());
        }
        Ok(GameDetail {
            game_type: g["game_type"].as_str().unwrap_or("").to_string(),
            duration_s: g["game_length_second"].as_i64().unwrap_or(0),
            avg_tier: g["average_tier_info"]["tier"]
                .as_str()
                .map(|t| (t.to_string(), g["average_tier_info"]["division"].as_i64().unwrap_or(0))),
            teams,
        })
    }
}

/// Segundos transcurridos desde una fecha ISO-8601 con zona ("2026-10-17T01:53:14+09:00").
pub fn seconds_since(iso: &str) -> Option<i64> {
    let (date, rest) = iso.split_once('T')?;
    let mut d = date.split('-').map(|x| x.parse::<i64>().ok());
    let (y, m, day) = (d.next()??, d.next()??, d.next()??);
    let time = &rest[..8.min(rest.len())];
    let mut t = time.split(':').map(|x| x.parse::<i64>().ok());
    let (hh, mm, ss) = (t.next()??, t.next()??, t.next()??);
    let tz = &rest[8.min(rest.len())..];
    let offset = if tz.len() >= 6 {
        let sign = if tz.starts_with('-') { -1 } else { 1 };
        sign * (tz[1..3].parse::<i64>().ok()? * 3600 + tz[4..6].parse::<i64>().ok()? * 60)
    } else {
        0
    };
    // Días desde 1970-01-01 (algoritmo de Howard Hinnant).
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let unix = days * 86_400 + hh * 3600 + mm * 60 + ss - offset;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    Some(now - unix)
}

/// Código de región del cliente de LoL -> código de OP.GG.
pub fn region(client: &str) -> String {
    match client.to_uppercase().as_str() {
        "LA1" => "LAN",
        "LA2" => "LAS",
        "OC1" => "OCE",
        "EUN1" | "EUN" => "EUNE",
        "EUW1" => "EUW",
        "NA1" => "NA",
        "BR1" => "BR",
        "TR1" => "TR",
        "RU1" => "RU",
        "JP1" => "JP",
        other => return other.to_string(),
    }
    .to_string()
}

/// Minúsculas y solo alfanuméricos: "Dr. Mundo" -> "drmundo".
pub fn normalize(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Añade al final los IDs de `extra` que no estén ya.
fn merge(list: &mut Vec<i64>, extra: Vec<i64>) {
    for id in extra {
        if !list.contains(&id) {
            list.push(id);
        }
    }
}

fn ints(v: &Value) -> Vec<i64> {
    v.as_array().map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default()
}

/// `[Opt([6333]), Opt([3026])]` -> `[6333, 3026]`
/// Build contra un rival concreto (guía de enfrentamiento de OP.GG).
#[derive(Debug, Clone, Default)]
pub struct Matchup {
    pub build: Build,
    /// Consejo de OP.GG contra ese rival (suele venir en inglés).
    pub tip: String,
    /// Nombre del campeón con ventaja en la línea, según OP.GG (vacío si está igualada).
    pub lane_advantage: String,
}

/// La opción más jugada de cada lista de la guía de enfrentamiento.
fn parse_matchup(d: &Value) -> Option<Matchup> {
    let first = |k: &str| d[k].as_array().and_then(|a| a.first()).cloned().unwrap_or(Value::Null);
    let r = first("runes");
    let mut perks = ints(&r["primary_rune_ids"]);
    perks.extend(ints(&r["secondary_rune_ids"]));
    perks.extend(ints(&r["stat_mod_ids"]));
    let core = first("core_items");
    let core_play = core["play"].as_i64().unwrap_or(0);
    let build = Build {
        primary_style: r["primary_page_id"].as_i64().unwrap_or(0),
        sub_style: r["secondary_page_id"].as_i64().unwrap_or(0),
        perks,
        starters: ints(&first("starter_items")["ids"]),
        boots: ints(&first("boots")["ids"]),
        core: ints(&core["ids"]),
        spells: ints(&first("summoner_spells")["ids"]),
        skill_order: first("skills")["order"]
            .as_array()
            .map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect())
            .unwrap_or_default(),
        stats: BuildStats {
            play: r["play"].as_i64().unwrap_or(0),
            win_rate: match (r["win"].as_i64(), r["play"].as_i64()) {
                (Some(w), Some(p)) if p > 0 => w as f64 / p as f64,
                _ => 0.0,
            },
            core_play,
            core_win_rate: if core_play > 0 { core["win"].as_i64().unwrap_or(0) as f64 / core_play as f64 } else { 0.0 },
            ..Default::default()
        },
        ..Default::default()
    };
    if build.perks.len() != 9 || build.primary_style == 0 || build.sub_style == 0 {
        return None;
    }
    let advantage = d["lane_advantage_champion"].as_str().unwrap_or("").to_string();
    Some(Matchup {
        build,
        tip: d["opponent_champion_tip"].as_str().unwrap_or("").to_string(),
        lane_advantage: if d["recommended_play_style"] == "even" { String::new() } else { advantage },
    })
}

/// Lista de enfrentamientos de OP.GG, con más partidas primero.
fn counters(v: &Value) -> Vec<Counter> {
    let mut out: Vec<Counter> = v
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            Some(Counter {
                champion_id: c["champion_id"].as_i64()?,
                my_win_rate: c["my_win_rate"].as_f64()?,
                play: c["play"].as_i64().unwrap_or(0),
            })
        })
        .collect();
    out.sort_by_key(|c| std::cmp::Reverse(c.play));
    out
}

fn first_ids(v: &Value) -> Vec<i64> {
    v.as_array()
        .map(|a| a.iter().filter_map(|o| o["ids"][0].as_i64()).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_matchup_guide() {
        let d = json!({
            "runes": [{"primary_page_id": 8100, "secondary_page_id": 8200, "primary_rune_ids": [8112, 8139, 8140, 8106],
                       "secondary_rune_ids": [8210, 8226], "stat_mod_ids": [5005, 5008, 5001], "play": 100, "win": 55}],
            "starter_items": [{"ids": [1056, 2003, 2003]}],
            "boots": [{"ids": [3020]}],
            "core_items": [{"ids": [3118, 4645, 3157], "play": 50, "win": 30}],
            "summoner_spells": [{"ids": [4, 14]}],
            "skills": [{"order": ["Q", "W", "E"]}],
            "opponent_champion_tip": "Dodge the shadow.",
            "lane_advantage_champion": "Zed",
            "recommended_play_style": "even"
        });
        let m = parse_matchup(&d).unwrap();
        assert_eq!(m.build.perks.len(), 9);
        assert_eq!(m.build.core, vec![3118, 4645, 3157]);
        assert_eq!(m.build.spells, vec![4, 14]);
        assert!((m.build.stats.win_rate - 0.55).abs() < 1e-9);
        assert!((m.build.stats.core_win_rate - 0.6).abs() < 1e-9);
        assert_eq!(m.tip, "Dodge the shadow.");
        assert_eq!(m.lane_advantage, "", "igualada: sin ventaja");
        assert!(parse_matchup(&json!({})).is_none());
    }

    #[test]
    fn iso_dates() {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
        // 1970-01-02T00:00:00+00:00 = 86400
        assert_eq!(seconds_since("1970-01-02T00:00:00+00:00").unwrap(), now - 86_400);
        // Misma hora en otra zona
        assert_eq!(
            seconds_since("2026-10-17T01:53:14+09:00").unwrap(),
            seconds_since("2026-10-16T16:53:14+00:00").unwrap()
        );
    }

    /// Llama a OP.GG de verdad: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn live_opgg() {
        let o = OpGg::new().unwrap();
        for (c, p, m) in [("MonkeyKing", "top", "ranked"), ("KSante", "top", "ranked"), ("Annie", "mid", "aram")] {
            let b = o.build(c, p, m, "").unwrap();
            println!("{c} {p} {m}: {b:?}");
            assert_eq!(b.perks.len(), 9);
            assert!(!b.core.is_empty());
        }
        let m = o.matchup("Ahri", "Zed", "mid").unwrap();
        println!("Ahri vs Zed: {:?} tip={}", m.build.core, m.tip);
        assert_eq!(m.build.perks.len(), 9);
        let b = o.build("Ahri", "mid", "ranked", "diamond_plus").unwrap();
        assert!(b.stats.play > 0);
        let meta = o.lane_meta().unwrap();
        let mundo = meta.iter().filter(|(n, _, _)| n == "drmundo").max_by(|a, b| a.2.total_cmp(&b.2));
        println!("lane meta: {} entradas, drmundo -> {mundo:?}", meta.len());
        assert!(meta.len() > 100);
    }
}
