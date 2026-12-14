mod camera;
mod overlays;

pub use camera::{MapLens, StarmapCamera};
use camera::*;
pub use overlays::star_color;
use overlays::*;

use std::time::Duration;

use egui::{Align2, Color32, CursorIcon, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use moo_core::{
    Biome, ColonyId, DiplomaticStance, EmpireId, ExplorationState, FleetId, FleetStatus,
    GameCommand, GameEngine, GameState, ResourceDeposit, StarType, SystemId, BASE_SENSOR_RANGE,
    JUMP_GATE_ID,
};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas};

const CLICK_RADIUS_PX: f32 = 20.0;
const TOUCH_CLICK_RADIUS_PX: f32 = 32.0;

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
    open_colony: &mut Option<ColonyId>,
    open_fleet_view: &mut Option<FleetId>,
    map_hotkeys_enabled: bool,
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

    let (time, dt) = ui.ctx().input(|i| (i.time, i.unstable_dt));

    if rect.width() > 10.0 && rect.height() > 10.0 {
        if !camera.is_initialized() {
            camera.fit_to_galaxy(galaxy, rect);
        } else {
            let min_zoom = StarmapCamera::fit_zoom(galaxy, rect);
            camera.zoom = camera.zoom.clamp(min_zoom, MAX_ZOOM);
        }
    }

    // M137: Tastatur-Steuerung auf der Galaxiekarte (WASD/Pfeiltasten Pan, +/- Zoom, H/Pos1 Heimatwelt, Alt+1-5 Linsen).
    if map_hotkeys_enabled && !ui.ctx().wants_keyboard_input() {
        let mut pan_dir = Vec2::ZERO;
        let mut zoom_in = false;
        let mut zoom_out = false;
        ui.input(|i| {
            if i.modifiers.alt {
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
            }
            if i.key_down(egui::Key::W) || i.key_down(egui::Key::ArrowUp) {
                pan_dir.y -= 1.0;
            }
            if i.key_down(egui::Key::S) || i.key_down(egui::Key::ArrowDown) {
                pan_dir.y += 1.0;
            }
            if i.key_down(egui::Key::A) || i.key_down(egui::Key::ArrowLeft) {
                pan_dir.x -= 1.0;
            }
            if i.key_down(egui::Key::D) || i.key_down(egui::Key::ArrowRight) {
                pan_dir.x += 1.0;
            }
            if i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals) {
                zoom_in = true;
            }
            if i.key_pressed(egui::Key::Minus) {
                zoom_out = true;
            }
            if i.key_pressed(egui::Key::H) || i.key_pressed(egui::Key::Home) {
                if let Some(home_col) = state.colonies.iter().find(|c| c.owner == state.empire.id) {
                    camera.focus_on_system(galaxy, home_col.system_id);
                    *selected = Some(home_col.system_id);
                }
            }
        });
        if pan_dir != Vec2::ZERO {
            let pan_speed_px = 460.0_f32;
            let step = pan_dir.normalized() * (pan_speed_px * dt.clamp(0.0, 0.05) / camera.zoom);
            camera.cancel_animation();
            camera.center += step;
            ui.ctx().request_repaint();
        }
        if zoom_in {
            camera.smooth_zoom_by(1.18, galaxy, rect);
        }
        if zoom_out {
            camera.smooth_zoom_by(0.84, galaxy, rect);
        }
    }

    // Pan per Maus-Drag (bricht laufende Kamera-Animation sofort ab).
    if response.dragged() {
        let delta = response.drag_delta();
        camera.cancel_animation();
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
            camera.cancel_animation();
            camera.zoom = (camera.zoom * factor).clamp(min_zoom, MAX_ZOOM);
            let world_after = camera.screen_to_world(pointer_pos, rect);
            camera.center += world_before - world_after;
        }
    }

    // M135: Sanfte Kamera-Interpolation (Lerp).
    let camera_animating = if rect.width() > 10.0 && rect.height() > 10.0 {
        camera.update_animation(dt, galaxy, rect)
    } else {
        false
    };
    if camera_animating {
        ui.ctx().request_repaint();
    } else {
        // Dezente Ambient-Animationen (Pulsieren, gestrichelte Flugrouten, Funkeln) sparsam takten.
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    }

    camera.clamp_center(galaxy, rect);

    let hovered_pos = response.hover_pos();
    let hovered_fleet = if selected_fleet.is_none() {
        hovered_pos.and_then(|pos| pick_orbiting_fleet(engine, camera, rect, pos, layout.is_mobile))
    } else {
        None
    };
    let hovered_system = if hovered_fleet.is_some() {
        None
    } else {
        hovered_pos.and_then(|pos| pick_system(state, camera, rect, pos, click_radius))
    };
    if hovered_fleet.is_some() || hovered_system.is_some() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    // Doppelklick auf einen erkundeten Stern öffnet direkt System-Ansicht (bei genau einer eigenen Kolonie direkt Planeten-Screen) (M137).
    if response.double_clicked() && selected_fleet.is_none() {
        if let Some(click_pos) = response.interact_pointer_pos() {
            if let Some(sys_id) = pick_system(state, camera, rect, click_pos, click_radius) {
                *selected = Some(sys_id);
                if state.is_explored(sys_id) {
                    *open_system_view = Some(sys_id);
                    let player_cols: Vec<ColonyId> = state
                        .colonies
                        .iter()
                        .filter(|c| c.system_id == sys_id && c.owner == state.empire.id)
                        .map(|c| c.id)
                        .collect();
                    if player_cols.len() == 1 {
                        *open_colony = Some(player_cols[0]);
                    }
                }
            }
        }
    } else if response.clicked() {
        // Einfachklick: im Zielwahl-Modus Flotte schicken, sonst Flotten-Icon öffnen oder Stern selektieren.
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
            }
        }
    }

    // M137: Rechtsklick bricht aktive Modi ab (Flotten-Bewegungsmodus) oder hebt die aktuelle Auswahl auf.
    if response.secondary_clicked() {
        if selected_fleet.is_some() {
            *selected_fleet = None;
        } else {
            *selected = None;
        }
    }

    let painter = ui.painter_at(rect);

    // Weltraum-Hintergrund + 3-Ebenen-Parallax-Sternenhintergrund (M21/M135, deterministisch aus Seed).
    painter.rect_filled(rect, 0.0, Color32::from_rgb(8, 11, 20));
    draw_parallax_starfield(&painter, camera, rect, state.seed, time);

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

    // Flugrouten für Flotten im Transit zeichnen (unter den Sternen, M135: gestrichelt + Pfeil + ETA-Badge).
    draw_transit_fleets(&painter, engine, i18n, camera, rect, time);

    // M107 / M130: Animierte Handelsrouten-Linien, Frachter-Konvois & Piraten-Risikozonen
    let anim_t = (time * 0.25).fract() as f32;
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
                    "★",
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

        // M135: Dezenter Lichtkranz um besiedelte Systeme (Spieler & bekannte KI-Kolonien).
        if explored {
            if let Some(col) = state.colonies.iter().find(|c| c.system_id == system.id) {
                let halo_col = empire_border_color(state, col.owner, MapLens::Standard);
                painter.circle_filled(
                    pos,
                    core_radius + 11.0,
                    Color32::from_rgba_unmultiplied(halo_col.r(), halo_col.g(), halo_col.b(), 16),
                );
                painter.circle_filled(
                    pos,
                    core_radius + 6.5,
                    Color32::from_rgba_unmultiplied(halo_col.r(), halo_col.g(), halo_col.b(), 26),
                );
                if col.owner == state.empire.id {
                    painter.circle_stroke(
                        pos,
                        core_radius + 3.0,
                        Stroke::new(1.6_f32, Color32::from_rgb(80, 225, 145)),
                    );
                } else {
                    painter.circle_stroke(
                        pos,
                        core_radius + 3.0,
                        Stroke::new(
                            1.4_f32,
                            Color32::from_rgba_unmultiplied(
                                halo_col.r(),
                                halo_col.g(),
                                halo_col.b(),
                                185,
                            ),
                        ),
                    );
                }
            }
        }

        // M135: Sanftes Pulsieren um das ausgewählte System & klares Hover-Highlight.
        if is_selected {
            let pulse = ((time as f32) * 3.0).sin() * 0.5 + 0.5;
            let outer_r = core_radius + 7.5 + pulse * 3.5;
            let outer_alpha = (165.0 - pulse * 90.0) as u8;
            painter.circle_stroke(
                pos,
                outer_r,
                Stroke::new(
                    1.4_f32,
                    Color32::from_rgba_unmultiplied(90, 220, 255, outer_alpha),
                ),
            );
            painter.circle_stroke(
                pos,
                core_radius + 6.5,
                Stroke::new(2.0_f32, Color32::from_rgb(100, 228, 255)),
            );
        }
        if is_hovered {
            let hover_color = if selected_fleet.is_some() {
                Color32::from_rgb(255, 220, 95)
            } else {
                Color32::from_rgba_unmultiplied(210, 235, 255, 220)
            };
            painter.circle_filled(
                pos,
                core_radius + 8.5,
                Color32::from_rgba_unmultiplied(
                    hover_color.r(),
                    hover_color.g(),
                    hover_color.b(),
                    28,
                ),
            );
            painter.circle_stroke(pos, core_radius + 6.0, Stroke::new(1.8_f32, hover_color));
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
            let is_fleet_hovered = hovered_fleet
                .is_some_and(|(fid, sid)| fid == lead_fleet.id && sid == system.id);
            let marker_pos = pos + Vec2::new(core_radius + 11.0, -core_radius - 5.0);
            if is_fleet_hovered {
                let hl_col = if is_hostile {
                    Color32::from_rgb(255, 130, 120)
                } else {
                    Color32::from_rgb(120, 235, 255)
                };
                painter.circle_filled(
                    marker_pos,
                    15.5,
                    Color32::from_rgba_unmultiplied(hl_col.r(), hl_col.g(), hl_col.b(), 38),
                );
                painter.circle_stroke(marker_pos, 15.5, Stroke::new(1.6_f32, hl_col));
            }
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
            } else if is_hovered {
                Color32::from_rgb(235, 245, 255)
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
                    camera.smooth_zoom_by(1.25, galaxy, rect);
                }
                if ui
                    .add_sized([btn_size, btn_size], egui::Button::new("−"))
                    .clicked()
                {
                    camera.smooth_zoom_by(0.8, galaxy, rect);
                }
                if ui
                    .add_sized([btn_size, btn_size], egui::Button::new("⌖"))
                    .on_hover_text(i18n.t("app.center"))
                    .clicked()
                {
                    camera.smooth_fit_to_galaxy(galaxy, rect);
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

    // M136: System-Hover-Vorschaukarte für bekannte Systeme (respektiert Fog of War)
    if !response.dragged() {
        if let (Some(hov_sys), Some(ptr_pos)) = (hovered_system, hovered_pos) {
            crate::views::tooltips::draw_system_hover_card(
                ui.ctx(),
                engine,
                sprites,
                i18n,
                hov_sys,
                ptr_pos,
                rect,
            );
        }
    }

    pending_cmd
}

