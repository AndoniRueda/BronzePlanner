//! Ajustes compartidos entre el proceso de fondo y la ventana (`config.json`).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub import_runes: bool,
    pub import_items: bool,
    pub import_spells: bool,
    /// Destello en la F (si no, en la D).
    pub flash_on_f: bool,
    /// Abrir la ventana sola al entrar en selección de campeón.
    pub auto_open: bool,
    /// Ficha sobre el juego con la habilidad que toca subir.
    pub skill_overlay: bool,
    /// Al mantener TAB: diferencia de oro de cada jugador frente a su rival de calle.
    pub gold_overlay: bool,
    /// Mostrar también la diferencia de oro en clasificatorias (por defecto no, por prudencia
    /// con las normas de Riot sobre información de la partida).
    pub gold_in_ranked: bool,
    /// En partida: CS/min frente a un rango de referencia.
    pub cs_overlay: bool,
    /// Rango de referencia para el CS: "auto" (dos por encima del propio) o un tier ("GOLD"...).
    pub cs_target: String,
    /// Cada cuántos días se actualiza la tabla de CS por rango (0 = nunca).
    pub cs_refresh_days: u32,
    /// Buscar e instalar versiones nuevas (firmadas por el autor) desde GitHub.
    pub auto_update: bool,
    /// Aceptar sola la partida encontrada (desactivado por defecto).
    pub auto_accept: bool,
    /// Rangos de los que salen las builds de OP.GG ("" = su valor por defecto, Esmeralda+; ver
    /// `opgg::BUILD_TIERS`).
    pub build_tier: String,
    /// Zoom de la ventana (Ctrl + / Ctrl -), 1.0 = normal.
    pub ui_zoom: f32,
    /// Con TAB: diferencia de oro total entre equipos (mismas reglas que la de cada jugador).
    pub team_gold: bool,
    /// En el overlay de CS: CS objetivo en el próximo hito (10, 15, 20... min) según el rango.
    pub cs_goal: bool,
    /// En partida: icono del siguiente objeto del núcleo de la build importada que aún no tienes.
    pub next_item: bool,
    /// Idioma de la interfaz: "auto" (el de Windows) o un código de `i18n::Lang` ("en", "fr"...).
    pub language: String,
    /// Última región conocida (EUW, NA...), para buscar perfiles con el cliente cerrado.
    pub region: String,
    /// Perfil propio (Riot ID "Nombre#TAG" y región de OP.GG): pestaña Perfil y resaltado en partida.
    pub own_riot_id: String,
    pub own_region: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            import_runes: true,
            import_items: true,
            import_spells: true,
            flash_on_f: false,
            auto_open: true,
            skill_overlay: true,
            gold_overlay: true,
            gold_in_ranked: false,
            cs_overlay: true,
            cs_target: "auto".into(),
            cs_refresh_days: 7,
            auto_update: true,
            auto_accept: false,
            build_tier: String::new(),
            ui_zoom: 1.0,
            team_gold: true,
            cs_goal: true,
            next_item: true,
            language: "auto".into(),
            region: "EUW".into(),
            own_riot_id: String::new(),
            own_region: String::new(),
        }
    }
}

fn path() -> PathBuf {
    crate::log::data_dir().join("config.json")
}

impl Config {
    /// Se relee en cada importación: es un fichero diminuto y así los cambios de la ventana
    /// se aplican sin reiniciar el proceso de fondo. También aplica el idioma elegido.
    pub fn load() -> Self {
        let cfg: Self =
            std::fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        crate::i18n::set(&cfg.language);
        cfg
    }

    /// Escribe en un fichero aparte y lo renombra encima: el otro proceso nunca lee un fichero a
    /// medio escribir (y un corte de luz no lo deja vacío).
    pub fn save(&self) {
        let _ = std::fs::create_dir_all(crate::log::data_dir());
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let tmp = path().with_extension("json.tmp");
            if std::fs::write(&tmp, s).is_ok() {
                let _ = std::fs::rename(&tmp, path());
            }
        }
    }
}
