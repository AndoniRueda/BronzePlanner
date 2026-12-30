//! CS por minuto de referencia por rango y rol.
//!
//! Fuente: <https://amitilted.com/stats/cs-per-minute> (partidas de solo/dúo de NA, calculadas a
//! partir de la API oficial de Riot). Riot no publica medias por rango y no existe una API pública
//! con estos datos, así que se incluye una copia y, si está activado en Ajustes, se vuelve a leer
//! la página cada X días (`cs_refresh_days`). Si la página cambia de formato se mantiene la copia.

use crate::log;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const SOURCE_URL: &str = "https://amitilted.com/stats/cs-per-minute";
pub const TIERS: [&str; 8] = ["IRON", "BRONZE", "SILVER", "GOLD", "PLATINUM", "EMERALD", "DIAMOND", "MASTER"];
/// Nombre del rango `i` de `TIERS`, en el idioma de la interfaz.
pub fn tier_name(i: usize) -> &'static str {
    use crate::i18n::t;
    match i {
        0 => t("Hierro"),
        1 => t("Bronce"),
        2 => t("Plata"),
        3 => t("Oro"),
        4 => t("Platino"),
        5 => t("Esmeralda"),
        6 => t("Diamante"),
        _ => t("Maestro+"),
    }
}

/// (típico = jugador del medio, top 25 %) por rango (8) y rol (top, jungla, mid, adc, support).
pub type Table = [[(f32, f32); 5]; 8];

/// Copia de la tabla (actualizada en octubre de 2026, parches 25.24–26.20).
const EMBEDDED: Table = [
    [(5.7, 6.7), (5.7, 6.6), (5.4, 6.4), (5.5, 6.4), (1.3, 2.0)],
    [(5.8, 6.8), (5.9, 6.9), (5.7, 6.6), (5.8, 6.6), (1.4, 2.1)],
    [(6.4, 7.3), (6.3, 7.1), (6.2, 7.2), (6.3, 7.1), (1.2, 1.8)],
    [(6.7, 7.6), (6.5, 7.3), (6.6, 7.5), (7.0, 7.7), (1.3, 1.8)],
    [(6.9, 7.8), (6.7, 7.6), (7.0, 7.9), (7.3, 8.0), (1.2, 1.6)],
    [(7.1, 8.0), (6.8, 7.6), (7.1, 7.9), (7.4, 8.2), (1.1, 1.5)],
    [(7.1, 8.1), (6.8, 7.7), (7.0, 7.9), (7.5, 8.3), (1.1, 1.5)],
    [(7.5, 8.4), (7.3, 8.3), (7.6, 8.4), (8.0, 8.9), (1.0, 1.3)],
];

#[derive(Serialize, Deserialize)]
struct Cache {
    /// Segundos Unix de la última descarga correcta.
    updated: u64,
    table: Table,
}

fn cache_path() -> std::path::PathBuf {
    crate::log::data_dir().join("cs_benchmarks.json")
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Tabla vigente y fecha de su última actualización automática (None = copia incluida).
pub fn load() -> (Table, Option<u64>) {
    std::fs::read_to_string(cache_path())
        .ok()
        .and_then(|s| serde_json::from_str::<Cache>(&s).ok())
        .filter(|c| valid(&c.table))
        .map(|c| (c.table, Some(c.updated)))
        .unwrap_or((EMBEDDED, None))
}

/// Índice de rango (0..8) de un tier de Riot ("GOLD", "GRANDMASTER"...).
pub fn tier_index(tier: &str) -> Option<usize> {
    match tier.to_ascii_uppercase().as_str() {
        "GRANDMASTER" | "CHALLENGER" => Some(7),
        t => TIERS.iter().position(|x| *x == t),
    }
}

/// Índice de rol a partir de la posición del juego ("MIDDLE", "UTILITY"...) o de OP.GG ("mid").
pub fn role_index(pos: &str) -> Option<usize> {
    match pos.to_ascii_lowercase().as_str() {
        "top" => Some(0),
        "jungle" => Some(1),
        "mid" | "middle" => Some(2),
        "adc" | "bottom" | "bot" => Some(3),
        "support" | "utility" => Some(4),
        _ => None,
    }
}

/// Rango objetivo: el elegido en Ajustes o, en automático, dos por encima del propio.
pub fn target_tier(setting: &str, own: Option<usize>) -> usize {
    tier_index(setting).unwrap_or_else(|| (own.unwrap_or(3) + 2).min(7))
}

fn valid(t: &Table) -> bool {
    t.iter().flatten().all(|&(a, b)| (0.3..15.0).contains(&a) && (0.3..15.0).contains(&b))
}

/// Extrae la tabla principal (`st-grid`) de la página: por fila, el rango y por celda
/// `<b>top 25 %</b><small>típico</small>`.
pub fn parse(html: &str) -> Option<Table> {
    let start = html.find("class=\"st-grid\"")?;
    let grid = &html[start..start + html[start..].find("</table>")?];
    let mut table = EMBEDDED;
    let mut seen = [false; 8];
    for row in grid.split("<tr>").skip(1) {
        let Some(name) = between(row, "class=\"st-tn\">", "<") else { continue };
        let Some(ti) = tier_index(name.trim().trim_end_matches('+')) else { continue };
        let cells: Vec<(f32, f32)> = row
            .split("<td>")
            .skip(1)
            .filter_map(|c| {
                let top: f32 = between(c, "<b>", "</b>")?.trim().parse().ok()?;
                let typ: f32 = between(c, "<small>", "</small>")?.trim().parse().ok()?;
                Some((typ, top))
            })
            .collect();
        if cells.len() != 5 {
            return None;
        }
        table[ti].copy_from_slice(&cells);
        seen[ti] = true;
    }
    (seen.iter().all(|&s| s) && valid(&table)).then_some(table)
}

fn between<'a>(s: &'a str, a: &str, b: &str) -> Option<&'a str> {
    let i = s.find(a)? + a.len();
    let j = s[i..].find(b)?;
    Some(&s[i..i + j])
}

/// Descarga y guarda la tabla. Devuelve la fecha de actualización.
pub fn refresh() -> Result<u64, String> {
    let tls = native_tls::TlsConnector::new().map_err(|e| e.to_string())?;
    let agent = ureq::AgentBuilder::new()
        .tls_connector(Arc::new(tls))
        .timeout(Duration::from_secs(15))
        .user_agent(concat!("BronzePlanner/", env!("CARGO_PKG_VERSION")))
        .build();
    let html = agent.get(SOURCE_URL).call().map_err(|e| e.to_string())?.into_string().map_err(|e| e.to_string())?;
    let table = parse(&html).ok_or("formato de la página no reconocido")?;
    let cache = Cache { updated: now(), table };
    let _ = std::fs::create_dir_all(crate::log::data_dir());
    std::fs::write(cache_path(), serde_json::to_string(&cache).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    Ok(cache.updated)
}

/// Actualiza la tabla si toca según `days` (0 = nunca). Lo llama el proceso de fondo.
pub fn refresh_if_due(days: u32) {
    if days == 0 {
        return;
    }
    let (_, updated) = load();
    if updated.is_some_and(|u| now().saturating_sub(u) < days as u64 * 86_400) {
        return;
    }
    match refresh() {
        Ok(_) => log!("Tabla de CS por rango actualizada desde {SOURCE_URL}"),
        Err(e) => log!("No se pudo actualizar la tabla de CS por rango: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_grid() {
        let mut html = String::from("<table class=\"st-grid\"><thead><tr><th>Rank</th></tr></thead><tbody>");
        for (i, name) in ["Iron", "Bronze", "Silver", "Gold", "Platinum", "Emerald", "Diamond", "Master+"].iter().enumerate() {
            html += &format!("<tr><th><span class=\"st-tn\">{name}<small>1 games</small></span></th>");
            for r in 0..5 {
                html += &format!("<td><b>{}.5</b><small>{}.{r}</small></td>", i + 2, i + 1);
            }
            html += "</tr>";
        }
        html += "</tbody></table>";
        let t = parse(&html).unwrap();
        assert_eq!(t[0][0], (1.0, 2.5));
        assert_eq!(t[7][4], (8.4, 9.5));
        assert!(parse("<table class=\"st-grid\"></table>").is_none());
    }

    #[test]
    fn target_two_above() {
        assert_eq!(target_tier("auto", tier_index("GOLD")), 5);
        assert_eq!(target_tier("auto", tier_index("DIAMOND")), 7);
        assert_eq!(target_tier("auto", None), 5);
        assert_eq!(target_tier("SILVER", tier_index("GOLD")), 2);
        assert_eq!(role_index("UTILITY"), Some(4));
    }

    /// Descarga real: `cargo test live_benchmark -- --ignored`.
    #[test]
    #[ignore]
    fn live_benchmark() {
        let tls = native_tls::TlsConnector::new().unwrap();
        let agent = ureq::AgentBuilder::new().tls_connector(Arc::new(tls)).build();
        let html = agent.get(SOURCE_URL).call().unwrap().into_string().unwrap();
        let t = parse(&html).expect("parse");
        assert_eq!(t, EMBEDDED, "la tabla publicada ha cambiado: actualizar EMBEDDED");
    }
}
