//! Ventana de Bronze Planner (proceso aparte: solo existe mientras está abierta).

mod assets;
mod logic;
mod panels;
mod views;
mod worker;

use crate::config::Config;
use crate::i18n::{t, tf, Lang};
use crate::import::{self, POSITIONS};
use crate::opgg::{Build, GameDetail, Profile};
use crate::win;
use assets::{champ_icon, Images, StaticData};
use egui::{vec2, Align, Align2, Color32, CornerRadius, FontId, Layout, Margin, RichText, Sense, Stroke};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use worker::{Cmd, Load, Player, ProfileView, Shared, State};

const WIDTH: f32 = 400.0;
// Paleta: fondos casi negros azulados en tres alturas, un solo acento (bronce) y texto en dos
// niveles. El bronce se reserva para lo activo/importante; los títulos de sección van en gris.
const BRONZE: Color32 = Color32::from_rgb(214, 140, 66);
const BRONZE_SOFT: Color32 = Color32::from_rgb(64, 45, 28);
const CYAN: Color32 = Color32::from_rgb(86, 200, 216);
const BG: Color32 = Color32::from_rgb(12, 15, 20);
const PANEL: Color32 = Color32::from_rgb(20, 25, 32);
const PANEL_HI: Color32 = Color32::from_rgb(28, 34, 43);
const BORDER: Color32 = Color32::from_rgb(38, 46, 58);
const TEXT: Color32 = Color32::from_rgb(228, 231, 236);
const DIM: Color32 = Color32::from_rgb(146, 156, 168);
const WIN: Color32 = Color32::from_rgb(72, 186, 128);
const LOSS: Color32 = Color32::from_rgb(226, 88, 88);
const BLUE_TEAM: Color32 = Color32::from_rgb(70, 130, 230);
const RED_TEAM: Color32 = Color32::from_rgb(225, 80, 80);
const LOGO: &[u8] = include_bytes!("../../assets/logo_64.png");
const REGIONS: [&str; 11] = ["EUW", "EUNE", "NA", "KR", "BR", "LAN", "LAS", "OCE", "TR", "RU", "JP"];

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Build,
    Game,
    Profile,
    Search,
    Settings,
}

pub fn run() {
    if !win::claim_ui() {
        // Ya hay una ventana abierta: traerla al frente.
        win::open_ui();
        return;
    }
    win::listen_for_quit();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(win::UI_TITLE)
        .with_inner_size([WIDTH, 720.0])
        .with_min_inner_size([340.0, 400.0]);
    // Pegada al lateral derecho del cliente (o al izquierdo si no cabe).
    if let Some(([x, y, w, h], screen_right)) = win::client_rect() {
        let px = if x + w + WIDTH <= screen_right { x + w } else { (x - WIDTH).max(0.0) };
        viewport = viewport.with_position([px, y]).with_inner_size([WIDTH, h]);
    }
    if let Ok(img) = image::load_from_memory(LOGO) {
        let img = img.into_rgba8();
        let (width, height) = img.dimensions();
        viewport = viewport.with_icon(egui::IconData { rgba: img.into_raw(), width, height });
    }
    let cfg = egui_software_backend::SoftwareBackendAppConfiguration::new().viewport_builder(viewport);
    let result = egui_software_backend::run_app_with_software_backend(cfg, |ctx| {
        egui_extras::install_image_loaders(&ctx);
        style(&ctx);
        App::new(ctx)
    });
    if let Err(e) = result {
        crate::log::init();
        crate::log!("No se pudo abrir la ventana: {e:?}");
    }
}

fn style(ctx: &egui::Context) {
    use egui::{FontFamily::Proportional, TextStyle};
    ctx.global_style_mut(|st| {
        // Escala tipográfica: el "small" por defecto (~9 px) es ilegible en esta ventana.
        st.text_styles = [
            (TextStyle::Heading, FontId::new(19.0, Proportional)),
            (TextStyle::Body, FontId::new(14.0, Proportional)),
            (TextStyle::Button, FontId::new(14.0, Proportional)),
            (TextStyle::Small, FontId::new(12.0, Proportional)),
            (TextStyle::Monospace, FontId::new(13.0, egui::FontFamily::Monospace)),
        ]
        .into();
        st.spacing.item_spacing = vec2(8.0, 6.0);
        st.spacing.button_padding = vec2(10.0, 5.0);
        st.spacing.interact_size.y = 26.0;
        st.spacing.combo_width = 90.0;

        let v = &mut st.visuals;
        *v = egui::Visuals::dark();
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.window_stroke = Stroke::new(1.0_f32, BORDER);
        v.window_corner_radius = CornerRadius::same(8);
        v.menu_corner_radius = CornerRadius::same(8);
        v.extreme_bg_color = Color32::from_rgb(9, 11, 15);
        v.faint_bg_color = PANEL;
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = BRONZE_SOFT;
        v.selection.stroke = Stroke::new(1.0_f32, BRONZE);
        v.hyperlink_color = CYAN;
        let r = CornerRadius::same(6);
        let w = &mut v.widgets;
        w.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
        w.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
        w.inactive.weak_bg_fill = PANEL_HI;
        w.inactive.bg_fill = PANEL_HI;
        w.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
        w.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
        w.hovered.weak_bg_fill = Color32::from_rgb(36, 43, 54);
        w.hovered.bg_fill = Color32::from_rgb(36, 43, 54);
        w.hovered.bg_stroke = Stroke::new(1.0_f32, BRONZE.gamma_multiply(0.7));
        w.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
        w.active.weak_bg_fill = BRONZE_SOFT;
        w.active.bg_fill = BRONZE_SOFT;
        w.active.bg_stroke = Stroke::new(1.0_f32, BRONZE);
        w.open.weak_bg_fill = PANEL_HI;
        for s in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            s.corner_radius = r;
            s.expansion = 0.0;
        }
    });
}

// ------------------------------------------------------------------ componentes

/// Tarjeta: superficie elevada con borde fino, título en versalitas grises y contenido.
fn card<R>(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.add_space(4.0);
    let r = egui::Frame::NONE
        .fill(PANEL)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(10)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            // Margen para la barra de desplazamiento, que se dibuja encima del contenido.
            ui.set_width(ui.available_width() - 6.0);
            if !title.is_empty() {
                ui.label(RichText::new(title.to_uppercase()).size(11.5).strong().color(DIM).extra_letter_spacing(0.8));
                ui.add_space(4.0);
            }
            add(ui)
        });
    ui.add_space(6.0);
    r.inner
}

/// Mano en todo lo que se puede pulsar (botones, pestañas, filas, nombres, desplegables...).
/// Se fija al principio del frame con los widgets bajo el puntero del frame anterior; los campos
/// de texto y demás widgets que eligen su propio cursor lo sobrescriben después.
fn pointer_on_clickable(ctx: &egui::Context) {
    let hovered: Vec<egui::Id> = ctx.viewport(|v| v.interact_widgets.hovered.iter().copied().collect());
    let clickable = hovered
        .into_iter()
        .filter_map(|id| ctx.read_response(id))
        .any(|r| r.enabled() && r.sense.senses_click() && !r.sense.senses_drag());
    if clickable {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

/// Interruptor tipo "switch" con texto y ayuda opcional. Devuelve true si cambió.
fn toggle(ui: &mut egui::Ui, on: &mut bool, text: &str, hint: &str) -> bool {
    let resp = ui
        .horizontal(|ui| {
            let (rect, resp) = ui.allocate_exact_size(vec2(34.0, 20.0), Sense::click());
            let t = ui.ctx().animate_bool(resp.id, *on);
            let p = ui.painter();
            let track = if *on { BRONZE } else { Color32::from_rgb(52, 60, 74) };
            p.rect_filled(rect, 10.0, track);
            let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, t);
            p.circle_filled(egui::pos2(x, rect.center().y), 7.5, TEXT);
            let label = ui.add(egui::Label::new(text).selectable(false).sense(Sense::click()));
            let clicked = resp.clicked() || label.clicked();
            if clicked {
                *on = !*on;
            }
            (clicked, label)
        })
        .inner;
    if !hint.is_empty() {
        resp.1.on_hover_text(hint);
    }
    resp.0
}

/// Botón principal (bronce relleno).
fn primary(ui: &mut egui::Ui, enabled: bool, text: &str) -> egui::Response {
    let fill = if enabled { BRONZE } else { PANEL_HI };
    let color = if enabled { Color32::from_rgb(20, 14, 8) } else { DIM };
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(text).strong().color(color)).fill(fill).corner_radius(6).min_size(vec2(0.0, 28.0)),
    )
}

/// Control segmentado: fila de opciones con la activa resaltada. Devuelve la pulsada.
/// `each`: ancho de cada opción (0 = repartir el ancho disponible).
fn segmented<'a>(ui: &mut egui::Ui, options: &[(&'a str, &str)], current: &str, each: f32) -> Option<&'a str> {
    let mut picked = None;
    egui::Frame::NONE.fill(Color32::from_rgb(14, 18, 24)).corner_radius(8).inner_margin(Margin::same(3)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.horizontal(|ui| {
            let w = if each > 0.0 { each } else { (ui.available_width() / options.len() as f32 - 2.0).max(30.0) };
            for (value, label) in options {
                let on = *value == current;
                let text = RichText::new(*label).size(13.0).color(if on { TEXT } else { DIM });
                let b = egui::Button::new(if on { text.strong() } else { text })
                    .fill(if on { PANEL_HI } else { Color32::TRANSPARENT })
                    .stroke(if on { Stroke::new(1.0_f32, BRONZE.gamma_multiply(0.8)) } else { Stroke::NONE })
                    .corner_radius(6)
                    .min_size(vec2(w, 26.0));
                if ui.add(b).clicked() && !on {
                    picked = Some(*value);
                }
            }
        });
    });
    picked
}

/// Tecla dibujada (para D/F, Q/W/E/R).
fn keycap(ui: &mut egui::Ui, key: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 4.0, PANEL_HI);
    p.rect_stroke(r, 4.0, Stroke::new(1.0_f32, BORDER), egui::StrokeKind::Inside);
    p.text(r.center(), Align2::CENTER_CENTER, key, FontId::proportional(12.0), TEXT);
}

struct App {
    shared: Shared,
    tx: Sender<Cmd>,
    images: Images,
    tab: Tab,
    cfg: Config,
    last_phase: String,
    search_text: String,
    search_region: String,
    /// Partidas del historial desplegadas (por id) y cuáles se ven en modo "Rendimiento".
    expanded: HashSet<String>,
    performance: HashSet<String>,
    /// Posición x de las columnas (medida al dibujar las filas) para alinear las cabeceras.
    live_cols: Vec<f32>,
    detail_cols: Vec<f32>,
    /// Fuentes de Windows para nombres en coreano / japonés / chino, cargadas solo si hacen falta.
    fonts: egui::FontDefinitions,
    fonts_loaded: HashSet<&'static str>,
    /// Se ha abierto el selector de idioma: hacen falta las fuentes de 简体中文 y 한국어.
    language_menu_opened: bool,
    /// Resultado de "Buscar ahora" (actualizaciones) y aviso de versión recién instalada.
    update_status: Arc<Mutex<String>>,
    update_busy: Arc<AtomicBool>,
    updated_notice: Option<String>,
    /// Resultado de "Actualizar ahora" (tabla de CS).
    cs_status: Arc<Mutex<String>>,
    cs_busy: Arc<AtomicBool>,
    /// Textos de Ajustes que leen ficheros (tabla de CS, versión pendiente), releídos cada pocos segundos.
    settings_info: Option<(Instant, String, Option<String>)>,
    /// Configuración tal como se guardó por última vez.
    saved_cfg: Config,
    /// Riot ID y región ("Nombre#TAG@EUW") de la última carga pedida del perfil propio.
    own_sent: Option<String>,
    /// Novedades de la versión recién instalada (texto plano) y si están desplegadas.
    updated_notes: String,
    notes_open: bool,
    /// Posición elegida a mano para la tier list (si no, la asignada o mid) y últimas peticiones.
    meta_pos: Option<String>,
    meta_sent: HashMap<String, Instant>,
    /// Historial de LP leído del disco (como mucho cada 30 s).
    lp_cache: Option<(Instant, Arc<Vec<crate::lp::Entry>>)>,
    /// Modo de ventana del juego e instalación presente (leen ficheros: como mucho cada 5 s).
    system_info: Option<(Instant, Option<u8>, bool)>,
    /// Primer clic en "Desinstalar" (el segundo, antes de 5 s, confirma).
    uninstall_armed: Option<Instant>,
    uninstall_error: Option<String>,
    /// Tabla de CS por rango para el resumen de partida (se relee como mucho cada minuto).
    bench: Option<(Instant, crate::benchmark::Table)>,
    /// Ctrl+F: llevar el foco al campo de búsqueda en el próximo frame.
    focus_search: bool,
}

/// "Nombre#TAG" con nombre y tag no vacíos.
fn riot_id_ok(id: &str) -> bool {
    id.trim().rsplit_once('#').is_some_and(|(n, t)| !n.trim().is_empty() && !t.trim().is_empty())
}

/// Zoom de la ventana entre 0,8 y 1,6, redondeado a décimas.
fn clamp_zoom(z: f32) -> f32 {
    let z = if z.is_finite() { z } else { 1.0 };
    (z.clamp(0.8, 1.6) * 10.0).round() / 10.0
}

/// ¿Necesita este carácter la fuente de respaldo?
type NeedsFont = fn(char) -> bool;

/// Fuentes del sistema de respaldo: (fichero, ¿hace falta para este carácter?).
/// Microsoft YaHei (chino simplificado) solo se carga si la interfaz está en chino.
const FALLBACK_FONTS: [(&str, NeedsFont); 3] = [
    ("malgun.ttf", |c| matches!(c as u32, 0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7AF)),
    ("msyh.ttc", |_| false),
    ("msgothic.ttc", |c| matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xFF00..=0xFFEF)),
];

impl App {
    /// Carga las fuentes de respaldo que necesiten los textos visibles (una sola vez cada una).
    fn ensure_fonts(&mut self, ctx: &egui::Context, s: &Snapshot) {
        let mut texts: Vec<&str> = s.players.iter().map(|p| p.game_name.as_str()).collect();
        // Los nombres de campeones y objetos vienen en el idioma del cliente (p. ej. coreano).
        if let Some(e) = s.data.as_ref().and_then(|d| d.champs.values().next()) {
            texts.push(&e.name);
        }
        for v in [&s.search, &s.own].into_iter().flatten() {
            if let Load::Ok(v) = v {
                texts.push(&v.profile.game_name);
            }
        }
        for d in s.details.values() {
            if let Load::Ok(d) = d {
                texts.extend(d.teams.iter().flat_map(|t| t.players.iter().flat_map(|p| [p.game_name.as_str(), p.tag_line.as_str()])));
            }
        }
        // Las que necesita el idioma de la interfaz (o el selector de idioma abierto, que muestra
        // los nombres de todos), aunque no haya nombres de jugadores que las pidan.
        let forced = |file: &str| match file {
            "malgun.ttf" => self.language_menu_opened || crate::i18n::current() == Lang::Ko,
            "msyh.ttc" => self.language_menu_opened || crate::i18n::current() == Lang::Zh,
            _ => false,
        };
        let mut changed = false;
        for (file, needs) in FALLBACK_FONTS {
            if self.fonts_loaded.contains(file) || (!forced(file) && !texts.iter().any(|t| t.chars().any(needs))) {
                continue;
            }
            self.fonts_loaded.insert(file);
            let Ok(bytes) = std::fs::read(format!(r"C:\Windows\Fonts\{file}")) else { continue };
            self.fonts.font_data.insert(file.to_string(), Arc::new(egui::FontData::from_owned(bytes)));
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                self.fonts.families.entry(family).or_default().push(file.to_string());
            }
            changed = true;
        }
        if changed {
            ctx.set_fonts(self.fonts.clone());
        }
    }

    fn new(ctx: egui::Context) -> Self {
        let shared: Shared = Default::default();
        let (tx, rx) = channel();
        worker::spawn(shared.clone(), ctx.clone(), rx);
        let cfg = Config::load();
        // Zoom propio (Ctrl +/−/0, guardado en la configuración) en lugar del de egui.
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        ctx.set_zoom_factor(clamp_zoom(cfg.ui_zoom));
        let updated = crate::update::take_updated();
        let mut own_sent = None;
        if riot_id_ok(&cfg.own_riot_id) {
            own_sent = Some(format!("{}@{}", cfg.own_riot_id, cfg.own_region));
            let _ = tx.send(Cmd::LoadOwn);
        }
        // Solo para capturas de pantalla (README): pestaña inicial y búsqueda de un perfil público.
        // BP_UI_TAB=build|partida|perfil|buscar|ajustes  BP_UI_SEARCH=Nombre#TAG@REGION
        let tab = match std::env::var("BP_UI_TAB").unwrap_or_default().as_str() {
            "partida" => Tab::Game,
            "perfil" => Tab::Profile,
            "buscar" => Tab::Search,
            "ajustes" => Tab::Settings,
            _ => Tab::Build,
        };
        let mut search_text = String::new();
        let mut search_region = crate::opgg::region(&cfg.region);
        if let Ok(q) = std::env::var("BP_UI_SEARCH") {
            if let Some((id, region)) = q.rsplit_once('@') {
                if let Some((name, tag)) = id.split_once('#') {
                    search_text = id.to_string();
                    search_region = region.to_string();
                    let _ = tx.send(Cmd::Search { name: name.into(), tag: tag.into(), region: region.into() });
                }
            }
        }
        Self {
            shared,
            tx,
            images: Images::new(ctx),
            tab,
            search_region,
            saved_cfg: cfg.clone(),
            cfg,
            own_sent,
            last_phase: String::new(),
            search_text,
            expanded: HashSet::new(),
            performance: HashSet::new(),
            live_cols: Vec::new(),
            detail_cols: Vec::new(),
            fonts: egui::FontDefinitions::default(),
            fonts_loaded: HashSet::new(),
            language_menu_opened: false,
            update_status: Default::default(),
            update_busy: Default::default(),
            cs_status: Default::default(),
            cs_busy: Default::default(),
            settings_info: None,
            updated_notes: updated.as_ref().map(|u| logic::clean_notes(&u.notes)).unwrap_or_default(),
            notes_open: false,
            updated_notice: updated.map(|u| tf("Actualizado a la v{} (tenías la v{}).", &[&u.to, &u.from])),
            meta_pos: None,
            meta_sent: HashMap::new(),
            lp_cache: None,
            system_info: None,
            uninstall_armed: None,
            uninstall_error: None,
            bench: None,
            focus_search: false,
        }
    }

    fn icon(&self, ui: &mut egui::Ui, path: &str, size: f32) -> egui::Response {
        match self.images.get(path) {
            Some(bytes) => ui.add(
                egui::Image::from_bytes(format!("bytes:/{path}"), egui::load::Bytes::Shared(bytes))
                    .fit_to_exact_size(vec2(size, size))
                    .corner_radius(CornerRadius::same(4)),
            ),
            None => {
                let (r, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
                ui.painter().rect_filled(r, 4.0, PANEL);
                resp
            }
        }
    }

    /// Icono por id en una tabla de datos (objetos, hechizos, runas), con su nombre al pasar el ratón.
    fn entry_icon(&self, ui: &mut egui::Ui, map: &HashMap<i64, assets::Entry>, id: i64, size: f32) {
        let e = map.get(&id);
        let r = self.icon(ui, e.map(|e| e.icon.as_str()).unwrap_or(""), size);
        if let Some(e) = e {
            r.on_hover_text(&e.name);
        }
    }

    /// Guarda los ajustes conservando la región, que puede haber cambiado el proceso de fondo.
    /// `Config::load()` aplica el idioma del disco: se vuelve a aplicar el de la ventana.
    fn save_cfg(&mut self) {
        self.cfg.region = Config::load().region;
        crate::i18n::set(&self.cfg.language);
        self.cfg.save();
        self.saved_cfg = self.cfg.clone();
    }

    /// Pide (o vuelve a pedir) el perfil propio configurado.
    fn load_own(&mut self) {
        self.own_sent = Some(format!("{}@{}", self.cfg.own_riot_id, self.cfg.own_region));
        let _ = self.tx.send(Cmd::LoadOwn);
    }

    /// Perfil propio = la cuenta abierta en el cliente, en la región del cliente.
    fn use_client_account(&mut self, ui: &mut egui::Ui, s: &Snapshot) {
        let Some(id) = &s.client_riot_id else { return };
        if ui.button(tf("Usar la cuenta del cliente ({})", &[id])).clicked() {
            self.cfg.own_riot_id = id.clone();
            self.cfg.own_region = s.region.clone();
            self.save_cfg();
            self.load_own();
        }
    }

    /// Texto de la tabla de CS y versión pendiente de instalar (leen ficheros: como mucho cada 3 s).
    fn settings_texts(&mut self) -> (String, Option<String>) {
        if !self.settings_info.as_ref().is_some_and(|(at, ..)| at.elapsed() < Duration::from_secs(3)) {
            let when = match crate::benchmark::load().1 {
                Some(u) => tf("actualizada {}", &[&views::ago_secs(u)]),
                None => t("copia incluida (oct. 2026)").to_string(),
            };
            let bench = tf("Tabla de amitilted.com, {}. 0 días = nunca.", &[&when]);
            self.settings_info = Some((Instant::now(), bench, crate::update::pending_version()));
        }
        self.settings_info.as_ref().map(|(_, bench, pending)| (bench.clone(), pending.clone())).unwrap_or_default()
    }

    /// Riot ID propio: el configurado o, si no hay, el de la cuenta abierta en el cliente.
    fn is_own(&self, s: &Snapshot, riot_id: &str) -> bool {
        let own = if self.cfg.own_riot_id.is_empty() {
            s.client_riot_id.clone().unwrap_or_default()
        } else {
            self.cfg.own_riot_id.clone()
        };
        !own.is_empty() && own.eq_ignore_ascii_case(riot_id)
    }
}

impl egui_software_backend::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _backend: &mut egui_software_backend::SoftwareBackend) {
        // Copia del estado para no bloquear al hilo de datos mientras se dibuja.
        let s = {
            let g = self.shared.lock().unwrap();
            Snapshot::from(&g)
        };
        self.ensure_fonts(&ui.ctx().clone(), &s);
        pointer_on_clickable(ui.ctx());
        // Textos relativos ("hace 5 min"): el hilo de datos solo repinta si algo cambia.
        ui.ctx().request_repaint_after(Duration::from_secs(60));
        self.shortcuts(ui.ctx());
        if s.phase != self.last_phase {
            match s.phase.as_str() {
                "ChampSelect" => {
                    self.tab = Tab::Build;
                    self.meta_pos = None;
                }
                "GameStart" | "InProgress" => self.tab = Tab::Game,
                _ => {}
            }
            self.last_phase = s.phase.clone();
        }

        egui::Panel::top("header").frame(egui::Frame::NONE.fill(PANEL).inner_margin(Margin { left: 12, right: 12, top: 10, bottom: 0 })).show_inside(
            ui,
            |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Image::from_bytes("bytes://logo.png", egui::load::Bytes::Static(LOGO))
                            .fit_to_exact_size(vec2(28.0, 28.0)),
                    );
                    ui.label(RichText::new("Bronze").size(18.0).strong().color(BRONZE));
                    ui.add_space(-4.0);
                    ui.label(RichText::new("Planner").size(18.0).strong().color(TEXT));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (txt, color) = if s.connected {
                            (phase_name(&s.phase), WIN)
                        } else {
                            (t("Cliente cerrado").to_string(), DIM)
                        };
                        status_pill(ui, &txt, color);
                    });
                });
                ui.add_space(8.0);
                // Pestañas: texto gris, la activa en blanco con subrayado bronce.
                let tabs = [
                    (Tab::Build, t("Build")),
                    (Tab::Game, t("Partida")),
                    (Tab::Profile, t("Perfil")),
                    (Tab::Search, t("Buscar")),
                    (Tab::Settings, t("Ajustes")),
                ];
                let w = ui.available_width() / tabs.len() as f32;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for (t, name) in tabs {
                        let (r, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
                        let on = self.tab == t;
                        let color = if on { TEXT } else if resp.hovered() { Color32::from_rgb(196, 202, 210) } else { DIM };
                        // Fuente más pequeña si el nombre no cabe (ventana estrecha, idiomas largos).
                        let galley = ui.painter().layout_no_wrap(name.to_string(), FontId::proportional(14.0), color);
                        let size = if galley.size().x > w - 4.0 { (14.0 * (w - 4.0) / galley.size().x).max(9.0) } else { 14.0 };
                        let font = FontId::proportional(size);
                        ui.painter().text(r.center() - vec2(0.0, 2.0), Align2::CENTER_CENTER, name, font, color);
                        if on {
                            let line = egui::Rect::from_min_max(
                                egui::pos2(r.center().x - 18.0, r.bottom() - 3.0),
                                egui::pos2(r.center().x + 18.0, r.bottom()),
                            );
                            ui.painter().rect_filled(line, 2.0, BRONZE);
                        }
                        if resp.clicked() {
                            self.tab = t;
                        }
                    }
                });
            },
        );

        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(BG).inner_margin(Margin::same(10))).show_inside(ui, |ui| {
            ui.painter().hline(ui.max_rect().x_range(), ui.max_rect().top() - 10.0, Stroke::new(1.0_f32, BORDER));
            if let Some(notice) = self.updated_notice.clone() {
                egui::Frame::NONE.fill(BRONZE_SOFT).corner_radius(6).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(notice).color(TEXT));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button(t("Cerrar")).clicked() {
                                self.updated_notice = None;
                            }
                            if !self.updated_notes.is_empty() {
                                let label = if self.notes_open { t("Ocultar novedades") } else { t("Novedades") };
                                if ui.small_button(label).clicked() {
                                    self.notes_open = !self.notes_open;
                                }
                            }
                        });
                    });
                    if self.notes_open {
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical().id_salt("notes").max_height(180.0).show(ui, |ui| {
                            ui.add(egui::Label::new(RichText::new(&self.updated_notes).size(12.5).color(TEXT)).wrap());
                        });
                    }
                });
                ui.add_space(8.0);
            }
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.tab {
                Tab::Build => self.build_tab(ui, &s),
                Tab::Game => self.game_tab(ui, &s),
                Tab::Profile => self.own_tab(ui, &s),
                Tab::Search => self.search_tab(ui, &s),
                Tab::Settings => self.settings_tab(ui, &s),
            });
        });
    }
}

/// Copia de lo que la interfaz necesita del estado compartido.
struct Snapshot {
    connected: bool,
    phase: String,
    /// Región de OP.GG del cliente (la de la partida en curso).
    region: String,
    client_riot_id: Option<String>,
    data: Option<Arc<StaticData>>,
    champ: Option<worker::ChampView>,
    build: Option<Load<Build>>,
    support_item: Option<i64>,
    import_msg: Option<(bool, String)>,
    players: Vec<Player>,
    profiles: HashMap<String, Load<Profile>>,
    search: Option<Load<ProfileView>>,
    own: Option<Load<ProfileView>>,
    details: HashMap<String, Load<Arc<GameDetail>>>,
    enemy_champs: Vec<i64>,
    matchup: Option<worker::MatchupView>,
    assigned: String,
    mastery: Option<Arc<HashMap<i64, (i64, i64)>>>,
    meta: HashMap<String, (Instant, Load<worker::Meta>)>,
    premades: HashMap<String, usize>,
    eog: Option<logic::Eog>,
    eog_at: Option<Instant>,
    eog_lp: Option<crate::lp::Entry>,
}

impl Snapshot {
    fn from(s: &State) -> Self {
        Self {
            connected: s.connected,
            phase: s.phase.clone(),
            region: s.region.clone(),
            client_riot_id: s.client_riot_id.clone(),
            data: s.data.clone(),
            champ: s.champ.clone(),
            build: s.build.clone(),
            support_item: s.support_item,
            import_msg: s.import_msg.clone(),
            players: s.players.clone(),
            profiles: s
                .players
                .iter()
                .filter_map(|p| Some((p.riot_id(), s.profiles.get(&p.riot_id())?.clone())))
                .collect(),
            search: s.search.clone(),
            own: s.own.clone(),
            details: s.details.clone(),
            enemy_champs: s.enemy_champs.clone(),
            matchup: s.matchup.clone(),
            assigned: s.assigned.clone(),
            mastery: s.mastery.clone(),
            meta: s.meta.clone(),
            premades: s.premades.clone(),
            eog: s.eog.clone(),
            eog_at: s.eog_at,
            eog_lp: s.eog_lp.clone(),
        }
    }
}

fn phase_name(p: &str) -> String {
    match p {
        "None" | "" => t("Cliente conectado"),
        "Lobby" => t("En sala"),
        "Matchmaking" => t("Buscando partida"),
        "ReadyCheck" => t("Partida encontrada"),
        "ChampSelect" => t("Selección de campeón"),
        "GameStart" | "InProgress" => t("En partida"),
        "Reconnect" => t("Reconectando"),
        "WaitingForStats" | "PreEndOfGame" | "EndOfGame" => t("Fin de partida"),
        other => other,
    }
    .to_string()
}

fn pos_name(p: &str) -> &'static str {
    match p {
        "top" => t("Top"),
        "jungle" => t("Jungla"),
        "mid" => t("Mid"),
        "adc" => t("ADC"),
        "support" => t("Support"),
        _ => "",
    }
}

/// Título de sección suelto (fuera de tarjeta): versalitas grises con una línea fina.
fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(title.to_uppercase()).size(11.5).strong().color(DIM).extra_letter_spacing(0.8));
        let y = ui.min_rect().center().y;
        let x0 = ui.min_rect().right() + 6.0;
        let x1 = ui.max_rect().right();
        if x1 > x0 {
            ui.painter().hline(x0..=x1, y, Stroke::new(1.0_f32, BORDER));
        }
    });
    ui.add_space(4.0);
}

/// Estado del cliente: punto de color y texto dentro de una cápsula (ajustada al texto).
fn status_pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let font = FontId::proportional(12.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, color);
    let size = vec2(galley.size().x + 30.0, 24.0);
    let (r, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 12.0, color.gamma_multiply(0.12));
    p.rect_stroke(r, 12.0, Stroke::new(1.0_f32, color.gamma_multiply(0.35)), egui::StrokeKind::Inside);
    p.circle_filled(egui::pos2(r.left() + 12.0, r.center().y), 3.5, color);
    p.galley(egui::pos2(r.left() + 21.0, r.center().y - galley.size().y / 2.0), galley, color);
}

impl App {
    // ------------------------------------------------------------------ Build

    fn build_tab(&mut self, ui: &mut egui::Ui, s: &Snapshot) {
        let Some(c) = &s.champ else {
            let msg = if !s.connected {
                t("Abre el cliente de LoL para ver la build.")
            } else if s.phase == "ChampSelect" {
                t("Elige un campeón (o haz hover) para ver su build.")
            } else {
                t("La build aparecerá al entrar en la selección de campeón.")
            };
            card(ui, "", |ui| {
                ui.label(RichText::new(t("Sin campeón")).size(16.0).strong());
                ui.add(egui::Label::new(RichText::new(msg).color(DIM)).wrap());
            });
            self.meta_view(ui, s);
            return;
        };
        let name = s.data.as_ref().map(|d| d.champ_name(c.id)).unwrap_or_default();

        // Cabecera: campeón, modo/posición, estado e importación.
        card(ui, "", |ui| {
            ui.horizontal(|ui| {
                self.icon(ui, &champ_icon(c.id), 60.0);
                ui.vertical(|ui| {
                    ui.add_space(2.0);
                    ui.label(RichText::new(&name).size(21.0).strong());
                    let mode = match c.mode {
                        "ranked" => tf("{} · datos de clasificatoria", &[&pos_name(&c.pos)]),
                        "aram" => "ARAM".into(),
                        "urf" => "URF".into(),
                        other => other.to_string(),
                    };
                    ui.label(RichText::new(mode).color(DIM));
                    let (txt, color) = if c.locked { (t("Bloqueado"), WIN) } else { (t("En hover"), DIM) };
                    ui.label(RichText::new(txt).size(12.0).color(color));
                });
            });
            if let Some(Load::Ok(b)) = &s.build {
                ui.add_space(6.0);
                panels::reliability(ui, &b.stats, &self.cfg.build_tier);
            }
            if c.mode == "ranked" {
                ui.add_space(8.0);
                let opts: Vec<(&str, &str)> = POSITIONS.iter().map(|p| (*p, pos_name(p))).collect();
                if let Some(p) = segmented(ui, &opts, &c.pos, 0.0) {
                    let _ = self.tx.send(Cmd::SetPosition(p.to_string()));
                }
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let can = c.locked && matches!(s.build, Some(Load::Ok(_)));
                if primary(ui, can, t("Importar ahora")).on_disabled_hover_text(t("Bloquea el campeón primero")).clicked() {
                    let _ = self.tx.send(Cmd::Import);
                }
                if let Some((ok, msg)) = &s.import_msg {
                    ui.add(egui::Label::new(RichText::new(msg).size(12.0).color(if *ok { WIN } else { LOSS })).wrap());
                }
            });
        });

        let b = match &s.build {
            Some(Load::Ok(b)) => b,
            Some(Load::Err(e)) => {
                card(ui, t("Error"), |ui| ui.label(RichText::new(e).color(LOSS)));
                return;
            }
            _ => {
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(t("Cargando build de OP.GG…")).color(DIM));
                });
                return;
            }
        };
        let Some(data) = s.data.clone() else { return };
        self.own_champ_stats(ui, s, c.id);
        self.counters_card(ui, s, &data, b);

        card(ui, t("Hechizos"), |ui| {
            ui.horizontal(|ui| {
                if let Some((d, f)) = import::spell_order(&b.spells, self.cfg.flash_on_f) {
                    for (key, id) in [("D", d), ("F", f)] {
                        ui.vertical(|ui| {
                            self.entry_icon(ui, &data.spells, id, 42.0);
                            ui.horizontal(|ui| {
                                ui.add_space(11.0);
                                keycap(ui, key);
                            });
                        });
                    }
                }
                // A la derecha: "Destello en [D|F]" (ancho fijo ~170 px).
                ui.add_space((ui.available_width() - 172.0).max(8.0));
                ui.label(RichText::new(t("Destello en")).color(DIM));
                let current = if self.cfg.flash_on_f { "F" } else { "D" };
                if let Some(k) = segmented(ui, &[("D", "D"), ("F", "F")], current, 40.0) {
                    self.cfg.flash_on_f = k == "F";
                    self.save_cfg();
                    if c.locked {
                        let _ = self.tx.send(Cmd::ApplySpells);
                    }
                }
            });
        });

        if b.perks.len() == 9 {
            card(ui, t("Runas"), |ui| {
                for (style, ids, size) in [
                    (b.primary_style, &b.perks[0..4], 34.0),
                    (b.sub_style, &b.perks[4..6], 30.0),
                    (0, &b.perks[6..9], 22.0),
                ] {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        if style > 0 {
                            self.entry_icon(ui, &data.perks, style, 24.0);
                            ui.add_space(4.0);
                        } else {
                            ui.add_space(38.0);
                        }
                        for (i, id) in ids.iter().enumerate() {
                            let sz = if i == 0 && style == b.primary_style { size + 12.0 } else { size };
                            self.entry_icon(ui, &data.perks, *id, sz);
                        }
                    });
                }
            });
        }

        card(ui, t("Objetos"), |ui| {
            for (i, (title, ids)) in import::item_blocks(b, s.support_item).into_iter().enumerate() {
                if ids.is_empty() {
                    continue;
                }
                let title = if i == 0 {
                    t("Iniciales").to_string()
                } else if i == 1 {
                    t("Núcleo").to_string()
                } else {
                    title
                };
                ui.horizontal(|ui| {
                    // Etiqueta en una columna fija para alinear todas las filas.
                    let (r, _) = ui.allocate_exact_size(vec2(64.0, 36.0), Sense::hover());
                    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, &title, FontId::proportional(12.5), DIM);
                    let mut counted: Vec<(i64, usize)> = Vec::new();
                    for id in ids {
                        match counted.iter_mut().find(|(x, _)| *x == id) {
                            Some((_, n)) => *n += 1,
                            None => counted.push((id, 1)),
                        }
                    }
                    for (k, (id, n)) in counted.iter().enumerate() {
                        if i == 1 && k > 0 {
                            ui.label(RichText::new("›").size(16.0).color(BRONZE));
                        }
                        let e = data.items.get(id);
                        let r = self.icon(ui, e.map(|e| e.icon.as_str()).unwrap_or(""), 36.0);
                        if i == 1 {
                            ui.painter().rect_stroke(r.rect, 4.0, Stroke::new(1.0_f32, BRONZE.gamma_multiply(0.7)), egui::StrokeKind::Outside);
                        }
                        if *n > 1 {
                            ui.painter().text(
                                r.rect.right_bottom() - vec2(3.0, 1.0),
                                Align2::RIGHT_BOTTOM,
                                n.to_string(),
                                FontId::proportional(13.0),
                                Color32::WHITE,
                            );
                        }
                        r.on_hover_text(e.map(|e| e.name.as_str()).unwrap_or(""));
                    }
                });
            }
        });

        if !b.skill_order.is_empty() {
            card(ui, t("Habilidades"), |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("Prioridad")).color(DIM));
                    for (i, k) in import::skill_priority(&b.skill_order).iter().enumerate() {
                        if i > 0 {
                            ui.label(RichText::new("›").color(DIM));
                        }
                        keycap(ui, k);
                    }
                });
                ui.add_space(6.0);
                skill_grid(ui, &b.skill_order);
            });
        }
    }

    // ------------------------------------------------------------------ Ajustes

    fn settings_tab(&mut self, ui: &mut egui::Ui, s: &Snapshot) {
        let before = self.cfg.clone();
        card(ui, t("Idioma"), |ui| {
            let name = |code: &str| match Lang::from_code(code) {
                Some(l) => l.native().to_string(),
                None => tf("Automático ({})", &[&crate::i18n::system().native()]),
            };
            let menu = egui::ComboBox::from_id_salt("language").selected_text(name(&self.cfg.language)).width(200.0).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.cfg.language, "auto".to_string(), name("auto"));
                for l in Lang::ALL {
                    ui.selectable_value(&mut self.cfg.language, l.code().to_string(), l.native());
                }
            });
            if menu.inner.is_some() && !self.language_menu_opened {
                self.language_menu_opened = true;
                ui.ctx().request_repaint();
            }
            if self.cfg.language != before.language {
                crate::i18n::set(&self.cfg.language);
                self.settings_info = None;
            }
        });
        // Volver a pedir el perfil propio (al terminar de escribir o cambiar la región).
        let mut reload_own = false;

        card(ui, t("Perfil propio"), |ui| {
            ui.label(RichText::new(t("Se muestra en la pestaña Perfil y se resalta en las partidas.")).size(12.0).color(DIM));
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 98.0).max(120.0);
                let edit = ui.add(egui::TextEdit::singleline(&mut self.cfg.own_riot_id).hint_text(t("Nombre#TAG")).desired_width(w));
                // Al perder el foco (también con Enter), no a cada tecla.
                reload_own |= edit.lost_focus();
                let shown = if self.cfg.own_region.is_empty() { t("Región").to_string() } else { self.cfg.own_region.clone() };
                egui::ComboBox::from_id_salt("own_region").selected_text(shown).width(80.0).show_ui(ui, |ui| {
                    for r in REGIONS {
                        reload_own |= ui.selectable_value(&mut self.cfg.own_region, r.to_string(), r).changed();
                    }
                });
            });
            self.use_client_account(ui, s);
        });

        let mut editing_days = false;
        card(ui, t("Importación automática"), |ui| {
            toggle(ui, &mut self.cfg.import_runes, t("Runas"), "");
            toggle(ui, &mut self.cfg.import_items, t("Objetos (set en la tienda)"), "");
            toggle(ui, &mut self.cfg.import_spells, t("Hechizos de invocador"), "");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(t("Destello en"));
                let current = if self.cfg.flash_on_f { "F" } else { "D" };
                if let Some(k) = segmented(ui, &[("D", "D"), ("F", "F")], current, 40.0) {
                    self.cfg.flash_on_f = k == "F";
                }
            });
            ui.horizontal(|ui| {
                ui.label(t("Datos de la build"));
                // "emerald_plus" es el valor por defecto de OP.GG: no se lista dos veces.
                let label = |tier: &str| if tier.is_empty() { t("Esmeralda+ (por defecto)") } else { logic::build_tier_name(tier) };
                egui::ComboBox::from_id_salt("build_tier").selected_text(label(&self.cfg.build_tier)).width(190.0).show_ui(ui, |ui| {
                    for tier in std::iter::once("").chain(crate::opgg::BUILD_TIERS.into_iter().filter(|x| *x != "emerald_plus")) {
                        ui.selectable_value(&mut self.cfg.build_tier, tier.to_string(), label(tier));
                    }
                });
            });
        });

        card(ui, t("Ventana"), |ui| {
            toggle(ui, &mut self.cfg.auto_open, t("Abrir sola en la selección de campeón"), "");
            ui.label(
                RichText::new(t("Atajos: Ctrl+1…5 cambian de pestaña · Ctrl+F busca · Ctrl + / Ctrl − / Ctrl+0 cambian el zoom."))
                    .size(12.0)
                    .color(DIM),
            );
        });

        card(ui, t("Partida encontrada"), |ui| {
            toggle(
                ui,
                &mut self.cfg.auto_accept,
                t("Aceptar la partida automáticamente"),
                t("Solo acepta la comprobación de partida encontrada: no elige ni bloquea campeones. Funciona con Bronze Planner en segundo plano."),
            );
        });

        let (window_mode, installed) = self.system_texts();
        card(ui, t("En partida"), |ui| {
            if window_mode == Some(0) {
                ui.add(
                    egui::Label::new(
                        RichText::new(t("El juego está en pantalla completa: los overlays solo se ven en modo sin bordes o ventana."))
                            .size(12.0)
                            .color(LOSS),
                    )
                    .wrap(),
                );
                ui.add_space(2.0);
            }
            toggle(
                ui,
                &mut self.cfg.skill_overlay,
                t("Resaltar qué habilidad subir"),
                t("Brillo sobre el botón de subir de nivel. Requiere el juego en modo sin bordes o ventana."),
            );
            toggle(
                ui,
                &mut self.cfg.gold_overlay,
                t("Oro frente al rival (con TAB)"),
                t("Diferencia del valor de los objetos de cada jugador frente al que tiene enfrente en el marcador."),
            );
            if self.cfg.gold_overlay {
                ui.horizontal(|ui| {
                    ui.add_space(42.0);
                    toggle(
                        ui,
                        &mut self.cfg.gold_in_ranked,
                        t("También en clasificatorias"),
                        t("Desactivado por defecto: en clasificatorias no se muestra la diferencia de oro, por prudencia con las normas de Riot. Actívalo bajo tu responsabilidad."),
                    );
                });
            }
            toggle(
                ui,
                &mut self.cfg.team_gold,
                t("Diferencia de oro del equipo (con TAB)"),
                t("Valor total de los objetos de tu equipo frente al rival, con las mismas reglas que la de cada jugador."),
            );
            toggle(
                ui,
                &mut self.cfg.cs_overlay,
                t("CS por minuto frente a un rango"),
                t("Arriba a la derecha durante la partida. La API del juego actualiza el CS de 10 en 10."),
            );
            if self.cfg.cs_overlay {
                ui.horizontal(|ui| {
                    ui.add_space(42.0);
                    toggle(
                        ui,
                        &mut self.cfg.cs_goal,
                        t("CS objetivo en el overlay"),
                        t("CS que deberías llevar en el próximo minuto clave (10, 15, 20…) según el rango de referencia."),
                    );
                });
            }
            toggle(
                ui,
                &mut self.cfg.next_item,
                t("Siguiente objeto del núcleo"),
                t("Icono del siguiente objeto del núcleo de la build importada que aún no tienes, bajo el CS."),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(t("Comparar CS con"));
                let label = |tier: &str| match crate::benchmark::tier_index(tier) {
                    Some(i) => crate::benchmark::tier_name(i).to_string(),
                    None => t("2 rangos por encima").to_string(),
                };
                egui::ComboBox::from_id_salt("cs_target").selected_text(label(&self.cfg.cs_target)).width(175.0).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.cfg.cs_target, "auto".to_string(), label("auto"));
                    for t in crate::benchmark::TIERS {
                        ui.selectable_value(&mut self.cfg.cs_target, t.to_string(), label(t));
                    }
                });
            });
            let days = ui
                .horizontal(|ui| {
                    ui.label(t("Actualizar la tabla cada"));
                    ui.add(egui::DragValue::new(&mut self.cfg.cs_refresh_days).range(0..=90).suffix(t(" días")))
                })
                .inner;
            // Se guarda al soltar o al salir del campo, no en cada frame del arrastre.
            editing_days = days.dragged() || days.has_focus();
            let (bench, _) = self.settings_texts();
            ui.label(RichText::new(bench).size(12.0).color(DIM));
            ui.horizontal(|ui| {
                let busy = self.cs_busy.load(Ordering::Relaxed);
                if ui.add_enabled(!busy, egui::Button::new(t("Actualizar ahora")).small()).clicked() {
                    let (status, flag, ctx) = (self.cs_status.clone(), self.cs_busy.clone(), ui.ctx().clone());
                    flag.store(true, Ordering::Relaxed);
                    *status.lock().unwrap() = t("Actualizando…").into();
                    std::thread::spawn(move || {
                        let text = match crate::benchmark::refresh() {
                            Ok(_) => t("Tabla actualizada.").to_string(),
                            Err(e) => tf("No se pudo actualizar la tabla: {}", &[&e]),
                        };
                        *status.lock().unwrap() = text;
                        flag.store(false, Ordering::Relaxed);
                        ctx.request_repaint();
                    });
                    self.settings_info = None;
                }
                let status = self.cs_status.lock().unwrap().clone();
                if !status.is_empty() {
                    ui.add(egui::Label::new(RichText::new(status).size(12.0).color(DIM)).wrap());
                }
            });
        });

        card(ui, t("Actualizaciones"), |ui| {
            toggle(
                ui,
                &mut self.cfg.auto_update,
                t("Actualizar automáticamente"),
                t("Busca versiones nuevas en GitHub al arrancar y una vez al día. Solo instala las firmadas por el autor, y nunca durante la selección de campeón ni en partida."),
            );
            ui.horizontal(|ui| {
                let busy = self.update_busy.load(Ordering::Relaxed);
                if ui.add_enabled(!busy, egui::Button::new(t("Buscar ahora")).small()).clicked() {
                    let (status, flag, ctx) = (self.update_status.clone(), self.update_busy.clone(), ui.ctx().clone());
                    flag.store(true, Ordering::Relaxed);
                    *status.lock().unwrap() = t("Buscando…").into();
                    std::thread::spawn(move || {
                        let text = match crate::update::check_and_download() {
                            Ok(crate::update::Check::UpToDate(v)) => tf("Tienes la última versión (v{}).", &[&v]),
                            Ok(crate::update::Check::Ready(v)) => tf(
                                "v{} descargada y verificada. Se instalará al cerrar esta ventana (nunca en partida).",
                                &[&v],
                            ),
                            Err(e) => tf("No se pudo comprobar: {}", &[&e]),
                        };
                        *status.lock().unwrap() = text;
                        flag.store(false, Ordering::Relaxed);
                        ctx.request_repaint();
                    });
                    self.settings_info = None;
                }
                let status = self.update_status.lock().unwrap().clone();
                let text = if !status.is_empty() {
                    status
                } else if let (_, Some(v)) = self.settings_texts() {
                    tf("v{} descargada. Se instalará al cerrar esta ventana (nunca en partida).", &[&v])
                } else {
                    tf("Versión actual: v{}", &[&crate::update::CURRENT])
                };
                ui.add(egui::Label::new(RichText::new(text).size(12.0).color(DIM)).wrap());
            });
        });

        if self.cfg != self.saved_cfg && (!editing_days || reload_own) {
            self.save_cfg();
        }
        // Después de guardar: el hilo de datos lee el Riot ID de config.json.
        let own = format!("{}@{}", self.cfg.own_riot_id, self.cfg.own_region);
        if reload_own && riot_id_ok(&self.cfg.own_riot_id) && self.own_sent.as_deref() != Some(own.as_str()) {
            self.load_own();
        }
        card(ui, t("Datos"), |ui| {
            ui.label(RichText::new(t("Builds y perfiles: OP.GG. Iconos: cliente de LoL / CommunityDragon.")).size(12.0).color(DIM));
            if ui.button(t("Abrir carpeta (log y configuración)")).clicked() {
                let _ = std::process::Command::new(crate::win::windows_exe("explorer.exe")).arg(crate::log::data_dir()).spawn();
            }
            if installed {
                self.uninstall_button(ui);
            }
            ui.add_space(4.0);
            ui.label(
                RichText::new(tf("Bronze Planner {} · creado por {}", &[&env!("CARGO_PKG_VERSION"), &env!("CARGO_PKG_AUTHORS")]))
                    .size(12.0)
                    .color(DIM),
            );
        });
    }
}

/// Mensaje centrado para pestañas sin contenido todavía.
fn empty_state(ui: &mut egui::Ui, title: &str, msg: &str) {
    ui.add_space(48.0);
    ui.vertical_centered(|ui| {
        ui.add(egui::Image::from_bytes("bytes://logo.png", egui::load::Bytes::Static(LOGO)).fit_to_exact_size(vec2(44.0, 44.0)).tint(Color32::from_white_alpha(110)));
        ui.add_space(8.0);
        ui.label(RichText::new(title).size(16.0).strong());
        ui.label(RichText::new(msg).color(DIM));
    });
}


/// Rejilla de subida de habilidades: filas Q/W/E/R, columnas niveles 1-18.
fn skill_grid(ui: &mut egui::Ui, order: &[String]) {
    let cell = ((ui.available_width() - 24.0) / order.len().max(1) as f32).clamp(12.0, 20.0);
    let (rect, _) = ui.allocate_exact_size(vec2(24.0 + cell * order.len() as f32, cell * 4.0), Sense::hover());
    let p = ui.painter_at(rect);
    for (row, key) in ["Q", "W", "E", "R"].iter().enumerate() {
        let y = rect.top() + row as f32 * cell;
        p.text(
            egui::pos2(rect.left() + 8.0, y + cell / 2.0),
            Align2::CENTER_CENTER,
            *key,
            FontId::proportional(13.0),
            if *key == "R" { BRONZE } else { DIM },
        );
        for (lvl, k) in order.iter().enumerate() {
            let r = egui::Rect::from_min_size(egui::pos2(rect.left() + 24.0 + lvl as f32 * cell, y), vec2(cell, cell))
                .shrink(1.0);
            if k == key {
                p.rect_filled(r, 4.0, if *key == "R" { BRONZE } else { CYAN.gamma_multiply(0.85) });
                p.text(r.center(), Align2::CENTER_CENTER, (lvl + 1).to_string(), FontId::proportional(cell * 0.55), BG);
            } else {
                p.rect_filled(r, 4.0, PANEL_HI);
            }
        }
    }
}
