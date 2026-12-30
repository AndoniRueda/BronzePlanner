//! Tarjetas de la ventana con datos extra: fiabilidad de la build, enfrentamientos, tus datos con
//! el campeón, meta de la posición, historial de LP, etiquetas de jugadores y resumen de partida.
//! También los atajos de teclado y la desinstalación.

use super::views::{decimal, thousands, tier_long, wr_color};
use super::*;
use crate::opgg::{BuildStats, MetaChamp};
use worker::{LP_WAIT, META_TTL};

const GOLD: Color32 = Color32::from_rgb(230, 190, 80);
/// Colores de los grupos de premades.
const GROUPS: [Color32; 4] = [CYAN, GOLD, Color32::from_rgb(190, 110, 230), Color32::from_rgb(110, 210, 130)];

/// 0,523 -> "52,3%".
fn pct(x: f64) -> String {
    format!("{}%", decimal(x * 100.0, 1))
}

/// +18 / -15.
fn signed(n: i64) -> String {
    if n > 0 {
        format!("+{n}")
    } else {
        n.to_string()
    }
}

fn lp_color(n: i64) -> Color32 {
    if n >= 0 {
        WIN
    } else {
        LOSS
    }
}

/// Insignia "T1".."T5" con el tier de OP.GG.
fn tier_badge(ui: &mut egui::Ui, tier: i64) {
    let color = match tier {
        1 => GOLD,
        2 => CYAN,
        3 => WIN,
        4 => DIM,
        _ => Color32::from_rgb(120, 128, 140),
    };
    let galley = ui.painter().layout_no_wrap(format!("T{tier}"), FontId::proportional(11.5), color);
    let (r, resp) = ui.allocate_exact_size(vec2(galley.size().x + 12.0, 18.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 4.0, color.gamma_multiply(0.15));
    p.rect_stroke(r, 4.0, Stroke::new(1.0_f32, color.gamma_multiply(0.6)), egui::StrokeKind::Inside);
    p.galley(r.center() - galley.size() / 2.0, galley, color);
    resp.on_hover_text(t("Tier de OP.GG: 1 es el mejor y 5 el peor."));
}

/// Etiqueta pequeña con fondo suave.
fn pill(ui: &mut egui::Ui, text: &str, color: Color32, hint: &str) {
    egui::Frame::NONE
        .fill(color.gamma_multiply(0.15))
        .corner_radius(4)
        .inner_margin(Margin::symmetric(4, 0))
        .show(ui, |ui| ui.label(RichText::new(text).size(11.0).strong().color(color)))
        .response
        .on_hover_text(hint);
}

/// Fiabilidad de los datos de OP.GG bajo la cabecera del campeón.
/// `tier`: filtro de rango de los datos (`Config::build_tier`).
pub(super) fn reliability(ui: &mut egui::Ui, st: &BuildStats, tier: &str) {
    if st.play == 0 {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(tf("Datos: {}", &[&logic::build_tier_name(tier)])).size(12.0).color(DIM))
            .on_hover_text(t("Rangos de los que salen las builds de OP.GG. Se cambia en Ajustes → Importación automática."));
        ui.spacing_mut().item_spacing.x = 8.0;
        if st.tier > 0 {
            tier_badge(ui, st.tier);
        }
        if st.rank > 0 {
            ui.label(RichText::new(format!("#{}", st.rank)).size(12.0).color(DIM)).on_hover_text(t("Puesto en la tier list de la posición"));
        }
        ui.label(RichText::new(tf("{} de victorias", &[&pct(st.win_rate)])).size(12.0).strong().color(wr_color(st.win_rate * 100.0)));
        ui.label(RichText::new(tf("{} partidas", &[&thousands(st.play)])).size(12.0).color(DIM));
        ui.label(RichText::new(tf("Elección {}", &[&pct(st.pick_rate)])).size(12.0).color(DIM));
        ui.label(RichText::new(tf("Baneo {}", &[&pct(st.ban_rate)])).size(12.0).color(DIM));
    });
    if st.core_play > 0 {
        ui.label(
            RichText::new(tf("Núcleo de objetos: {} de victorias en {} partidas", &[&pct(st.core_win_rate), &thousands(st.core_play)]))
                .size(12.0)
                .color(DIM),
        );
    }
    if st.play < 1000 {
        ui.label(RichText::new(t("Pocos datos")).size(12.0).color(GOLD))
            .on_hover_text(t("OP.GG tiene menos de 1000 partidas de este campeón en esta posición: tómalo con cautela."));
    }
}

impl App {
    // ------------------------------------------------------------------ Build

    /// Maestría (cliente) y partidas con el campeón (perfil de OP.GG propio, si está cargado).
    pub(super) fn own_champ_stats(&self, ui: &mut egui::Ui, s: &Snapshot, champ_id: i64) {
        let mastery = s.mastery.as_ref().and_then(|m| m.get(&champ_id)).copied();
        let games = match &s.own {
            Some(Load::Ok(v)) => v.profile.champions.iter().find(|c| c.0 == champ_id).map(|c| (c.2, c.3)),
            _ => None,
        };
        if mastery.is_none() && games.is_none() {
            return;
        }
        card(ui, t("Tú con este campeón"), |ui| {
            ui.horizontal_wrapped(|ui| {
                if let Some((level, points)) = mastery {
                    ui.label(RichText::new(tf("Maestría {}", &[&level])).strong().color(BRONZE));
                    ui.label(RichText::new(tf("{} puntos", &[&thousands(points)])).color(DIM));
                }
                if let Some((play, win)) = games {
                    if mastery.is_some() {
                        ui.add_space(8.0);
                    }
                    let wr = win as f64 * 100.0 / play.max(1) as f64;
                    ui.label(RichText::new(tf("{} partidas", &[&play])).color(DIM))
                        .on_hover_text(t("Clasificatorias de esta temporada, según tu perfil de OP.GG."));
                    ui.label(RichText::new(format!("{}%", decimal(wr, 0))).strong().color(wr_color(wr)));
                }
            });
        });
    }

    /// Campeones contra los que gana o pierde, con los elegidos por el rival resaltados.
    pub(super) fn counters_card(&self, ui: &mut egui::Ui, s: &Snapshot, data: &StaticData, b: &Build) {
        // Build contra un rival: solo con posiciones (no en ARAM / URF) y con rivales ya elegidos.
        let rivals = s.champ.as_ref().is_some_and(|c| c.mode == "ranked") && !s.enemy_champs.is_empty();
        if b.strong_against.is_empty() && b.weak_against.is_empty() && !rivals {
            return;
        }
        card(ui, t("Enfrentamientos"), |ui| {
            let mut highlighted = false;
            for (title, list) in [(t("Fuerte contra"), &b.strong_against), (t("Débil contra"), &b.weak_against)] {
                if list.is_empty() {
                    continue;
                }
                ui.label(RichText::new(title).size(12.5).color(DIM));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    for c in logic::pick_counters(list, &s.enemy_champs, 5) {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            let r = self.icon(ui, &champ_icon(c.champion_id), 34.0);
                            if s.enemy_champs.contains(&c.champion_id) {
                                highlighted = true;
                                ui.painter().rect_stroke(r.rect.expand(1.0), 5.0, Stroke::new(2.0_f32, BRONZE), egui::StrokeKind::Outside);
                            }
                            let (name, wr, play) = (data.champ_name(c.champion_id), pct(c.my_win_rate), thousands(c.play));
                            r.on_hover_text(tf("{}: {} de victorias en {} partidas", &[&name, &wr, &play]));
                            let wr = c.my_win_rate * 100.0;
                            ui.add_sized([34.0, 14.0], egui::Label::new(RichText::new(format!("{}%", decimal(wr, 0))).size(11.5).color(wr_color(wr))));
                        });
                    }
                });
                ui.add_space(4.0);
            }
            if highlighted {
                ui.label(RichText::new(t("Marco bronce: elegido por el equipo rival.")).size(11.5).color(DIM));
            }
            if let (true, Some(c)) = (rivals, &s.champ) {
                if !b.strong_against.is_empty() || !b.weak_against.is_empty() {
                    ui.add_space(4.0);
                    ui.separator();
                }
                self.matchup_section(ui, s, data, c);
            }
        });
    }

    /// Un botón por campeón elegido por el rival y, al pulsarlo, la build de OP.GG contra él.
    fn matchup_section(&self, ui: &mut egui::Ui, s: &Snapshot, data: &StaticData, c: &worker::ChampView) {
        // La mostrada solo vale si es de un rival que sigue en la lista.
        let shown = s.matchup.as_ref().filter(|m| s.enemy_champs.contains(&m.enemy));
        ui.label(RichText::new(t("Build contra un rival")).size(12.5).color(DIM));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            for &enemy in &s.enemy_champs {
                let on = shown.is_some_and(|m| m.enemy == enemy);
                let text = RichText::new(tf("Contra {}", &[&data.champ_name(enemy)])).size(12.5).color(if on { TEXT } else { DIM });
                let path = champ_icon(enemy);
                let button = match self.images.get(&path) {
                    Some(bytes) => egui::Button::image_and_text(
                        egui::Image::from_bytes(format!("bytes:/{path}"), egui::load::Bytes::Shared(bytes))
                            .fit_to_exact_size(vec2(18.0, 18.0))
                            .corner_radius(CornerRadius::same(3)),
                        text,
                    ),
                    None => egui::Button::new(text),
                }
                .fill(if on { PANEL_HI } else { Color32::TRANSPARENT })
                .stroke(Stroke::new(1.0_f32, if on { BRONZE.gamma_multiply(0.8) } else { BORDER }));
                if ui.add(button).clicked() {
                    let _ = self.tx.send(Cmd::LoadMatchup(enemy));
                }
            }
        });
        let Some(view) = shown else { return };
        let enemy_name = data.champ_name(view.enemy);
        let m = match &view.matchup {
            worker::Load::Loading => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(t("Cargando enfrentamiento…")).size(12.5).color(DIM));
                });
                return;
            }
            worker::Load::Err(e) => {
                ui.add(egui::Label::new(RichText::new(e).size(12.0).color(LOSS)).wrap());
                return;
            }
            worker::Load::Ok(m) => m,
        };
        ui.add_space(2.0);
        // Ventaja en la línea con el nombre en el idioma del cliente (el de OP.GG si no se reconoce).
        let (advantage, color) = if m.lane_advantage.is_empty() {
            (t("Línea igualada").to_string(), DIM)
        } else {
            let name = if view.advantage > 0 { data.champ_name(view.advantage) } else { m.lane_advantage.clone() };
            (tf("Ventaja en la línea: {}", &[&name]), if view.advantage == c.id { WIN } else if view.advantage == view.enemy { LOSS } else { TEXT })
        };
        ui.label(RichText::new(advantage).size(12.5).strong().color(color));
        let st = &m.build.stats;
        if st.play > 0 {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(tf("{} de victorias", &[&pct(st.win_rate)])).size(12.0).strong().color(wr_color(st.win_rate * 100.0)));
                ui.label(RichText::new(tf("{} partidas", &[&thousands(st.play)])).size(12.0).color(DIM));
            });
        }
        if st.core_play > 0 {
            ui.label(
                RichText::new(tf("Núcleo de objetos: {} de victorias en {} partidas", &[&pct(st.core_win_rate), &thousands(st.core_play)]))
                    .size(12.0)
                    .color(DIM),
            );
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for id in &m.build.spells {
                self.entry_icon(ui, &data.spells, *id, 28.0);
            }
            ui.add_space(8.0);
            for (k, id) in m.build.core.iter().enumerate() {
                if k > 0 {
                    ui.label(RichText::new("›").size(14.0).color(BRONZE));
                }
                self.entry_icon(ui, &data.items, *id, 30.0);
            }
        });
        if !m.tip.is_empty() {
            ui.add_space(2.0);
            ui.label(RichText::new(t("Consejo de OP.GG")).size(11.5).strong().color(DIM));
            ui.add(egui::Label::new(RichText::new(&m.tip).size(12.5).color(TEXT)).wrap());
        }
        ui.add_space(4.0);
        if primary(ui, c.locked, &tf("Importar contra {}", &[&enemy_name])).on_disabled_hover_text(t("Bloquea el campeón primero")).clicked() {
            let _ = self.tx.send(Cmd::ImportMatchup);
        }
    }

    /// Antes de elegir campeón: tier list de la posición y sugerencias de baneo.
    pub(super) fn meta_view(&mut self, ui: &mut egui::Ui, s: &Snapshot) {
        let mut pos = self.meta_pos.clone().or_else(|| (!s.assigned.is_empty()).then(|| s.assigned.clone())).unwrap_or_else(|| "mid".into());
        let data = s.data.clone();
        card(ui, t("Meta de tu posición"), |ui| {
            let opts: Vec<(&str, &str)> = POSITIONS.iter().map(|p| (*p, pos_name(p))).collect();
            if let Some(p) = segmented(ui, &opts, &pos, 0.0) {
                pos = p.to_string();
                self.meta_pos = Some(pos.clone());
            }
            ui.add_space(6.0);
            match s.meta.get(&pos).map(|(_, l)| l) {
                Some(Load::Ok(list)) => {
                    for (i, (id, m)) in list.iter().take(10).enumerate() {
                        self.meta_row(ui, data.as_deref(), i, *id, m);
                    }
                    ui.label(RichText::new(t("Datos de OP.GG; se actualizan cada hora.")).size(11.5).color(DIM));
                }
                Some(Load::Err(e)) => {
                    ui.add(egui::Label::new(RichText::new(e).size(12.0).color(LOSS)).wrap());
                }
                _ => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new(t("Cargando de OP.GG…")).color(DIM));
                    });
                }
            }
        });
        self.request_meta(s, &pos);
        if let Some((_, Load::Ok(list))) = s.meta.get(&pos) {
            let bans = logic::ban_suggestions(list);
            if !bans.is_empty() {
                card(ui, t("Sugerencias de baneo"), |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 14.0;
                        for (id, m) in bans {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                let r = self.icon(ui, &champ_icon(*id), 40.0);
                                r.on_hover_text(champ_label(data.as_deref(), *id, m));
                                ui.label(RichText::new(tf("Baneo {}", &[&pct(m.ban_rate)])).size(11.5).color(DIM));
                            });
                        }
                    });
                    ui.label(RichText::new(t("Los campeones de tier 1 y 2 más baneados en esta posición.")).size(11.5).color(DIM));
                });
            }
        }
    }

    /// Pide la tier list si no está o ha caducado (como mucho una petición cada 10 s).
    fn request_meta(&mut self, s: &Snapshot, pos: &str) {
        // Si se acaba de cambiar de posición, la copia del estado es de antes: se mira en `s`
        // y el límite de 10 s evita repetir la petición mientras llega.
        let need = match s.meta.get(pos) {
            None => true,
            Some((_, Load::Loading)) => false,
            Some((at, Load::Ok(_))) => at.elapsed() > META_TTL,
            Some((at, Load::Err(_))) => at.elapsed() > Duration::from_secs(60),
        };
        if need && self.meta_sent.get(pos).is_none_or(|t| t.elapsed() > Duration::from_secs(10)) {
            self.meta_sent.insert(pos.to_string(), Instant::now());
            let _ = self.tx.send(Cmd::LoadMeta(pos.to_string()));
        }
    }

    fn meta_row(&self, ui: &mut egui::Ui, data: Option<&StaticData>, i: usize, id: i64, m: &MetaChamp) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let rank = if m.rank > 0 { m.rank } else { i as i64 + 1 };
            ui.add_sized([22.0, 26.0], egui::Label::new(RichText::new(format!("#{rank}")).size(12.0).color(DIM)));
            if id > 0 {
                self.icon(ui, &champ_icon(id), 26.0);
            }
            ui.label(RichText::new(champ_label(data, id, m)).strong())
                .on_hover_text(tf("Elección {}", &[&pct(m.pick_rate)]));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(4.0);
                ui.label(RichText::new(tf("Baneo {}", &[&pct(m.ban_rate)])).size(12.0).color(DIM));
                ui.label(RichText::new(pct(m.win_rate)).size(12.0).strong().color(wr_color(m.win_rate * 100.0)));
                if m.tier > 0 {
                    tier_badge(ui, m.tier);
                }
            });
        });
    }

    // ------------------------------------------------------------------ Perfil: historial de LP

    /// Historial de LP del disco, releído como mucho cada 30 s.
    fn lp_entries(&mut self) -> Arc<Vec<crate::lp::Entry>> {
        if !self.lp_cache.as_ref().is_some_and(|(at, _)| at.elapsed() < Duration::from_secs(30)) {
            self.lp_cache = Some((Instant::now(), Arc::new(crate::lp::history())));
        }
        self.lp_cache.as_ref().map(|(_, l)| l.clone()).unwrap_or_default()
    }

    pub(super) fn lp_card(&mut self, ui: &mut egui::Ui) {
        let list = self.lp_entries();
        card(ui, t("Historial de LP"), |ui| {
            if list.is_empty() {
                ui.add(
                    egui::Label::new(RichText::new(t("Se registra mientras Bronze Planner está abierto en segundo plano.")).size(12.0).color(DIM))
                        .wrap(),
                );
                return;
            }
            let (net, games) = logic::net_lp_since(&list, logic::local_midnight());
            if games > 0 {
                ui.label(RichText::new(tf("Hoy: {} LP en {} partidas", &[&signed(net), &games])).strong().color(lp_color(net)));
            } else {
                ui.label(RichText::new(t("Hoy no has jugado clasificatorias todavía.")).size(12.0).color(DIM));
            }
            ui.add_space(4.0);
            for e in list.iter().take(10) {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                    let color = if e.win { WIN } else { LOSS };
                    ui.painter().rect_filled(r, 4.0, color.gamma_multiply(0.25));
                    let letter = if e.win { t("V|abreviatura de Victoria") } else { t("D|abreviatura de Derrota") };
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, letter, FontId::proportional(11.5), color);
                    ui.add_sized([52.0, 18.0], egui::Label::new(RichText::new(format!("{} LP", signed(e.delta))).strong().color(lp_color(e.delta))));
                    let (tier, tc) = tier_long(&e.after.tier, logic::roman(&e.after.division));
                    ui.label(RichText::new(format!("{tier} · {} LP", e.after.lp)).size(12.5).color(tc));
                    let queue = if e.queue == "RANKED_FLEX_SR" { t("Flexible") } else { t("Solo/dúo") };
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!("{queue} · {}", views::ago_secs(e.time))).size(11.5).color(DIM));
                    });
                });
            }
        });
    }

    // ------------------------------------------------------------------ Partida

    /// "Main", "Racha" y grupo de premades (solo con la partida empezada: en la selección de
    /// campeón de clasificatoria Riot oculta los nombres).
    pub(super) fn player_tags(&self, ui: &mut egui::Ui, s: &Snapshot, p: &Player, profile: Option<&Profile>) {
        if s.phase == "ChampSelect" {
            return;
        }
        if let Some(g) = s.premades.get(&p.riot_id()) {
            let (r, resp) = ui.allocate_exact_size(vec2(10.0, 14.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 4.0, GROUPS[g % GROUPS.len()]);
            resp.on_hover_text(t("Jugaron juntos sus últimas partidas"));
        }
        let Some(pr) = profile else { return };
        let mut most: Vec<&(i64, String, i64, i64)> = pr.champions.iter().collect();
        most.sort_by_key(|c| std::cmp::Reverse(c.2));
        if p.champion_id > 0 && most.iter().take(3).any(|c| c.0 == p.champion_id) {
            pill(ui, t("Main"), BRONZE, t("Es uno de sus 3 campeones más jugados en clasificatoria."));
        }
        if pr.solo.as_ref().is_some_and(|r| r.hot_streak) {
            pill(ui, t("Racha"), CYAN, t("En racha de victorias en solo/dúo."));
        }
    }

    /// Tabla de CS por rango (se relee como mucho cada minuto).
    fn bench_table(&mut self) -> crate::benchmark::Table {
        if !self.bench.as_ref().is_some_and(|(at, _)| at.elapsed() < Duration::from_secs(60)) {
            self.bench = Some((Instant::now(), crate::benchmark::load().0));
        }
        self.bench.as_ref().map(|(_, t)| *t).unwrap_or_else(|| crate::benchmark::load().0)
    }

    /// Resumen de la partida terminada.
    pub(super) fn eog_card(&mut self, ui: &mut egui::Ui, s: &Snapshot) {
        let Some(e) = &s.eog else { return };
        // Rango propio para la referencia de CS: el del perfil de OP.GG o el del historial de LP.
        let own_tier = match &s.own {
            Some(Load::Ok(v)) => v.profile.solo.as_ref().and_then(|r| crate::benchmark::tier_index(&r.tier)),
            _ => None,
        }
        .or_else(|| self.lp_entries().first().and_then(|e| crate::benchmark::tier_index(&e.after.tier)));
        let bench = match (e.rift, e.role) {
            (true, Some(role)) => {
                let target = crate::benchmark::target_tier(&self.cfg.cs_target, own_tier);
                Some((target, self.bench_table()[target][role].0 as f64))
            }
            _ => None,
        };
        card(ui, t("Tu partida"), |ui| {
            ui.horizontal(|ui| {
                if e.champion_id > 0 {
                    self.icon(ui, &champ_icon(e.champion_id), 44.0);
                }
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let (txt, color) = if e.win { (t("Victoria"), WIN) } else { (t("Derrota"), LOSS) };
                        ui.label(RichText::new(txt).size(16.0).strong().color(color));
                        ui.label(RichText::new(format!("{}/{}/{}", e.kills, e.deaths, e.assists)).strong());
                        ui.label(RichText::new(format!("{} KDA", decimal(e.kda(), 2))).size(12.0).color(DIM));
                        match &s.eog_lp {
                            Some(lp) => {
                                ui.label(RichText::new(format!("{} LP", signed(lp.delta))).strong().color(lp_color(lp.delta)));
                            }
                            None if e.ranked && s.eog_at.is_some_and(|at| at.elapsed() < LP_WAIT) => {
                                ui.label(RichText::new(t("LP: esperando…")).size(12.0).color(DIM));
                            }
                            None => {}
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        let per_min = e.cs_per_min();
                        ui.label(RichText::new(tf("{} CS · {}/min", &[&e.cs, &decimal(per_min, 1)])).strong());
                        if let Some((tier, reference)) = bench {
                            let color = if per_min >= reference { WIN } else { LOSS };
                            ui.label(
                                RichText::new(tf("{}: {}/min", &[&crate::benchmark::tier_name(tier), &decimal(reference, 1)])).size(12.0).color(color),
                            )
                            .on_hover_text(t("CS por minuto típico de ese rango en tu posición (el mismo que usa el overlay)."));
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(tf("{} de daño a campeones", &[&thousands(e.damage)])).size(12.5).color(DIM));
                        ui.label(RichText::new(tf("{} de visión", &[&e.vision])).size(12.5).color(DIM));
                    });
                });
            });
        });
    }

    // ------------------------------------------------------------------ Ajustes y teclado

    /// Modo de ventana del juego y si hay copia instalada (leen ficheros: como mucho cada 5 s).
    pub(super) fn system_texts(&mut self) -> (Option<u8>, bool) {
        if !self.system_info.as_ref().is_some_and(|(at, ..)| at.elapsed() < Duration::from_secs(5)) {
            self.system_info = Some((Instant::now(), crate::lcu::game_window_mode(), crate::autostart::installed_exe().exists()));
        }
        self.system_info.as_ref().map(|(_, m, i)| (*m, *i)).unwrap_or_default()
    }

    /// "Desinstalar" con confirmación (segundo clic antes de 5 s).
    pub(super) fn uninstall_button(&mut self, ui: &mut egui::Ui) {
        let armed = self.uninstall_armed.is_some_and(|at| at.elapsed() < Duration::from_secs(5));
        ui.horizontal(|ui| {
            if !armed {
                let hint = t("Quita Bronze Planner de este PC: arranque con Windows, acceso directo del menú Inicio, entrada de «Aplicaciones instaladas» y su carpeta.");
                if ui.button(t("Desinstalar")).on_hover_text(hint).clicked() {
                    self.uninstall_armed = Some(Instant::now());
                    self.uninstall_error = None;
                    ui.ctx().request_repaint_after(Duration::from_millis(5100));
                }
                return;
            }
            let confirm = egui::Button::new(RichText::new(t("Confirmar desinstalación")).strong().color(Color32::WHITE)).fill(LOSS).corner_radius(6);
            if ui.add(confirm).clicked() {
                self.uninstall_armed = None;
                if let Err(e) = spawn_uninstall() {
                    self.uninstall_error = Some(e);
                }
            }
            if ui.small_button(t("Cancelar")).clicked() {
                self.uninstall_armed = None;
            }
        });
        if armed {
            ui.label(RichText::new(t("Se cerrará Bronze Planner y se borrará su carpeta.")).size(12.0).color(DIM));
        }
        if let Some(e) = &self.uninstall_error {
            ui.label(RichText::new(tf("No se pudo desinstalar: {}", &[e])).size(12.0).color(LOSS));
        }
    }

    /// Ctrl+1…5 (pestañas), Ctrl+F (buscar) y Ctrl + / − / 0 (zoom, guardado en la configuración).
    pub(super) fn shortcuts(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        let tabs = [(Key::Num1, Tab::Build), (Key::Num2, Tab::Game), (Key::Num3, Tab::Profile), (Key::Num4, Tab::Search), (Key::Num5, Tab::Settings)];
        let zoom_now = self.cfg.ui_zoom;
        let (mut tab, mut find, mut zoom) = (None, false, None);
        ctx.input_mut(|i| {
            for (k, t) in tabs {
                if i.consume_key(Modifiers::COMMAND, k) {
                    tab = Some(t);
                }
            }
            find = i.consume_key(Modifiers::COMMAND, Key::F);
            if i.consume_key(Modifiers::COMMAND, Key::Plus) || i.consume_key(Modifiers::COMMAND, Key::Equals) {
                zoom = Some(zoom_now + 0.1);
            }
            if i.consume_key(Modifiers::COMMAND, Key::Minus) {
                zoom = Some(zoom_now - 0.1);
            }
            if i.consume_key(Modifiers::COMMAND, Key::Num0) {
                zoom = Some(1.0);
            }
        });
        if let Some(t) = tab {
            self.tab = t;
        }
        if find {
            self.tab = Tab::Search;
            self.focus_search = true;
            ctx.request_repaint();
        }
        if let Some(z) = zoom.map(clamp_zoom) {
            if z != self.cfg.ui_zoom {
                self.cfg.ui_zoom = z;
                ctx.set_zoom_factor(z);
                self.save_cfg();
            }
        }
    }
}

/// Nombre del campeón en el idioma del cliente o, si no se reconoce, el de OP.GG.
fn champ_label(data: Option<&StaticData>, id: i64, m: &MetaChamp) -> String {
    data.and_then(|d| d.champs.get(&id)).map(|e| e.name.clone()).unwrap_or_else(|| m.name.clone())
}

/// Lanza la copia instalada con `uninstall`, separada de esta ventana (que también cerrará).
fn spawn_uninstall() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    Command::new(crate::autostart::installed_exe())
        .arg("uninstall")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(DETACHED_PROCESS)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
