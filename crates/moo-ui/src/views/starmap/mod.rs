mod overlays;

pub use overlays::star_color;
use overlays::*;

use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use moo_core::{
    Biome, DiplomaticStance, EmpireId, ExplorationState, FleetId, FleetStatus, Galaxy, GameCommand,
    GameEngine, GameState, ResourceDeposit, StarType, SystemId, BASE_SENSOR_RANGE, JUMP_GATE_ID,
};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas};

const MAX_ZOOM: f32 = 3.5;
const CLICK_RADIUS_PX: f32 = 20.0;
const TOUCH_CLICK_RADIUS_PX: f32 = 32.0;
const TERRITORY_RADIUS_WORLD: f32 = 92.0;
const TERRITORY_SEGMENTS: usize = 48;

/// Umschaltbare Karten-Linse auf der Galaxiekarte (M130).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MapLens {
    #[default]
    Standard,
    Diplomacy,
    TradePiracy,
    Resources,
    RangeSensors,
}

impl MapLens {
    pub const ALL: [Self; 5] = [
        Self::Standard,
        Self::Diplomacy,
        Self::TradePiracy,
        Self::Resources,
        Self::RangeSensors,
    ];

    fn hotkey_num(self) -> &'static str {
        match self {
            Self::Standard => "1",
            Self::Diplomacy => "2",
            Self::TradePiracy => "3",
            Self::Resources => "4",
            Self::RangeSensors => "5",
        }
    }

    fn i18n_key(self) -> &'static str {
        match self {
            Self::Standard => "lens.standard",
            Self::Diplomacy => "lens.diplomacy",
            Self::TradePiracy => "lens.trade_piracy",
            Self::Resources => "lens.resources",
            Self::RangeSensors => "lens.range_sensors",
        }
    }

    fn legend_key(self) -> &'static str {
        match self {
            Self::Standard => "lens.legend.standard",
            Self::Diplomacy => "lens.legend.diplomacy",
            Self::TradePiracy => "lens.legend.trade_piracy",
            Self::Resources => "lens.legend.resources",
            Self::RangeSensors => "lens.legend.range_sensors",
        }
    }
}

/// Gecachte Voronoi-Einfluss-Polygone für politische Grenzen (M130: Neuberechnung nur bei Besitz-/Sichtwechsel).
#[derive(Debug, Clone)]
struct CachedTerritoryPolygon {
    owner: EmpireId,
    world_points: Vec<Pos2>,
}

#[derive(Debug, Clone, Default)]
struct BorderCache {
    seed: u64,
    fingerprint: Vec<(SystemId, EmpireId)>,
    polygons: Vec<CachedTerritoryPolygon>,
}

impl BorderCache {
    fn ensure_updated(&mut self, state: &GameState) {
        let mut sites: Vec<(SystemId, EmpireId, Pos2)> = Vec::new();
        for sys in &state.galaxy.systems {
            if !state.is_explored(sys.id) {
                continue;
            }
            if let Some(col) = state.colonies.iter().find(|c| c.system_id == sys.id) {
                sites.push((sys.id, col.owner, Pos2::new(sys.x, sys.y)));
            } else if state.outposts.contains(&sys.id) {
                sites.push((sys.id, state.empire.id, Pos2::new(sys.x, sys.y)));
            }
        }
        let fp: Vec<(SystemId, EmpireId)> = sites.iter().map(|&(s, e, _)| (s, e)).collect();
        if self.seed == state.seed && self.fingerprint == fp {
            return;
        }
        self.seed = state.seed;
        self.fingerprint = fp;
        self.polygons.clear();

        for (idx, &(_sys_id, owner, center)) in sites.iter().enumerate() {
            let mut pts = Vec::with_capacity(TERRITORY_SEGMENTS);
            for seg in 0..TERRITORY_SEGMENTS {
                let angle =
                    (seg as f32 / TERRITORY_SEGMENTS as f32) * std::f32::consts::TAU;
                let dir = Vec2::new(angle.cos(), angle.sin());
                let mut max_r = TERRITORY_RADIUS_WORLD;
                // Voronoi-Clipping gegen fremde Nachbar-Territorien
                for (o_idx, &(_, other_owner, other_pos)) in sites.iter().enumerate() {
                    if o_idx == idx || other_owner == owner {
                        continue;
                    }
                    let delta = other_pos - center;
                    let proj = delta.x * dir.x + delta.y * dir.y;
                    if proj > 0.001 {
                        let dist_sq = delta.length_sq();
                        let half_plane_t = (dist_sq * 0.5) / proj - 4.0;
                        if half_plane_t < max_r {
                            max_r = half_plane_t.max(18.0);
                        }
                    }
                }
                pts.push(Pos2::new(center.x + dir.x * max_r, center.y + dir.y * max_r));
            }
            self.polygons.push(CachedTerritoryPolygon {
                owner,
                world_points: pts,
            });
        }
    }
}

/// Kamera-Zustand für die 2D-Sternenkarte (reiner UI-State).
#[derive(Debug, Clone)]
pub struct StarmapCamera {
    /// Welt-Mittelpunkt, der in der Mitte des Viewports angezeigt wird.
    pub center: Pos2,
    /// Zoom-Faktor (Pixel pro Galaxie-Einheit).
    pub zoom: f32,
    /// Aktive Karten-Linse (M130).
    pub lens: MapLens,
    /// Ob die Kamera bereits initial auf die Galaxie eingepasst wurde.
    initialized: bool,
    /// Gecachte politische Einfluss-Zonen (M130).
    border_cache: BorderCache,
}

impl Default for StarmapCamera {
    fn default() -> Self {
        Self {
            center: Pos2::ZERO,
            zoom: 1.0,
            lens: MapLens::Standard,
            initialized: false,
            border_cache: BorderCache::default(),
        }
    }
}

impl StarmapCamera {
    /// Markiert die Kamera zum erneuten automatischen Einpassen auf die Galaxie.
    pub fn reset(&mut self) {
        self.initialized = false;
    }

    /// Mindest-Zoom: so klein, dass die Galaxie (mit Padding) in die Fensterhöhe
    /// oder -breite passt. Darunter darf nicht rausgezoomt werden.
    fn fit_zoom(galaxy: &Galaxy, rect: Rect) -> f32 {
        let pad = 40.0;
        let avail_w = (rect.width() - pad * 2.0).max(100.0);
        let avail_h = (rect.height() - pad * 2.0).max(100.0);
        let zoom_x = avail_w / galaxy.width.max(1.0);
        let zoom_y = avail_h / galaxy.height.max(1.0);
        zoom_x.min(zoom_y).clamp(f32::EPSILON, MAX_ZOOM)
    }

    /// Zoomt um den angegebenen Faktor um das aktuelle Kamera-Zentrum.
    pub fn zoom_by(&mut self, factor: f32, galaxy: &Galaxy, rect: Rect) {
        let min_zoom = Self::fit_zoom(galaxy, rect);
        self.zoom = (self.zoom * factor).clamp(min_zoom, MAX_ZOOM);
    }

    fn fit_to_galaxy(&mut self, galaxy: &Galaxy, rect: Rect) {
        self.center = Pos2::new(galaxy.width * 0.5, galaxy.height * 0.5);
        self.zoom = Self::fit_zoom(galaxy, rect);
        self.initialized = true;
    }

    /// Begrenzt die Kamera so, dass die Galaxie den sichtbaren Bereich immer
    /// weitgehend abdeckt und nie ganz aus dem Bild rutscht. Der Overhang
    /// (Viewport darf bis zu 40 % seiner halben Breite/Höhe über die Galaxie
    /// hinausreichen) lässt dem Zoom-Anker an der Maus genügend Spielraum.
    pub fn clamp_center(&mut self, galaxy: &Galaxy, rect: Rect) {
        let half_w = rect.width() / (2.0 * self.zoom);
        let half_h = rect.height() / (2.0 * self.zoom);
        let slack_w = 0.4 * half_w;
        let slack_h = 0.4 * half_h;
        let min_cx = half_w - slack_w;
        let max_cx = galaxy.width - half_w + slack_w;
        self.center.x = if min_cx <= max_cx {
            self.center.x.clamp(min_cx, max_cx)
        } else {
            galaxy.width * 0.5
        };
        let min_cy = half_h - slack_h;
        let max_cy = galaxy.height - half_h + slack_h;
        self.center.y = if min_cy <= max_cy {
            self.center.y.clamp(min_cy, max_cy)
        } else {
            galaxy.height * 0.5
        };
    }

    fn world_to_screen(&self, world: Pos2, rect: Rect) -> Pos2 {
        let screen_center = rect.center();
        let delta = (world - self.center) * self.zoom;
        screen_center + delta
    }

    fn screen_to_world(&self, screen: Pos2, rect: Rect) -> Pos2 {
        let screen_center = rect.center();
        self.center + (screen - screen_center) / self.zoom
    }
}

/// Zeichnet die interaktive 2D-Sternenkarte mit Zoom, Pan, Fog of War, Flotten
/// und Zielwahl. Gibt bei Flottenbefehl ggf. ein `GameCommand::MoveFleet` zurück.
#[allow(clippy::too_many_arguments)]
pub fn draw_starmap(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    camera: &mut StarmapCamera,
    selected: &mut Option<SystemId>,
    selected_fleet: &mut Option<FleetId>,
    open_system_view: &mut Option<SystemId>,
    open_fleet_view: &mut Option<FleetId>,
) -> Option<GameCommand> {
    let mut pending_cmd = None;
    let state = engine.state();
    let galaxy = &state.galaxy;
    let layout = UiLayout::from_ctx(ui.ctx());
    let click_radius = if layout.is_mobile {
        TOUCH_CLICK_RADIUS_PX
    } else {
        CLICK_RADIUS_PX
    };

    let available = ui.available_size();
    let (rect, response) = ui.allocate_exact_size(available, Sense::click_and_drag());

    if rect.width() > 10.0 && rect.height() > 10.0 {
        if !camera.initialized {
            camera.fit_to_galaxy(galaxy, rect);
        } else {
            let min_zoom = StarmapCamera::fit_zoom(galaxy, rect);
            camera.zoom = camera.zoom.clamp(min_zoom, MAX_ZOOM);
        }
    }

    // Escape bricht aktive Flotten-Zielwahl ab; Hotkeys 1-5 schalten Karten-Linsen um (M130).
    if selected_fleet.is_some() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        *selected_fleet = None;
    }
    if !ui.ctx().wants_keyboard_input() {
        ui.input(|i| {
            if i.key_pressed(egui::Key::Num1) {
                camera.lens = MapLens::Standard;
            } else if i.key_pressed(egui::Key::Num2) {
                camera.lens = MapLens::Diplomacy;
            } else if i.key_pressed(egui::Key::Num3) {
                camera.lens = MapLens::TradePiracy;
            } else if i.key_pressed(egui::Key::Num4) {
                camera.lens = MapLens::Resources;
            } else if i.key_pressed(egui::Key::Num5) {
                camera.lens = MapLens::RangeSensors;
            }
        });
    }

    // Pan per Maus-Drag.
    if response.dragged() {
        let delta = response.drag_delta();
        camera.center -= delta / camera.zoom;
    }

    // Zoom per Mausrad oder Pinch-to-Zoom (zentriert auf Pointer/Mitte).
    if response.hovered() {
        let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
        let pinch_zoom = ui.input(|i| i.zoom_delta());
        let zoom_factor = if (pinch_zoom - 1.0).abs() > 0.001 {
            Some(pinch_zoom.clamp(0.5, 2.0))
        } else if scroll_y.abs() > 0.01 {
            Some((1.0 + scroll_y * 0.0015).clamp(0.5, 2.0))
        } else {
            None
        };
        if let Some(factor) = zoom_factor {
            let pointer_pos = ui
                .input(|i| i.pointer.hover_pos())
                .unwrap_or_else(|| rect.center());
            let world_before = camera.screen_to_world(pointer_pos, rect);
            let min_zoom = StarmapCamera::fit_zoom(galaxy, rect);
            camera.zoom = (camera.zoom * factor).clamp(min_zoom, MAX_ZOOM);
            let world_after = camera.screen_to_world(pointer_pos, rect);
            camera.center += world_before - world_after;
        }
    }

    camera.clamp_center(galaxy, rect);

    let hovered_pos = response.hover_pos();
    let hovered_system =
        hovered_pos.and_then(|pos| pick_system(state, camera, rect, pos, click_radius));

    // Klick-Interaktion: im Zielwahl-Modus Flotte schicken, sonst Flotten-Icon oder System anklicken.
    if response.clicked() {
        if let Some(click_pos) = response.interact_pointer_pos() {
            if let Some(fleet_id) = *selected_fleet {
                let clicked_sys = pick_system(state, camera, rect, click_pos, click_radius);
                if let Some(target_system) = clicked_sys {
                    pending_cmd = Some(GameCommand::MoveFleet {
                        fleet_id,
                        target_system,
                    });
                    *selected = Some(target_system);
                }
                *selected_fleet = None;
            } else if let Some((clicked_fleet_id, sys_id)) =
                pick_orbiting_fleet(engine, camera, rect, click_pos, layout.is_mobile)
            {
                *selected = Some(sys_id);
                *open_fleet_view = Some(clicked_fleet_id);
            } else {
                let clicked_sys = pick_system(state, camera, rect, click_pos, click_radius);
                *selected = clicked_sys;
                if let Some(sys_id) = clicked_sys {
                    if state.is_explored(sys_id) {
                        *open_system_view = Some(sys_id);
                    }
                }
            }
        }
    }

    // Rechtsklick mit aktiver Flotte schickt sie ebenfalls direkt zum angeklickten System.
    if response.secondary_clicked() {
        if let (Some(fleet_id), Some(click_pos)) = (*selected_fleet, response.interact_pointer_pos())
        {
            if let Some(target_system) = pick_system(state, camera, rect, click_pos, click_radius)
            {
                pending_cmd = Some(GameCommand::MoveFleet {
                    fleet_id,
                    target_system,
                });
                *selected_fleet = None;
            }
        }
    }

    let painter = ui.painter_at(rect);

    // Weltraum-Hintergrund + Parallax-Sternenhintergrund (M21).
    painter.rect_filled(rect, 0.0, Color32::from_rgb(8, 11, 20));
    draw_parallax_starfield(&painter, camera, rect);

    // Nebel, Wurmlöcher & Orion-Aura zeichnen (M21/M49/M50).
    draw_nebulae_and_wormholes(&painter, state, sprites, i18n, camera, rect);

    // M130: Politische Einfluss-Zonen (gecacht, respektiert Fog of War)
    camera.border_cache.ensure_updated(state);
    draw_political_borders(&painter, state, camera, rect);

    // Dyson-Sphären-Ringe & Pixelart-Sprite um erkundete Sterne mit Megastrukturen zeichnen (M29/M30/M54).
    for (&sys_id, inst) in &state.megastructures {
        if !state.is_explored(sys_id) {
            continue;
        }
        if let Some(sys) = galaxy.system(sys_id) {
            let p = camera.world_to_screen(Pos2::new(sys.x, sys.y), rect);
            let ring_r = 14.0_f32 + f32::from(inst.completed_stage) * 2.5_f32;
            let ring_color = if inst.completed_stage >= 4 {
                Color32::from_rgb(255, 225, 85)
            } else {
                Color32::from_rgb(95, 220, 255)
            };
            painter.circle_stroke(p, ring_r, Stroke::new(2.2_f32, ring_color));
            if inst.completed_stage >= 3 {
                painter.circle_stroke(
                    p,
                    ring_r + 3.5_f32,
                    Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 215, 95, 160)),
                );
            }
            if let Some(tex) = sprites.dyson_sphere() {
                let s_rect = Rect::from_center_size(p, Vec2::splat(26.0));
                let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                painter.image(tex.id(), s_rect, uv, Color32::WHITE);
            }
        }
    }

    // Dezentes Koordinatengitter innerhalb der Galaxie-Grenzen.
    draw_galaxy_grid(&painter, camera, rect);

    // Flugrouten für Flotten im Transit zeichnen (unter den Sternen).
    draw_transit_fleets(&painter, engine, i18n, camera, rect);

    // M107 / M130: Animierte Handelsrouten-Linien, Frachter-Konvois & Piraten-Risikozonen
    let anim_t = (ui.ctx().input(|i| i.time) * 0.25).fract() as f32;
    let trade_lens = camera.lens == MapLens::TradePiracy;
    for (r_idx, route) in state.market.trade_routes.iter().enumerate() {
        let from_sys = state
            .colonies
            .iter()
            .find(|c| c.id == route.from_colony)
            .and_then(|c| galaxy.system(c.system_id));
        let to_sys = state
            .colonies
            .iter()
            .find(|c| c.id == route.to_colony)
            .and_then(|c| galaxy.system(c.system_id));
        if let (Some(a), Some(b)) = (from_sys, to_sys) {
            let p0 = camera.world_to_screen(Pos2::new(a.x, a.y), rect);
            let p1 = camera.world_to_screen(Pos2::new(b.x, b.y), rect);
            let width = if trade_lens { 3.0_f32 } else { 1.5_f32 };
            let alpha = if trade_lens { 230 } else { 130 };
            let line_col = if route.escort_fleet.is_some() {
                Color32::from_rgba_unmultiplied(115, 225, 165, alpha)
            } else {
                Color32::from_rgba_unmultiplied(245, 200, 85, alpha)
            };
            painter.line_segment([p0, p1], Stroke::new(width, line_col));
            let phase = (anim_t + (r_idx as f32 * 0.31)).fract();
            let cx = p0.x + (p1.x - p0.x) * phase;
            let cy = p0.y + (p1.y - p0.y) * phase;
            let dot_col = if route.escort_fleet.is_some() {
                Color32::from_rgb(130, 245, 175)
            } else {
                Color32::from_rgb(255, 215, 95)
            };
            painter.circle_filled(
                Pos2::new(cx, cy),
                if trade_lens { 4.8_f32 } else { 3.4_f32 },
                dot_col,
            );
            // Piraten-Risikozone bei uneskortierten Handelsrouten in der Handels-Linse
            if trade_lens && route.escort_fleet.is_none() {
                let mid = Pos2::new((p0.x + p1.x) * 0.5, (p0.y + p1.y) * 0.5);
                let pulse = 18.0 + (anim_t * std::f32::consts::TAU).sin().abs() * 8.0;
                painter.circle_filled(
                    mid,
                    pulse,
                    Color32::from_rgba_unmultiplied(245, 85, 75, 42),
                );
                painter.circle_stroke(
                    mid,
                    pulse,
                    Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(255, 120, 95, 190)),
                );
            }
        }
    }

    // Treibstoff-Reichweiten-Kreise & Sensorradien (bei gewählter Flotte ODER in der Linse „Reichweite & Sensoren“, M130)
    let range_lens = camera.lens == MapLens::RangeSensors;
    if selected_fleet.is_some() || range_lens {
        let range_world = selected_fleet
            .map_or_else(|| engine.player_fuel_range(), |fid| state.fleet_fuel_range(fid));
        let range_px = range_world * camera.zoom;
        let range_stroke = Stroke::new(
            if range_lens { 1.8_f32 } else { 1.2_f32 },
            Color32::from_rgba_unmultiplied(90, 210, 255, if range_lens { 145 } else { 70 }),
        );
        let sensor_px = BASE_SENSOR_RANGE * camera.zoom;
        let sensor_stroke = Stroke::new(
            1.2_f32,
            Color32::from_rgba_unmultiplied(120, 245, 185, 95),
        );
        for system in &galaxy.systems {
            let is_supply_hub = state
                .colonies
                .iter()
                .any(|c| c.system_id == system.id && c.owner == state.empire.id)
                || state.outposts.contains(&system.id);
            if is_supply_hub {
                let center = camera.world_to_screen(Pos2::new(system.x, system.y), rect);
                painter.circle_stroke(center, range_px, range_stroke);
                if range_lens {
                    painter.circle_stroke(center, sensor_px, sensor_stroke);
                }
            }
        }
        if range_lens {
            // Aktive Sensorradien um eigene Flotten & Sternentor-Verbindungen hervorheben
            for fleet in &state.fleets {
                if fleet.owner != state.empire.id {
                    continue;
                }
                if let Some(sys_id) = fleet.orbiting_system() {
                    if let Some(sys) = galaxy.system(sys_id) {
                        let center = camera.world_to_screen(Pos2::new(sys.x, sys.y), rect);
                        painter.circle_stroke(center, sensor_px, sensor_stroke);
                    }
                }
            }
            let gate_systems: Vec<Pos2> = state
                .megastructures
                .iter()
                .filter(|(_, inst)| {
                    inst.structure_id.as_str() == JUMP_GATE_ID && inst.completed_stage >= 1
                })
                .filter_map(|(&sid, _)| galaxy.system(sid))
                .map(|s| camera.world_to_screen(Pos2::new(s.x, s.y), rect))
                .collect();
            for i in 0..gate_systems.len() {
                for j in (i + 1)..gate_systems.len() {
                    painter.line_segment(
                        [gate_systems[i], gate_systems[j]],
                        Stroke::new(2.2_f32, Color32::from_rgba_unmultiplied(110, 245, 255, 195)),
                    );
                }
            }
            for wh in &galaxy.wormholes {
                if state.is_explored(wh.from) || state.is_explored(wh.to) {
                    if let (Some(a), Some(b)) = (galaxy.system(wh.from), galaxy.system(wh.to)) {
                        let p0 = camera.world_to_screen(Pos2::new(a.x, a.y), rect);
                        let p1 = camera.world_to_screen(Pos2::new(b.x, b.y), rect);
                        painter.line_segment(
                            [p0, p1],
                            Stroke::new(2.6_f32, Color32::from_rgba_unmultiplied(215, 130, 255, 225)),
                        );
                    }
                }
            }
        }
    }

    // Zielwahl-Vorschau-Linie zeichnen.
    if let (Some(fleet_id), Some(target_id)) = (*selected_fleet, hovered_system) {
        if let Some(fleet) = state.fleet(fleet_id) {
            if let Some(origin_id) = fleet.orbiting_system() {
                if origin_id != target_id {
                    if let (Some(origin), Some(dest)) =
                        (galaxy.system(origin_id), galaxy.system(target_id))
                    {
                        let p0 = camera.world_to_screen(Pos2::new(origin.x, origin.y), rect);
                        let p1 = camera.world_to_screen(Pos2::new(dest.x, dest.y), rect);
                        let in_range = state.is_system_in_fleet_fuel_range(fleet_id, target_id);
                        let line_color = if in_range {
                            Color32::from_rgb(255, 220, 95)
                        } else {
                            Color32::from_rgb(255, 100, 100)
                        };
                        if galaxy.hyperlane_mode {
                            if let Some(path) = galaxy.find_hyperlane_path(origin_id, target_id) {
                                for leg in path.windows(2) {
                                    if let (Some(a), Some(b)) =
                                        (galaxy.system(leg[0]), galaxy.system(leg[1]))
                                    {
                                        let la = camera.world_to_screen(Pos2::new(a.x, a.y), rect);
                                        let lb = camera.world_to_screen(Pos2::new(b.x, b.y), rect);
                                        painter.line_segment(
                                            [la, lb],
                                            Stroke::new(2.0_f32, line_color),
                                        );
                                    }
                                }
                            } else {
                                painter.line_segment([p0, p1], Stroke::new(1.8_f32, line_color));
                            }
                        } else {
                            painter.line_segment([p0, p1], Stroke::new(1.8_f32, line_color));
                        }
                        let mid = Pos2::new((p0.x + p1.x) * 0.5, (p0.y + p1.y) * 0.5 - 8.0);
                        if !in_range {
                            painter.text(
                                mid,
                                Align2::CENTER_BOTTOM,
                                i18n.t("starmap.out_of_range"),
                                FontId::proportional(12.0),
                                Color32::from_rgb(255, 120, 120),
                            );
                        } else if let Some(turns) =
                            engine.estimate_fleet_travel_turns(fleet_id, target_id)
                        {
                            painter.text(
                                mid,
                                Align2::CENTER_BOTTOM,
                                i18n.tf("starmap.turns_short", &[("turns", &turns.to_string())]),
                                FontId::proportional(12.0),
                                Color32::from_rgb(255, 230, 125),
                            );
                        }
                    }
                }
            }
        }
    }

    // Sternensysteme zeichnen (M54: 3-stufiger Fog of War — Unknown komplett verborgen).
    for system in &galaxy.systems {
        let vis = state.exploration_state(system.id);
        if vis == ExplorationState::Unknown {
            continue;
        }
        let pos = camera.world_to_screen(Pos2::new(system.x, system.y), rect);
        if !rect.expand(48.0).contains(pos) {
            continue;
        }

        let explored = vis == ExplorationState::Explored;
        let base_color = if explored {
            star_color(system.star_type)
        } else {
            Color32::from_rgb(105, 118, 145)
        };
        let core_radius = if explored {
            (5.5 * camera.zoom.sqrt()).clamp(3.5, 9.0)
        } else {
            (4.2 * camera.zoom.sqrt()).clamp(2.8, 7.0)
        };
        let is_selected = *selected == Some(system.id);
        let is_hovered = hovered_system == Some(system.id);

        // Äußerer Schein — mehrstufiger Verlauf statt Flachfüllung (M95).
        let glow_alpha = if explored { 45 } else { 20 };
        for (mult, alpha_scale) in [(3.6_f32, 0.35_f32), (2.8, 0.55), (2.1, 1.0)] {
            let alpha = (glow_alpha as f32 * alpha_scale) as u8;
            painter.circle_filled(
                pos,
                core_radius * mult,
                Color32::from_rgba_unmultiplied(
                    base_color.r(),
                    base_color.g(),
                    base_color.b(),
                    alpha,
                ),
            );
        }

        // Sternkern + heißer Hot-Center.
        painter.circle_filled(pos, core_radius, base_color);
        painter.circle_filled(
            pos,
            (core_radius * 0.45).max(1.2),
            Color32::from_rgba_unmultiplied(255, 255, 255, if explored { 235 } else { 140 }),
        );

        // M92: Visuelle Ringe/Effekte für besondere Sternentypen & Gefahren-Systeme.
        if explored {
            if let Some(hazard) = system.hazard {
                match hazard {
                    moo_core::SystemHazard::Pulsar => {
                        painter.circle_stroke(
                            pos,
                            core_radius + 5.5,
                            Stroke::new(1.4_f32, Color32::from_rgb(90, 240, 255)),
                        );
                    }
                    moo_core::SystemHazard::BlackHole => {
                        painter.circle_filled(pos, core_radius * 0.85, Color32::from_rgb(8, 8, 16));
                        painter.circle_stroke(
                            pos,
                            core_radius + 3.5,
                            Stroke::new(1.8_f32, Color32::from_rgb(190, 105, 255)),
                        );
                    }
                    moo_core::SystemHazard::NeutronStar => {
                        painter.circle_stroke(
                            pos,
                            core_radius + 4.5,
                            Stroke::new(1.5_f32, Color32::from_rgb(215, 235, 255)),
                        );
                    }
                    moo_core::SystemHazard::IonStorm => {
                        painter.circle_stroke(
                            pos,
                            core_radius + 5.5,
                            Stroke::new(1.4_f32, Color32::from_rgb(255, 185, 65)),
                        );
                    }
                }
            }
            // M118: Auffälliger goldener Spezial-Marker für Galaktische Naturwunder
            if system.wonder.is_some() {
                painter.circle_stroke(
                    pos,
                    core_radius + 7.0,
                    Stroke::new(1.8_f32, Color32::from_rgb(255, 222, 90)),
                );
                painter.circle_stroke(
                    pos,
                    core_radius + 10.0,
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 235, 145, 160)),
                );
                painter.text(
                    Pos2::new(pos.x, pos.y - core_radius - 12.0),
                    Align2::CENTER_BOTTOM,
                    "✦",
                    FontId::proportional(13.0),
                    Color32::from_rgb(255, 230, 110),
                );
            }
        }

        // M106: Kompakte strategische Ressourcen-Icons direkt neben erkundeten Systemen
        if explored && camera.zoom >= 0.45 {
            if let Some(dep) = system.planets.iter().find_map(|p| p.deposit) {
                let (tag, col) = match dep {
                    moo_core::ResourceDeposit::RichOreVeins => ("Fe", Color32::from_rgb(215, 155, 105)),
                    moo_core::ResourceDeposit::CrystalVeins => ("Cr", Color32::from_rgb(175, 130, 255)),
                    moo_core::ResourceDeposit::Helium3Pockets => ("He", Color32::from_rgb(105, 220, 255)),
                    moo_core::ResourceDeposit::ExoticSpores => ("Bio", Color32::from_rgb(120, 235, 145)),
                };
                painter.text(
                    Pos2::new(pos.x + core_radius + 5.0, pos.y - core_radius - 2.0),
                    Align2::LEFT_CENTER,
                    tag,
                    FontId::proportional(9.5),
                    col,
                );
            }
        }

        // M105: Dezente Markierung für eigene Versorgungs-Außenposten
        if explored && state.outposts.contains(&system.id) {
            painter.circle_stroke(
                pos,
                core_radius + 6.0,
                Stroke::new(1.6_f32, Color32::from_rgb(95, 225, 210)),
            );
        }

        // M99: Rotes Blockade-Symbol für belagerte Kolonien im System
        if explored
            && state
                .colonies
                .iter()
                .any(|c| c.system_id == system.id && state.blockaded_colonies.contains(&c.id))
        {
            painter.circle_stroke(
                pos,
                core_radius + 8.0,
                Stroke::new(2.0_f32, Color32::from_rgb(255, 75, 75)),
            );
        }

        // Dezenter Entdeckungs-Ring für `Detected`-Systeme.
        if !explored {
            painter.circle_stroke(
                pos,
                core_radius + 3.0,
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(120, 140, 175, 110)),
            );
        }

        // Kolonie-Ring für eigene besiedelte Systeme.
        if state.system_has_colony(system.id) {
            painter.circle_stroke(
                pos,
                core_radius + 3.0,
                Stroke::new(1.6_f32, Color32::from_rgb(80, 225, 145)),
            );
        }

        // Auswahl- oder Hover-Ring.
        if is_selected {
            painter.circle_stroke(
                pos,
                core_radius + 7.0,
                Stroke::new(2.0_f32, Color32::from_rgb(90, 220, 255)),
            );
        } else if is_hovered {
            let hover_color = if selected_fleet.is_some() {
                Color32::from_rgb(255, 220, 95)
            } else {
                Color32::from_rgba_unmultiplied(200, 220, 255, 160)
            };
            painter.circle_stroke(pos, core_radius + 5.5, Stroke::new(1.4_f32, hover_color));
        }

        // Orbitierende Flotten nur innerhalb aktiver Sensorreichweite oder bei eigenen Flotten anzeigen (M54).
        let orbiting: Vec<_> = state
            .fleets_orbiting(system.id)
            .into_iter()
            .filter(|f| state.is_fleet_visible(f))
            .collect();
        let orbiting_count = orbiting.len();
        if let Some(lead_fleet) = orbiting.first() {
            let is_hostile = lead_fleet.owner != state.empire.id;
            let marker_pos = pos + Vec2::new(core_radius + 11.0, -core_radius - 5.0);
            if let Some(tex) = lead_fleet
                .ships
                .first()
                .and_then(|s| sprites.ship(&s.hull_id, is_hostile))
            {
                let sprite_rect = Rect::from_center_size(marker_pos, Vec2::splat(28.0));
                painter.image(
                    tex.id(),
                    sprite_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else {
                draw_ship_triangle(&painter, marker_pos, Vec2::new(0.0, -1.0), 5.5);
            }
            if orbiting_count > 1 {
                let badge_color = if is_hostile {
                    Color32::from_rgb(255, 130, 130)
                } else {
                    Color32::from_rgb(130, 235, 255)
                };
                painter.text(
                    marker_pos + Vec2::new(10.0, 0.0),
                    Align2::LEFT_CENTER,
                    format!("{orbiting_count}"),
                    FontId::proportional(10.0),
                    badge_color,
                );
            }
        }

        // Systemname erst nach Erkundung anzeigen (M49/M54/M77: bei starkem Herauszoomen nur Auswahl/Hover).
        if camera.zoom >= 0.20 || is_selected || is_hovered {
            let label_pos = pos + Vec2::new(0.0, core_radius + 11.0);
            let label_text = if explored {
                system.name.clone()
            } else {
                "?".to_string()
            };
            let label_color = if is_selected {
                Color32::from_rgb(180, 240, 255)
            } else if explored {
                Color32::from_rgb(185, 195, 215)
            } else {
                Color32::from_rgb(115, 125, 145)
            };
            painter.text(
                label_pos,
                Align2::CENTER_TOP,
                label_text,
                FontId::proportional(12.0),
                label_color,
            );
        }
    }

    // Bedienhinweis unten links (auf Mobile kompakter).
    let hint = if selected_fleet.is_some() {
        i18n.t("starmap.hint_fleet_target").to_string()
    } else if layout.is_mobile {
        let zoom_pct = format!("{:.0}", camera.zoom * 100.0);
        i18n.tf("starmap.hint_mobile", &[("zoom", &zoom_pct)])
    } else {
        let zoom_pct = format!("{:.0}", camera.zoom * 100.0);
        i18n.tf("starmap.hint_default", &[("zoom", &zoom_pct)])
    };
    let hint_color = if selected_fleet.is_some() {
        Color32::from_rgb(255, 225, 110)
    } else {
        Color32::from_rgba_unmultiplied(160, 175, 200, 170)
    };
    painter.text(
        Pos2::new(rect.left() + 10.0, rect.bottom() - 10.0),
        Align2::LEFT_BOTTOM,
        hint,
        FontId::proportional(11.0),
        hint_color,
    );

    // Touch-freundliche +/- Zoom- & Zentrieren-Buttons unten rechts auf der Sternenkarte.
    let btn_size = if layout.is_mobile { 42.0 } else { 28.0 };
    let pad = 10.0;
    let controls_pos = Pos2::new(
        rect.right() - btn_size - pad,
        rect.bottom() - (btn_size * 3.0 + 16.0) - pad,
    );
    egui::Area::new(egui::Id::new("starmap_zoom_controls"))
        .fixed_pos(controls_pos)
        .show(ui.ctx(), |ui| {
            ui.vertical(|ui| {
                if ui
                    .add_sized([btn_size, btn_size], egui::Button::new("+"))
                    .clicked()
                {
                    camera.zoom_by(1.25, galaxy, rect);
                }
                if ui
                    .add_sized([btn_size, btn_size], egui::Button::new("−"))
                    .clicked()
                {
                    camera.zoom_by(0.8, galaxy, rect);
                }
                if ui
                    .add_sized([btn_size, btn_size], egui::Button::new("⌖"))
                    .on_hover_text(i18n.t("app.center"))
                    .clicked()
                {
                    camera.reset();
                }
                camera.clamp_center(galaxy, rect);
            });
        });

    // Interaktive Minimap links unten (auf Desktop/Tablet).
    if rect.width() >= 640.0 {
        draw_minimap(ui, engine, i18n, camera, rect);
    }

    // M130: Ressourcen-Overlay-Badges über erkundeten Sternen
    if camera.lens == MapLens::Resources {
        draw_resource_lens_badges(&painter, state, i18n, camera, rect);
    }

    // M130: Umschaltbare Karten-Linsen-Toolbar (1-5) + Legende am unteren Rand
    draw_lens_toolbar(ui.ctx(), camera, i18n, layout.is_mobile);

    pending_cmd
}

