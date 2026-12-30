//! Pestañas Partida, Perfil y Buscar: jugadores en vivo, perfiles, historial y detalle de partidas.

use super::*;
use crate::i18n::{t, tf};
use crate::opgg::{seconds_since, Match, PlayerDetail, Rank, TeamDetail};

/// Ancho a partir del cual las filas se dibujan como tabla (una línea por jugador).
const WIDE: f32 = 600.0;
const OWN_FILL: Color32 = Color32::from_rgb(44, 33, 22);

fn tier_es(tier: &str) -> (&'static str, &'static str, Color32) {
    match tier {
        "IRON" => (t("Hierro"), t("H|abreviatura de Hierro"), Color32::from_rgb(130, 120, 115)),
        "BRONZE" => (t("Bronce"), t("B|abreviatura de Bronce"), BRONZE),
        "SILVER" => (t("Plata"), t("P|abreviatura de Plata"), Color32::from_rgb(170, 185, 195)),
        "GOLD" => (t("Oro"), t("O|abreviatura de Oro"), Color32::from_rgb(230, 190, 80)),
        "PLATINUM" => (t("Platino"), t("Pt|abreviatura de Platino"), Color32::from_rgb(80, 190, 170)),
        "EMERALD" => (t("Esmeralda"), t("E|abreviatura de Esmeralda"), Color32::from_rgb(60, 200, 110)),
        "DIAMOND" => (t("Diamante"), t("D|abreviatura de Diamante"), Color32::from_rgb(110, 150, 240)),
        "MASTER" => (t("Maestro"), t("M|abreviatura de Maestro"), Color32::from_rgb(190, 100, 220)),
        "GRANDMASTER" => (t("Gran Maestro"), t("GM|abreviatura de Gran Maestro"), Color32::from_rgb(230, 80, 80)),
        "CHALLENGER" => (t("Aspirante"), t("A|abreviatura de Aspirante"), Color32::from_rgb(240, 210, 120)),
        _ => (t("Sin clasificar"), "-", DIM),
    }
}

fn is_apex(t: &str) -> bool {
    matches!(t, "MASTER" | "GRANDMASTER" | "CHALLENGER")
}

/// "Oro 2" / "Maestro".
pub(super) fn tier_long(tier: &str, div: i64) -> (String, Color32) {
    let (name, _, color) = tier_es(tier);
    if is_apex(tier) || div == 0 {
        (name.to_string(), color)
    } else {
        (format!("{name} {div}"), color)
    }
}

/// "O2" / "M".
fn tier_short(tier: &str, div: i64) -> (String, Color32) {
    let (_, short, color) = tier_es(tier);
    if is_apex(tier) || div == 0 {
        (short.to_string(), color)
    } else {
        (format!("{short}{div}"), color)
    }
}

fn rank_text(ui: &mut egui::Ui, r: Option<&Rank>) {
    let Some(r) = r else {
        ui.label(RichText::new(t("Sin clasificar")).color(DIM));
        return;
    };
    let (name, color) = tier_long(&r.tier, r.division);
    ui.label(RichText::new(format!("{name} · {} LP", r.lp)).color(color).strong());
    let wr = r.winrate();
    ui.label(RichText::new(tf("{}% ({}V {}D)", &[&format!("{wr:.0}"), &r.wins, &r.losses])).color(wr_color(wr)));
    if r.hot_streak {
        ui.label(RichText::new(t("En racha")).color(CYAN).small());
    }
}

pub(super) fn wr_color(wr: f64) -> Color32 {
    if wr >= 50.0 {
        WIN
    } else {
        LOSS
    }
}

/// Barra de winrate con el texto "48% · 16V 17D".
fn wr_bar(ui: &mut egui::Ui, wins: i64, losses: i64, width: f32) {
    let total = wins + losses;
    if total == 0 {
        ui.add_sized([width, 16.0], egui::Label::new(RichText::new("-").color(DIM)));
        return;
    }
    let wr = wins as f64 * 100.0 / total as f64;
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.label(
            RichText::new(tf("{}% · {}V {}D", &[&format!("{wr:.0}"), &wins, &losses])).small().color(if wr >= 50.0 {
                Color32::from_gray(220)
            } else {
                DIM
            }),
        );
        let (r, _) = ui.allocate_exact_size(vec2(width, 4.0), Sense::hover());
        ui.painter().rect_filled(r, 2.0, PANEL.gamma_multiply(1.8));
        let mut fill = r;
        fill.set_width(r.width() * (wr / 100.0) as f32);
        ui.painter().rect_filled(fill, 2.0, wr_color(wr));
    });
}

/// Barra proporcional (p. ej. daño) con su número encima.
fn value_bar(ui: &mut egui::Ui, value: i64, max: i64, width: f32, color: Color32) {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.label(RichText::new(thousands(value)).small().strong());
        let (r, _) = ui.allocate_exact_size(vec2(width, 5.0), Sense::hover());
        ui.painter().rect_filled(r, 2.0, PANEL.gamma_multiply(1.8));
        let mut fill = r;
        fill.set_width(r.width() * (value as f32 / max.max(1) as f32));
        ui.painter().rect_filled(fill, 2.0, color);
    });
}

/// Separadores de miles y decimales del idioma de la interfaz.
fn separators() -> (char, char) {
    use crate::i18n::Lang;
    match crate::i18n::current() {
        Lang::En | Lang::Zh | Lang::Ko => (',', '.'),
        Lang::Fr | Lang::Ru => (' ', ','),
        Lang::Es | Lang::Pt | Lang::De | Lang::It => ('.', ','),
    }
}

/// 24043 -> "24.043" (o "24,043" / "24 043" según el idioma).
pub(super) fn thousands(n: i64) -> String {
    thousands_with(n, separators().0)
}

fn thousands_with(n: i64, sep: char) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// Número con `places` decimales y la coma o el punto del idioma.
pub(super) fn decimal(x: f64, places: usize) -> String {
    decimal_with(x, places, separators().1)
}

fn decimal_with(x: f64, places: usize, sep: char) -> String {
    format!("{x:.places$}").replace('.', &sep.to_string())
}

/// 16634 -> "16,6k".
fn kilo(n: i64) -> String {
    kilo_with(n, separators().1)
}

fn kilo_with(n: i64, sep: char) -> String {
    format!("{}k", decimal_with(n as f64 / 1000.0, 1, sep))
}

fn ago(iso: &str) -> String {
    seconds_since(iso).map(ago_text).unwrap_or_default()
}

/// "hace X" para una marca de tiempo Unix (segundos).
pub fn ago_secs(unix: u64) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    ago_text(now.saturating_sub(unix) as i64)
}

fn ago_text(s: i64) -> String {
    match s {
        s if s < 3600 => tf("hace {} min", &[&(s / 60).max(1)]),
        s if s < 86_400 => tf("hace {} h", &[&(s / 3600)]),
        s if s < 2 * 86_400 => t("ayer").into(),
        s => tf("hace {} días", &[&(s / 86_400)]),
    }
}

fn queue_name(q: &str) -> &str {
    match q {
        "SOLORANKED" => t("Clasificatoria solo/dúo"),
        "FLEXRANKED" => t("Clasificatoria flexible"),
        "NORMAL" => t("Normal"),
        "ARAM" => "ARAM",
        "ARENA" => t("Arena"),
        "URF" | "ARURF" => "URF",
        other => other,
    }
}

/// Cabeceras de tabla pintadas en las posiciones x medidas en las filas.
fn header(ui: &egui::Ui, row: egui::Rect, cols: &[f32], names: &[&str]) {
    for (x, name) in cols.iter().zip(names) {
        ui.painter().text(egui::pos2(*x, row.center().y), Align2::LEFT_CENTER, *name, FontId::proportional(11.0), DIM);
    }
}

impl App {
    /// Hechizos (2) y runas (clave + árbol secundario) apilados en dos columnas.
    fn spells_runes(&self, ui: &mut egui::Ui, data: &StaticData, spells: &[i64], keystone: i64, sub: i64, size: f32) {
        ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
        if !spells.is_empty() {
            ui.vertical(|ui| {
                for id in spells.iter().take(2) {
                    self.entry_icon(ui, &data.spells, *id, size);
                }
            });
        }
        if keystone > 0 {
            ui.vertical(|ui| {
                self.entry_icon(ui, &data.perks, keystone, size);
                self.entry_icon(ui, &data.perks, sub, size);
            });
        }
    }

    fn riot_id_link(&mut self, ui: &mut egui::Ui, name: &str, tag: &str, own: bool, region: &str) {
        let text = RichText::new(name).strong().color(if own { BRONZE } else { Color32::from_gray(230) });
        let r = ui.add(egui::Label::new(text).selectable(false).sense(Sense::click())).on_hover_text(tf("{}#{} · ver perfil", &[&name, &tag]));
        if r.clicked() {
            self.search_text = format!("{name}#{tag}");
            self.search_region = region.to_string();
            self.do_search();
        }
    }

    // ------------------------------------------------------------------ Partida

    pub(super) fn game_tab(&mut self, ui: &mut egui::Ui, s: &Snapshot) {
        self.eog_card(ui, s);
        if s.players.is_empty() {
            let msg = match s.phase.as_str() {
                "ChampSelect" => {
                    t("En clasificatoria Riot oculta los nombres de tus aliados durante la selección. \
                     Los 10 jugadores aparecerán al empezar la partida.")
                }
                "GameStart" | "InProgress" => t("Cargando jugadores…"),
                _ => t("Los jugadores aparecerán en la selección de campeón (si sus nombres son visibles) y al empezar la partida."),
            };
            super::empty_state(ui, t("Sin partida"), msg);
            return;
        }
        let Some(data) = s.data.clone() else {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t("Cargando…"));
            });
            return;
        };
        let wide = ui.available_width() >= WIDE;
        if !wide {
            ui.label(RichText::new(t("Ensancha la ventana para verlo como tabla.")).size(12.0).color(DIM));
        }
        for (blue, title, color) in [(true, t("Equipo azul"), BLUE_TEAM), (false, t("Equipo rojo"), RED_TEAM)] {
            let list: Vec<Player> = s.players.iter().filter(|p| p.blue == blue).cloned().collect();
            if list.is_empty() {
                continue;
            }
            ui.add_space(10.0);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
            // Título de equipo: barra de color + nombre en versalitas.
            ui.painter().rect_filled(egui::Rect::from_min_size(r.left_top() + vec2(0.0, 4.0), vec2(3.0, 14.0)), 1.5, color);
            ui.painter().text(
                r.left_center() + vec2(10.0, 0.0),
                Align2::LEFT_CENTER,
                title.to_uppercase(),
                FontId::proportional(12.5),
                color,
            );
            if wide {
                header(ui, r, &self.live_cols, &[t("Rango"), t("Winrate"), t("Con el campeón"), t("T. anterior")]);
            }
            for p in &list {
                self.live_row(ui, s, &data, p, wide, color);
            }
        }
    }

    fn live_row(&mut self, ui: &mut egui::Ui, s: &Snapshot, data: &StaticData, p: &Player, wide: bool, team: Color32) {
        let own = self.is_own(s, &p.riot_id());
        let profile = s.profiles.get(&p.riot_id());
        // Región de la partida en curso (la del cliente), no la del perfil propio.
        let region = s.region.clone();
        egui::Frame::NONE
            .fill(if own { OWN_FILL } else { PANEL })
            .stroke(Stroke::new(1.0_f32, if own { BRONZE } else { team.gamma_multiply(0.35) }))
            .corner_radius(8)
            .inner_margin(Margin::same(6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - 6.0);
                ui.horizontal(|ui| {
                    if p.champion_id > 0 {
                        self.icon(ui, &champ_icon(p.champion_id), 36.0);
                    }
                    self.spells_runes(ui, data, &p.spells, p.keystone, p.sub_style, 17.0);
                    ui.spacing_mut().item_spacing = vec2(8.0, 2.0);
                    let rank = match profile {
                        Some(Load::Ok(pr)) => Some(pr),
                        _ => None,
                    };
                    let champ = rank.and_then(|pr| pr.champions.iter().find(|c| c.0 == p.champion_id));
                    if wide {
                        ui.allocate_ui(vec2(150.0, 36.0), |ui| {
                            ui.set_width(150.0);
                            ui.vertical(|ui| {
                                self.riot_id_link(ui, &p.game_name, &p.tag_line, own, &region);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    ui.label(RichText::new(format!("#{}", p.tag_line)).small().color(DIM));
                                    self.player_tags(ui, s, p, rank);
                                });
                            });
                        });
                        let mut cols = vec![ui.cursor().left()];
                        self.rank_cell(ui, profile, 110.0);
                        let solo = rank.and_then(|pr| pr.solo.as_ref());
                        cols.push(ui.cursor().left());
                        wr_bar(ui, solo.map_or(0, |r| r.wins), solo.map_or(0, |r| r.losses), 140.0);
                        ui.add_space(10.0);
                        cols.push(ui.cursor().left());
                        match champ {
                            Some((_, _, play, win)) => wr_bar(ui, *win, play - win, 100.0),
                            None => {
                                ui.add_sized([100.0, 16.0], egui::Label::new(RichText::new("-").color(DIM)));
                            }
                        }
                        ui.add_space(10.0);
                        cols.push(ui.cursor().left());
                        self.live_cols = cols;
                        let prev = rank.and_then(|pr| pr.prev_season.clone());
                        let (t, c) = prev.map(|(t, d)| tier_short(&t, d)).unwrap_or(("-".into(), DIM));
                        ui.label(RichText::new(t).color(c).strong());
                    } else {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                self.riot_id_link(ui, &p.game_name, &p.tag_line, own, &region);
                                self.player_tags(ui, s, p, rank);
                            });
                            ui.horizontal(|ui| {
                                self.rank_cell(ui, profile, 0.0);
                                if let Some((_, _, play, win)) = champ {
                                    let wr = *win as f64 * 100.0 / (*play).max(1) as f64;
                                    ui.label(
                                        RichText::new(tf("Campeón {}% ({})", &[&format!("{wr:.0}"), play])).small().color(wr_color(wr)),
                                    );
                                }
                            });
                            let solo = rank.and_then(|pr| pr.solo.as_ref());
                            if let Some(r) = solo {
                                wr_bar(ui, r.wins, r.losses, 150.0);
                            }
                        });
                    }
                });
            });
        ui.add_space(3.0);
    }

    /// "O2 / 27 LP" coloreado, o "Sin clasificar" / cargando.
    fn rank_cell(&self, ui: &mut egui::Ui, profile: Option<&Load<Profile>>, width: f32) {
        let text = match profile {
            Some(Load::Ok(pr)) => match &pr.solo {
                Some(r) => {
                    let (t, c) = tier_short(&r.tier, r.division);
                    RichText::new(format!("{t} / {} LP", r.lp)).color(c).strong()
                }
                None => RichText::new(t("Sin clasificar")).color(DIM),
            },
            Some(Load::Err(_)) => RichText::new(t("No disponible")).color(DIM).small(),
            _ => RichText::new("…").color(DIM),
        };
        if width > 0.0 {
            ui.allocate_ui_with_layout(vec2(width, 16.0), Layout::left_to_right(Align::Center), |ui| {
                ui.set_width(width);
                ui.label(text);
            });
        } else {
            ui.label(text);
        }
    }

    // ------------------------------------------------------------------ Perfil propio y buscador

    pub(super) fn own_tab(&mut self, ui: &mut egui::Ui, s: &Snapshot) {
        if self.cfg.own_riot_id.is_empty() {
            super::empty_state(ui, t("Sin perfil propio"), t("Configura tu cuenta en Ajustes → Perfil propio."));
            ui.add_space(8.0);
            self.use_client_account(ui, s);
            ui.add_space(8.0);
            self.lp_card(ui);
            return;
        }
        if !super::riot_id_ok(&self.cfg.own_riot_id) {
            super::empty_state(ui, t("Sin perfil propio"), t("Escribe tu Riot ID completo (Nombre#TAG) en Ajustes."));
            ui.add_space(8.0);
            self.lp_card(ui);
            return;
        }
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Margen para la barra de desplazamiento, como en las tarjetas.
                ui.add_space(6.0);
                if ui.small_button(t("Actualizar")).clicked() {
                    self.load_own();
                }
            });
        });
        match &s.own {
            Some(view) => self.profile_load(ui, s, view),
            // Una sola vez (no en cada frame mientras llega la respuesta).
            None if self.own_sent.is_none() => self.load_own(),
            None => {}
        }
        // Con el perfil cargado, el historial de LP va dentro de él (tras los campeones).
        if !matches!(s.own, Some(Load::Ok(_))) {
            self.lp_card(ui);
        }
    }

    pub(super) fn do_search(&mut self) {
        let text = self.search_text.trim().to_string();
        if let Some((name, tag)) = text.rsplit_once('#') {
            if !name.is_empty() && !tag.is_empty() {
                let _ = self.tx.send(Cmd::Search {
                    name: name.to_string(),
                    tag: tag.to_string(),
                    region: self.search_region.clone(),
                });
                self.tab = Tab::Search;
            }
        }
    }

    pub(super) fn search_tab(&mut self, ui: &mut egui::Ui, s: &Snapshot) {
        card(ui, t("Buscar invocador"), |ui| {
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 170.0).max(120.0);
                let edit = ui.add(egui::TextEdit::singleline(&mut self.search_text).hint_text(t("Nombre#TAG")).desired_width(w));
                if self.focus_search {
                    self.focus_search = false;
                    edit.request_focus();
                }
                egui::ComboBox::from_id_salt("region").selected_text(&self.search_region).width(70.0).show_ui(ui, |ui| {
                    for r in REGIONS {
                        ui.selectable_value(&mut self.search_region, r.to_string(), r);
                    }
                });
                let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if super::primary(ui, true, t("Buscar")).clicked() || enter {
                    self.do_search();
                }
            });
            if !self.search_text.is_empty() && !self.search_text.contains('#') {
                ui.label(RichText::new(t("Escribe el Riot ID completo: Nombre#TAG")).size(12.0).color(DIM));
            }
        });
        if let Some(view) = &s.search {
            self.profile_load(ui, s, view);
        }
    }

    fn profile_load(&mut self, ui: &mut egui::Ui, s: &Snapshot, view: &Load<ProfileView>) {
        match view {
            Load::Loading => {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(t("Cargando de OP.GG…"));
                });
            }
            Load::Err(e) => {
                card(ui, t("No encontrado"), |ui| {
                    ui.label(RichText::new(e).color(LOSS));
                    ui.label(RichText::new(t("Comprueba el Riot ID (Nombre#TAG) y la región.")).size(12.0).color(DIM));
                });
            }
            Load::Ok(v) => self.profile_view(ui, s, v),
        }
    }

    fn profile_view(&mut self, ui: &mut egui::Ui, s: &Snapshot, v: &ProfileView) {
        let Some(data) = s.data.clone() else { return };
        let p = &v.profile;
        let own = self.is_own(s, &format!("{}#{}", p.game_name, p.tag_line));
        ui.add_space(4.0);
        card(ui, "", |ui| {
            ui.horizontal(|ui| {
                let name = RichText::new(&p.game_name).size(20.0).strong().color(if own { BRONZE } else { TEXT });
                ui.label(name);
                ui.label(RichText::new(format!("#{}", p.tag_line)).size(15.0).color(DIM));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(tf("Nivel {} · {}", &[&p.level, &v.region])).size(12.0).color(DIM));
                });
            });
            ui.add_space(6.0);
            for (title, rank) in [(t("Solo/dúo"), p.solo.as_ref()), (t("Flexible"), p.flex.as_ref())] {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(70.0, 20.0), Sense::hover());
                    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, title, FontId::proportional(12.5), DIM);
                    rank_text(ui, rank);
                });
            }
            if let Some((t, d)) = &p.prev_season {
                let (name, color) = tier_long(t, *d);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(70.0, 20.0), Sense::hover());
                    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, crate::i18n::t("Anterior|rango de la temporada anterior, en el perfil"), FontId::proportional(12.5), DIM);
                    ui.label(RichText::new(name).color(color));
                });
            }
        });

        if !p.champions.is_empty() {
            card(ui, t("Campeones más jugados"), |ui| {
                for (id, name, play, win) in p.champions.iter().take(5) {
                    ui.horizontal(|ui| {
                        self.icon(ui, &champ_icon(*id), 30.0);
                        let wr = *win as f64 * 100.0 / (*play).max(1) as f64;
                        ui.label(RichText::new(data.champs.get(id).map(|e| e.name.as_str()).unwrap_or(name)).strong());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(format!("{wr:.0}%")).strong().color(wr_color(wr)));
                            ui.label(RichText::new(tf("{} partidas", &[play])).size(12.0).color(DIM));
                        });
                    });
                }
            });
        }

        if own {
            self.lp_card(ui);
        }
        if let Some(e) = &v.matches_error {
            ui.label(RichText::new(tf("No se pudo cargar el historial: {}", &[e])).size(12.0).color(LOSS));
        }
        if !v.matches.is_empty() {
            section(ui, t("Últimas partidas"));
            for m in &v.matches {
                self.match_row(ui, s, &data, m, &v.region);
            }
        }
    }

    fn match_row(&mut self, ui: &mut egui::Ui, s: &Snapshot, data: &StaticData, m: &Match, region: &str) {
        let tint = if m.win { WIN } else { LOSS };
        let open = self.expanded.contains(&m.id);
        let resp = egui::Frame::NONE
            .fill(PANEL)
            .stroke(Stroke::new(1.0_f32, if open { BRONZE.gamma_multiply(0.6) } else { BORDER }))
            .corner_radius(8)
            .inner_margin(Margin { left: 12, right: 8, top: 8, bottom: 8 })
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - 6.0);
                ui.horizontal(|ui| {
                    self.icon(ui, &champ_icon(m.champion_id), 36.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(if m.win { t("Victoria") } else { t("Derrota") }).color(tint).strong());
                            ui.label(RichText::new(format!("{}/{}/{}", m.kills, m.deaths, m.assists)).strong());
                            ui.label(RichText::new(format!("{} CS", m.cs)).color(DIM));
                            ui.label(RichText::new(format!("{}:{:02}", m.duration_s / 60, m.duration_s % 60)).color(DIM));
                        });
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for sp in &m.spells {
                                self.entry_icon(ui, &data.spells, *sp, 20.0);
                            }
                            ui.add_space(6.0);
                            for it in m.items.iter().filter(|i| **i > 0) {
                                self.entry_icon(ui, &data.items, *it, 20.0);
                            }
                        });
                        ui.label(
                            RichText::new(format!("{} · {}", queue_name(&m.game_type), ago(&m.created_at)))
                                .small()
                                .color(DIM),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                        let c = r.center();
                        let pts = if open {
                            vec![c + vec2(-5.0, 3.0), c + vec2(5.0, 3.0), c + vec2(0.0, -3.0)]
                        } else {
                            vec![c + vec2(-5.0, -3.0), c + vec2(5.0, -3.0), c + vec2(0.0, 3.0)]
                        };
                        ui.painter().add(egui::Shape::convex_polygon(pts, DIM, Stroke::NONE));
                    });
                });
            })
            .response
            .interact(Sense::click());
        // Franja de color a la izquierda: victoria / derrota.
        let stripe = egui::Rect::from_min_size(resp.rect.min, vec2(4.0, resp.rect.height()));
        ui.painter().rect_filled(stripe, CornerRadius { nw: 8, sw: 8, ne: 0, se: 0 }, tint);
        if resp.clicked() {
            if open {
                self.expanded.remove(&m.id);
            } else {
                self.expanded.insert(m.id.clone());
                let _ = self.tx.send(Cmd::MatchDetail {
                    id: m.id.clone(),
                    created_at: m.created_at.clone(),
                    region: region.to_string(),
                });
            }
        }
        if open {
            self.match_detail(ui, s, data, &m.id, region);
        }
        ui.add_space(4.0);
    }

    // ------------------------------------------------------------------ Detalle de partida

    fn match_detail(&mut self, ui: &mut egui::Ui, s: &Snapshot, data: &StaticData, id: &str, region: &str) {
        let d = match s.details.get(id) {
            Some(Load::Ok(d)) => d.clone(),
            Some(Load::Err(e)) => {
                ui.label(RichText::new(e).color(LOSS).small());
                return;
            }
            _ => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(t("Cargando detalle…")).small());
                });
                return;
            }
        };
        egui::Frame::NONE.fill(Color32::from_rgb(16, 20, 26)).stroke(Stroke::new(1.0_f32, BORDER)).corner_radius(8).inner_margin(Margin::same(8)).show(
            ui,
            |ui| {
                ui.set_width(ui.available_width() - 6.0);
                ui.horizontal(|ui| {
                    let perf = self.performance.contains(id);
                    let current = if perf { "perf" } else { "sum" };
                    match super::segmented(ui, &[("sum", t("Resumen")), ("perf", t("Rendimiento"))], current, 92.0) {
                        Some("perf") => {
                            self.performance.insert(id.to_string());
                        }
                        Some(_) => {
                            self.performance.remove(id);
                        }
                        None => {}
                    }
                    ui.label(
                        RichText::new(format!(
                            "{} · {}:{:02}",
                            queue_name(&d.game_type),
                            d.duration_s / 60,
                            d.duration_s % 60
                        ))
                        .small()
                        .color(DIM),
                    );
                    if let Some((t, dv)) = &d.avg_tier {
                        let (name, c) = tier_long(t, *dv);
                        ui.label(RichText::new(tf("Media: {}", &[&name])).small().color(c));
                    }
                });
                let max_damage = d.teams.iter().flat_map(|t| &t.players).map(|p| p.damage).max().unwrap_or(1);
                let wide = ui.available_width() >= WIDE;
                if self.performance.contains(id) {
                    self.performance_view(ui, s, &d.teams, max_damage, region);
                } else {
                    let badges = mvp_ace(&d.teams);
                    // Equipo azul primero.
                    let mut teams: Vec<&TeamDetail> = d.teams.iter().collect();
                    teams.sort_by_key(|t| !t.blue);
                    for t in teams {
                        self.team_detail(ui, s, data, t, max_damage, wide, region, badges);
                    }
                }
            },
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn team_detail(
        &mut self,
        ui: &mut egui::Ui,
        s: &Snapshot,
        data: &StaticData,
        t: &TeamDetail,
        max_damage: i64,
        wide: bool,
        region: &str,
        (mvp, ace): (Option<&PlayerDetail>, Option<&PlayerDetail>),
    ) {
        let color = if t.blue { BLUE_TEAM } else { RED_TEAM };
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(if t.win { crate::i18n::t("Victoria") } else { crate::i18n::t("Derrota") }).strong().color(if t.win { WIN } else { LOSS }));
            ui.label(RichText::new(if t.blue { crate::i18n::t("(Equipo azul)") } else { crate::i18n::t("(Equipo rojo)") }).color(color));
            ui.label(RichText::new(tf("{} asesinatos · {} oro", &[&t.kills, &kilo(t.gold)])).small().color(DIM));
        });
        if wide {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 14.0), Sense::hover());
            header(ui, r, &self.detail_cols, &["KDA", crate::i18n::t("Daño"), crate::i18n::t("Oro|cabecera de columna: oro conseguido en la partida"), "CS", crate::i18n::t("Guard."), crate::i18n::t("Objetos")]);
        }
        for p in &t.players {
            let badge = if mvp.is_some_and(|m| std::ptr::eq(m, p)) {
                Some("MVP")
            } else if ace.is_some_and(|a| std::ptr::eq(a, p)) {
                Some("ACE")
            } else {
                None
            };
            self.detail_row(ui, s, data, p, max_damage, wide, color, badge, region);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn detail_row(
        &mut self,
        ui: &mut egui::Ui,
        s: &Snapshot,
        data: &StaticData,
        p: &PlayerDetail,
        max_damage: i64,
        wide: bool,
        team: Color32,
        badge: Option<&str>,
        region: &str,
    ) {
        let own = self.is_own(s, &format!("{}#{}", p.game_name, p.tag_line));
        egui::Frame::NONE
            .fill(if own { OWN_FILL } else { team.linear_multiply(0.08) })
            .corner_radius(4)
            .inner_margin(Margin::symmetric(4, 3))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let r = self.icon(ui, &champ_icon(p.champion_id), 30.0);
                    ui.painter().text(
                        r.rect.left_bottom() + vec2(1.0, -1.0),
                        Align2::LEFT_BOTTOM,
                        p.level.to_string(),
                        FontId::proportional(10.0),
                        Color32::WHITE,
                    );
                    self.spells_runes(ui, data, &p.spells, p.keystone, p.sub_style, 14.0);
                    ui.spacing_mut().item_spacing = vec2(6.0, 1.0);
                    let kda = format!("{}/{}/{}", p.kills, p.deaths, p.assists);
                    if wide {
                        ui.allocate_ui(vec2(130.0, 30.0), |ui| {
                            ui.set_width(130.0);
                            ui.vertical(|ui| {
                                self.riot_id_link(ui, &p.game_name, &p.tag_line, own, region);
                                self.op_label(ui, p, badge);
                            });
                        });
                        let mut cols = vec![ui.cursor().left()];
                        ui.allocate_ui(vec2(70.0, 30.0), |ui| {
                            ui.set_width(70.0);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(kda).small().strong());
                                ui.label(RichText::new(format!("{} KDA", decimal(p.kda(), 2))).small().color(DIM));
                            });
                        });
                        cols.push(ui.cursor().left());
                        value_bar(ui, p.damage, max_damage, 80.0, team);
                        for (w, txt) in [(42.0, kilo(p.gold)), (32.0, p.cs.to_string()), (24.0, p.wards.to_string())] {
                            cols.push(ui.cursor().left());
                            ui.add_sized([w, 16.0], egui::Label::new(RichText::new(txt).small()));
                        }
                        cols.push(ui.cursor().left());
                        self.detail_cols = cols;
                        self.items_grid(ui, data, &p.items, 16.0);
                    } else {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                self.riot_id_link(ui, &p.game_name, &p.tag_line, own, region);
                                ui.label(RichText::new(kda).small().strong());
                                self.op_label(ui, p, badge);
                            });
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 1.0;
                                for it in p.items.iter().filter(|i| **i > 0) {
                                    self.entry_icon(ui, &data.items, *it, 16.0);
                                }
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(tf("{} daño · {} · {} CS", &[&thousands(p.damage), &kilo(p.gold), &p.cs]))
                                        .small()
                                        .color(DIM),
                                );
                            });
                        });
                    }
                });
            });
    }

    fn op_label(&self, ui: &mut egui::Ui, p: &PlayerDetail, badge: Option<&str>) {
        let txt = match badge {
            Some(b) => format!("{b} · {}", decimal(p.op_score, 1)),
            None => format!("OP {}", decimal(p.op_score, 1)),
        };
        let color = match badge {
            Some("MVP") => Color32::from_rgb(240, 200, 90),
            Some(_) => Color32::from_rgb(170, 140, 240),
            None => DIM,
        };
        let mut hint = t("OP Score de OP.GG (0-10)").to_string();
        if p.op_rank > 0 {
            hint.push_str(&format!(" · #{}/10", p.op_rank));
        }
        ui.label(RichText::new(txt).small().color(color)).on_hover_text(hint);
    }

    /// Objetos en dos filas de 3 (+ abalorio) para que la tabla sea compacta.
    fn items_grid(&self, ui: &mut egui::Ui, data: &StaticData, items: &[i64], size: f32) {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(1.0, 1.0);
            for row in items.chunks(4) {
                ui.horizontal(|ui| {
                    for it in row {
                        if *it > 0 {
                            self.entry_icon(ui, &data.items, *it, size);
                        }
                    }
                });
            }
        });
    }

    /// Los 10 jugadores ordenados por daño, con barras del color de su equipo.
    fn performance_view(
        &mut self,
        ui: &mut egui::Ui,
        s: &Snapshot,
        teams: &[TeamDetail],
        max_damage: i64,
        region: &str,
    ) {
        let mut all: Vec<(bool, &PlayerDetail)> =
            teams.iter().flat_map(|t| t.players.iter().map(move |p| (t.blue, p))).collect();
        all.sort_by_key(|(_, p)| -p.damage);
        ui.add_space(6.0);
        for (blue, p) in &all {
            let color = if *blue { BLUE_TEAM } else { RED_TEAM };
            let own = self.is_own(s, &format!("{}#{}", p.game_name, p.tag_line));
            egui::Frame::NONE
                .fill(if own { OWN_FILL } else { color.linear_multiply(0.08) })
                .corner_radius(4)
                .inner_margin(Margin::symmetric(4, 3))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        self.icon(ui, &champ_icon(p.champion_id), 24.0);
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                self.riot_id_link(ui, &p.game_name, &p.tag_line, own, region);
                                ui.label(RichText::new(format!("#{}", p.tag_line)).small().color(DIM));
                            });
                            let w = (ui.available_width() - 10.0).min(260.0);
                            let (r, _) = ui.allocate_exact_size(vec2(w, 5.0), Sense::hover());
                            ui.painter().rect_filled(r, 2.0, PANEL.gamma_multiply(1.8));
                            let mut fill = r;
                            fill.set_width(r.width() * (p.damage as f32 / max_damage.max(1) as f32));
                            ui.painter().rect_filled(fill, 2.0, color);
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(format!("{} CS", p.cs)).small().color(DIM));
                            ui.label(RichText::new(kilo(p.gold)).small().color(DIM));
                            ui.label(RichText::new(decimal(p.kda(), 2)).small());
                            ui.label(RichText::new(format!("{} K", p.kills)).small());
                            ui.label(RichText::new(thousands(p.damage)).small().strong());
                        });
                    });
                });
            ui.add_space(2.0);
        }
    }
}

/// MVP: mejor OP Score del equipo ganador; ACE: mejor del perdedor (el primero si hay empate).
fn mvp_ace(teams: &[TeamDetail]) -> (Option<&PlayerDetail>, Option<&PlayerDetail>) {
    let best = |win: bool| {
        teams.iter().filter(|t| t.win == win).flat_map(|t| &t.players).fold(None, |best: Option<&PlayerDetail>, p| {
            match best {
                Some(b) if b.op_score >= p.op_score => Some(b),
                _ => Some(p),
            }
        })
    };
    (best(true), best(false))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(name: &str, op_score: f64) -> PlayerDetail {
        PlayerDetail { game_name: name.into(), op_score, ..Default::default() }
    }

    #[test]
    fn mvp_and_ace() {
        let teams = [
            TeamDetail { win: false, players: vec![player("a", 6.0), player("b", 8.5), player("c", 8.5)], ..Default::default() },
            TeamDetail { win: true, players: vec![player("d", 7.0), player("e", 9.0), player("f", 9.0)], ..Default::default() },
        ];
        let (mvp, ace) = mvp_ace(&teams);
        assert_eq!(mvp.map(|p| p.game_name.as_str()), Some("e"));
        assert_eq!(ace.map(|p| p.game_name.as_str()), Some("b"));
        assert!(matches!(mvp_ace(&[]), (None, None)));
    }

    #[test]
    fn number_formats() {
        assert_eq!(thousands_with(24043, '.'), "24.043");
        assert_eq!(thousands_with(-1234567, ','), "-1,234,567");
        assert_eq!(thousands_with(999, ' '), "999");
        assert_eq!(kilo_with(16634, ','), "16,6k");
        assert_eq!(kilo_with(2340, '.'), "2.3k");
        assert_eq!(decimal_with(2.5, 2, ','), "2,50");
    }

    #[test]
    fn relative_times() {
        crate::i18n::set("es");
        assert_eq!(ago_text(30), "hace 1 min");
        assert_eq!(ago_text(7200), "hace 2 h");
        assert_eq!(ago_text(90_000), "ayer");
        assert_eq!(ago_text(3 * 86_400), "hace 3 días");
    }
}
