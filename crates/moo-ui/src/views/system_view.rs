use std::time::Duration;

use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use moo_core::{
    Biome, BuildingId, ColonyId, FleetId, GameCommand, GameEngine, PlanetSize, SystemId,
    STAR_BASE_BUILDING_ID,
};

use super::starmap::star_color;
use crate::{
    i18n::I18n,
    responsive::{UiLayout, TOUCH_MIN_BUTTON_HEIGHT},
    sprites::SpriteAtlas,
    theme,
};

/// Zeichnet die visuelle MoO2-System-Ansicht (Stern, Umlaufbahnen, Planeten & Orbit-Stationen).
/// Öffnet sich als Vollbild-Modal über der Galaxiekarte; ESC oder „Zurück zur Galaxie“ schließt sie.
#[allow(clippy::too_many_arguments)]
pub fn draw_system_view(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    settings: &theme::DisplaySettings,
    open_system: &mut Option<SystemId>,
    open_colony: &mut Option<ColonyId>,
    open_fleet_view: &mut Option<FleetId>,
) -> Option<GameCommand> {
    let system_id = (*open_system)?;
    if open_colony.is_some() || open_fleet_view.is_some() {
        return None;
    }

    let state = engine.state();
    let Some(system) = state.galaxy.system(system_id) else {
        *open_system = None;
        return None;
    };

    let mut command = None;
    let mut close_view = false;
    let mut window_open = true;
    let layout = UiLayout::from_ctx(ctx);
    let explored = state.is_explored(system_id);
    let colonizer_fleet = state.colonizer_fleet_in_system(system_id);
    let starbase_id = BuildingId(STAR_BASE_BUILDING_ID.to_string());

    let screen = ctx.screen_rect();
    let margin = if layout.is_mobile { 6.0 } else { 20.0 };
    let win_size = if layout.is_mobile {
        Vec2::new(
            (screen.width() - margin * 2.0).max(300.0),
            (screen.height() - margin * 2.0).max(360.0),
        )
    } else {
        Vec2::new(
            (screen.width() - margin * 2.0).clamp(320.0, 1120.0),
            (screen.height() - margin * 2.0).clamp(360.0, 620.0),
        )
    };

    egui::Window::new(i18n.tf("sysview.title", &[("name", &system.name)]))
        .id(egui::Id::new("orion_system_orbit_view"))
        .open(&mut window_open)
        .collapsible(false)
        .resizable(false)
        .fixed_size(win_size)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            // Kopfzeile mit Zurück-Button & System-Badges
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_sized(
                        [150.0, if layout.is_mobile { TOUCH_MIN_BUTTON_HEIGHT } else { 30.0 }],
                        theme::secondary_button(i18n.t("sysview.back_to_galaxy"), 13.0),
                    )
                    .clicked()
                {
                    close_view = true;
                }
                ui.separator();
                ui.colored_label(
                    star_color(system.star_type),
                    RichText::new(i18n.star_type(system.star_type)).strong(),
                );
                if system.is_orion {
                    ui.separator();
                    ui.colored_label(
                        Color32::from_rgb(255, 220, 85),
                        RichText::new(i18n.t("starmap.orion_tag")).strong(),
                    );
                }
                if system.in_nebula {
                    ui.separator();
                    ui.colored_label(
                        Color32::from_rgb(195, 130, 255),
                        i18n.t("starmap.nebula_tag"),
                    );
                }
                // M118: Galaktisches Naturwunder-Badge im System-Header
                if let Some(wonder) = system.wonder {
                    ui.separator();
                    let w_name = format!("wonder.{}.name", wonder.key());
                    let w_desc = format!("wonder.{}.desc", wonder.key());
                    ui.colored_label(
                        Color32::from_rgb(255, 222, 95),
                        RichText::new(format!("★ {}", i18n.t(&w_name))).strong(),
                    )
                    .on_hover_text(i18n.t(&w_desc));
                }
                if let Some(hazard) = system.hazard {
                    ui.separator();
                    let hkey = format!("hazard.{}.tag", hazard.key());
                    let hcol = match hazard {
                        moo_core::SystemHazard::Pulsar => Color32::from_rgb(95, 240, 255),
                        moo_core::SystemHazard::BlackHole => Color32::from_rgb(205, 125, 255),
                        moo_core::SystemHazard::NeutronStar => Color32::from_rgb(220, 235, 255),
                        moo_core::SystemHazard::IonStorm => Color32::from_rgb(255, 190, 75),
                    };
                    ui.colored_label(hcol, RichText::new(i18n.t(&hkey)).strong());
                }

                // Eigene Flotten im Orbit direkt aus der System-Ansicht auswählbar
                let own_fleets: Vec<_> = state
                    .fleets
                    .iter()
                    .filter(|f| {
                        f.owner == state.empire.id && f.orbiting_system() == Some(system_id)
                    })
                    .collect();
                if !own_fleets.is_empty() {
                    ui.separator();
                    for fleet in own_fleets {
                        if ui
                            .button(format!(
                                "{} ({})",
                                i18n.display_fleet_name(&fleet.name),
                                fleet.ships.len()
                            ))
                            .clicked()
                        {
                            *open_fleet_view = Some(fleet.id);
                        }
                    }
                }
            });

            ui.add_space(6.0);
            ui.separator();

            if !explored {
                ui.add_space(24.0);
                ui.vertical_centered(|ui| {
                    ui.colored_label(theme::TEXT_MUTED, i18n.t("system.explore_hint"));
                });
                return;
            }

            if layout.is_mobile {
                // Mobile: Touch-freundliche vertikale Planetenliste mit Stern-Header
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for planet in &system.planets {
                        let colony = state.colony_on_planet(planet.id);
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                if let Some(tex) = sprites.planet(planet.biome) {
                                    ui.add(egui::Image::new((tex.id(), Vec2::splat(40.0))));
                                }
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&planet.name).strong());
                                    ui.weak(format!(
                                        "{} · {} · {}",
                                        i18n.biome(planet.biome),
                                        i18n.planet_size(planet.size),
                                        i18n.minerals(planet.minerals)
                                    ));
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if let Some(col) = colony {
                                            if col.owner == state.empire.id
                                                && ui
                                                    .add_sized(
                                                        [96.0, TOUCH_MIN_BUTTON_HEIGHT],
                                                        theme::primary_button(
                                                            i18n.t("planet_screen.open_button"),
                                                            13.0,
                                                        ),
                                                    )
                                                    .clicked()
                                            {
                                                *open_colony = Some(col.id);
                                            }
                                        } else if let Some(fid) = colonizer_fleet {
                                            if ui
                                                .add_sized(
                                                    [110.0, TOUCH_MIN_BUTTON_HEIGHT],
                                                    theme::primary_button(
                                                        i18n.t("system.colonize"),
                                                        13.0,
                                                    ),
                                                )
                                                .clicked()
                                            {
                                                command = Some(GameCommand::ColonizePlanet {
                                                    fleet_id: fid,
                                                    planet_id: planet.id,
                                                });
                                            }
                                        }
                                    },
                                );
                            });
                            if let Some(col) = colony {
                                if col.owner != state.empire.id {
                                    if let Some(c) =
                                        crate::views::system_panel::draw_foreign_colony_actions(
                                            ui, engine, i18n, col,
                                        )
                                    {
                                        command = Some(c);
                                    }
                                }
                            }
                        });
                        ui.add_space(4.0);
                    }
                });
            } else {
                // Desktop: MoO2-Stern & Umlaufbahnen-Canvas
                let canvas_h = (ui.available_height() - 48.0).clamp(240.0, 520.0);
                let canvas_size = Vec2::new(ui.available_width(), canvas_h);
                let (rect, response) = ui.allocate_exact_size(canvas_size, Sense::click());
                let painter = ui.painter_at(rect);

                // Weltraum-Hintergrund + feine Hintergrundsterne
                painter.rect_filled(rect, 6.0, theme::BG_SPACE);
                for i in 0..45_u32 {
                    let h = i.wrapping_mul(2_654_435_761);
                    let sx = rect.min.x + ((h & 0xFFFF) as f32 / 65535.0) * rect.width();
                    let sy = rect.min.y + (((h >> 16) & 0xFFFF) as f32 / 65535.0) * rect.height();
                    painter.circle_filled(
                        Pos2::new(sx, sy),
                        1.1_f32,
                        Color32::from_rgba_unmultiplied(200, 215, 245, 95),
                    );
                }

                // Zentraler Stern links: 128x128-Pixelart-Sonne (M95) + sanft pulsierende Corona (M140)
                let anim_time = if settings.system_animations {
                    ui.ctx().request_repaint_after(Duration::from_millis(33));
                    ui.ctx().input(|i| i.time)
                } else {
                    0.0
                };
                let corona_pulse = if settings.system_animations {
                    ((anim_time * 1.45).sin() as f32) * 0.5 + 0.5
                } else {
                    0.5
                };
                let star_center = Pos2::new(rect.min.x + 76.0, rect.center().y);
                let s_col = star_color(system.star_type);
                let outer_corona_r = 66.0 + corona_pulse * 9.0;
                let outer_corona_a = (16.0 + corona_pulse * 18.0) as u8;
                let inner_corona_r = 52.0 + corona_pulse * 5.0;
                let inner_corona_a = (32.0 + corona_pulse * 22.0) as u8;
                painter.circle_filled(
                    star_center,
                    outer_corona_r,
                    Color32::from_rgba_unmultiplied(s_col.r(), s_col.g(), s_col.b(), outer_corona_a),
                );
                painter.circle_filled(
                    star_center,
                    inner_corona_r,
                    Color32::from_rgba_unmultiplied(s_col.r(), s_col.g(), s_col.b(), inner_corona_a),
                );
                if let Some(tex) = sprites.sun(system.star_type) {
                    let r = Rect::from_center_size(star_center, Vec2::splat(116.0));
                    painter.image(
                        tex.id(),
                        r,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    painter.circle_filled(star_center, 34.0_f32, s_col);
                }

                // M110: 128x128 Baustufen-Pixelart-Megastruktur direkt in der System-Ansicht
                if let Some(inst) = state.megastructures.get(&system_id) {
                    if let Some(tex) =
                        sprites.megastructure(inst.structure_id.as_str(), inst.completed_stage.max(1))
                    {
                        let m_center = if matches!(
                            inst.structure_id.as_str(),
                            "dyson_sphere" | "matter_decompressor" | "ringworld_sector"
                        ) {
                            star_center
                        } else {
                            Pos2::new(rect.max.x - 86.0, rect.min.y + 82.0)
                        };
                        let m_rect = Rect::from_center_size(m_center, Vec2::splat(112.0));
                        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                        painter.image(tex.id(), m_rect, uv, Color32::WHITE);
                    }
                    let ring_r = 42.0_f32 + f32::from(inst.completed_stage) * 3.0_f32;
                    painter.circle_stroke(
                        star_center,
                        ring_r,
                        Stroke::new(2.5_f32, Color32::from_rgb(255, 220, 85)),
                    );
                    if let Some(tex) = sprites.dyson_sphere() {
                        let r = Rect::from_center_size(star_center, Vec2::splat(52.0));
                        painter.image(
                            tex.id(),
                            r,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                }

                // Planeten auf ihren Umlaufbahnen verteilen
                if system.planets.is_empty() {
                    painter.text(
                        Pos2::new(rect.center().x + 40.0, rect.center().y),
                        Align2::CENTER_CENTER,
                        i18n.t("system.no_planets"),
                        FontId::proportional(14.0),
                        Color32::from_rgb(165, 180, 205),
                    );
                }
                let count = system.planets.len().max(1);
                let usable_w = (rect.width() - 170.0).max(160.0);
                let step_x = usable_w / count as f32;
                let hover_pos = response.hover_pos();
                let click_pos = if response.clicked() {
                    response.interact_pointer_pos()
                } else {
                    None
                };

                for (idx, planet) in system.planets.iter().enumerate() {
                    let orbit_r = 120.0 + idx as f32 * step_x;
                    // Dezente Umlaufbahn
                    painter.circle_stroke(
                        star_center,
                        orbit_r,
                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(90, 115, 160, 75)),
                    );

                    // Planet exakt auf dem gezeichneten Orbit-Kreisbogen platzieren (dx² + dy² == orbit_r²)
                    let max_dy = (rect.height() * 0.5 - 64.0).max(20.0).min(orbit_r * 0.85);
                    let raw_angle = ((idx as f32 * 0.35) - 0.25).clamp(-0.42, 0.42);
                    let dy = (orbit_r * raw_angle.sin()).clamp(-max_dy, max_dy);
                    let dx = (orbit_r * orbit_r - dy * dy).max(0.0).sqrt();
                    let center = Pos2::new(star_center.x + dx, star_center.y + dy);

                    let radius = match planet.size {
                        PlanetSize::Tiny => 14.0_f32,
                        PlanetSize::Small => 18.0_f32,
                        PlanetSize::Medium => 22.0_f32,
                        PlanetSize::Large => 26.0_f32,
                        PlanetSize::Huge => 30.0_f32,
                    };

                    let colony = state.colony_on_planet(planet.id);
                    if let Some(col) = colony {
                        let ring_col = if col.owner == state.empire.id {
                            settings.positive_color()
                        } else {
                            settings.negative_color()
                        };
                        painter.circle_stroke(center, radius + 5.0, Stroke::new(2.2_f32, ring_col));
                        if settings.colorblind_mode {
                            let badge = if col.owner == state.empire.id {
                                "+"
                            } else {
                                "x"
                            };
                            painter.text(
                                Pos2::new(center.x - radius - 6.0, center.y - radius - 2.0),
                                Align2::CENTER_CENTER,
                                badge,
                                FontId::monospace(11.0),
                                ring_col,
                            );
                        }

                        // Sternenbasis-Symbol im Orbit
                        if col.buildings.contains(&starbase_id) {
                            let sb_bob = if settings.system_animations {
                                ((anim_time * 1.9 + idx as f64).sin() as f32) * 2.0
                            } else {
                                0.0
                            };
                            let sb_pos =
                                Pos2::new(center.x + radius + 8.0, center.y - radius + sb_bob);
                            painter.circle_filled(sb_pos, 5.0_f32, Color32::from_rgb(255, 215, 75));
                        }
                    }

                    if let Some(tex) = sprites.planet(planet.biome) {
                        let img_rect = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
                        painter.image(
                            tex.id(),
                            img_rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    } else {
                        painter.circle_filled(center, radius, biome_color(planet.biome));
                    }

                    // M140: Dezentes Planeten-Schimmern / langsame Rotations-Reflexion
                    if settings.system_animations {
                        let rot_phase = (anim_time * 0.55 + idx as f64 * 1.1) as f32;
                        let shimmer_x = center.x + rot_phase.cos() * (radius * 0.42);
                        let shimmer_y = center.y + (rot_phase * 0.5).sin() * (radius * 0.25);
                        let shimmer_alpha = (22.0 + (rot_phase.sin() * 0.5 + 0.5) * 24.0) as u8;
                        painter.circle_filled(
                            Pos2::new(shimmer_x, shimmer_y),
                            (radius * 0.34).max(3.5),
                            Color32::from_rgba_unmultiplied(235, 245, 255, shimmer_alpha),
                        );
                    }

                    // Beschriftung unter dem Planeten
                    painter.text(
                        Pos2::new(center.x, center.y + radius + 10.0),
                        Align2::CENTER_TOP,
                        &planet.name,
                        FontId::proportional(12.0),
                        theme::TEXT_PRIMARY,
                    );
                    if let Some(col) = colony {
                        painter.text(
                            Pos2::new(center.x, center.y + radius + 24.0),
                            Align2::CENTER_TOP,
                            format!("Pop {}/{}", col.population, col.max_population),
                            FontId::proportional(10.5),
                            if col.owner == state.empire.id {
                                theme::ACCENT_GREEN
                            } else {
                                theme::ACCENT_RED
                            },
                        );
                    }

                    // Hover-Tooltip
                    if let Some(hp) = hover_pos {
                        if hp.distance(center) <= radius + 8.0 {
                            egui::show_tooltip_at_pointer(
                                ctx,
                                ui.layer_id(),
                                egui::Id::new(("sysview_planet_tip", planet.id.0)),
                                |ui| {
                                    ui.label(RichText::new(&planet.name).strong());
                                    ui.label(format!(
                                        "{} · {} · {}",
                                        i18n.biome(planet.biome),
                                        i18n.planet_size(planet.size),
                                        i18n.minerals(planet.minerals)
                                    ));
                                    if let Some(special) = planet.special {
                                        ui.colored_label(
                                            Color32::from_rgb(255, 215, 95),
                                            RichText::new(format!(
                                                "{} ({})",
                                                i18n.planet_special_name(special),
                                                i18n.planet_special_desc(special)
                                            ))
                                            .small()
                                            .strong(),
                                        );
                                    }
                                    if let Some(dep) = planet.deposit {
                                        ui.colored_label(
                                            Color32::from_rgb(95, 232, 195),
                                            RichText::new(format!(
                                                "{} ({})",
                                                i18n.resource_deposit_name(dep),
                                                i18n.resource_deposit_desc(dep)
                                            ))
                                            .small(),
                                        );
                                    }
                                    if colony.is_some_and(|c| c.owner == state.empire.id) {
                                        ui.colored_label(
                                            theme::ACCENT_CYAN,
                                            i18n.t("sysview.click_open_colony"),
                                        );
                                    } else if colony.is_none() && colonizer_fleet.is_some() {
                                        ui.colored_label(
                                            theme::ACCENT_GREEN,
                                            i18n.t("sysview.click_colonize"),
                                        );
                                    }
                                },
                            );
                        }
                    }

                    // Klick-Aktion: Eigene Kolonie öffnen oder unbesiedelten Planeten kolonisieren
                    if let Some(cp) = click_pos {
                        if cp.distance(center) <= radius + 8.0 {
                            if let Some(col) = colony {
                                if col.owner == state.empire.id {
                                    *open_colony = Some(col.id);
                                }
                            } else if let Some(fid) = colonizer_fleet {
                                command = Some(GameCommand::ColonizePlanet {
                                    fleet_id: fid,
                                    planet_id: planet.id,
                                });
                            }
                        }
                    }
                }

                // M140: Leicht schwebende stationierte Flotten im System-Orbit zeichnen
                let orbiting_fleets: Vec<_> = state
                    .fleets
                    .iter()
                    .filter(|f| f.orbiting_system() == Some(system_id))
                    .collect();
                for (f_idx, fleet) in orbiting_fleets.iter().enumerate() {
                    let is_own = fleet.owner == state.empire.id;
                    let bob = if settings.system_animations {
                        ((anim_time * 2.1 + f_idx as f64 * 1.3).sin() as f32) * 3.5
                    } else {
                        0.0
                    };
                    let fx = (rect.min.x + 150.0 + f_idx as f32 * 62.0).min(rect.max.x - 42.0);
                    let fy = rect.min.y + 34.0 + bob;
                    let fpos = Pos2::new(fx, fy);
                    let fcol = if is_own {
                        settings.positive_color()
                    } else {
                        settings.negative_color()
                    };
                    let tri = vec![
                        Pos2::new(fpos.x + 11.0, fpos.y),
                        Pos2::new(fpos.x - 7.0, fpos.y - 6.0),
                        Pos2::new(fpos.x - 4.0, fpos.y),
                        Pos2::new(fpos.x - 7.0, fpos.y + 6.0),
                    ];
                    painter.add(egui::Shape::convex_polygon(
                        tri,
                        fcol,
                        Stroke::new(1.0_f32, Color32::from_rgb(12, 18, 30)),
                    ));
                    painter.text(
                        Pos2::new(fpos.x + 16.0, fpos.y),
                        Align2::LEFT_CENTER,
                        format!("{}x", fleet.ships.len()),
                        FontId::monospace(10.5),
                        fcol,
                    );
                    if is_own {
                        if let Some(cp) = click_pos {
                            if cp.distance(fpos) <= 18.0 {
                                *open_fleet_view = Some(fleet.id);
                            }
                        }
                    }
                }

                // Feindliche Kolonien im System: direkte Angriffs-/Invasionsleiste unterhalb der Orbits
                let enemy_colonies: Vec<_> = system
                    .planets
                    .iter()
                    .filter_map(|p| {
                        state
                            .colony_on_planet(p.id)
                            .filter(|c| c.owner != state.empire.id)
                            .map(|c| (p.name.as_str(), c))
                    })
                    .collect();
                if !enemy_colonies.is_empty() {
                    ui.add_space(6.0);
                    for (pname, col) in enemy_colonies {
                        let owner_name = state
                            .empire_by_id(col.owner)
                            .map_or_else(|| format!("#{}", col.owner.0), |e| e.name.clone());
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.colored_label(
                                    Color32::from_rgb(245, 130, 110),
                                    RichText::new(format!(
                                        "{pname} ({owner_name}) · Pop {}/{}",
                                        col.population, col.max_population
                                    ))
                                    .strong(),
                                );
                            });
                            if let Some(c) = crate::views::system_panel::draw_foreign_colony_actions(
                                ui, engine, i18n, col,
                            ) {
                                command = Some(c);
                            }
                        });
                    }
                }

                ui.add_space(6.0);
                ui.weak(i18n.t("sysview.hint"));
            }
        });

    if close_view || !window_open {
        *open_system = None;
    }

    command
}

/// Bestätigungsdialog vor der Kolonisierung eines Planeten (M61b: Schutz vor Fehlklicks).
pub fn draw_colonize_confirm_modal(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    pending: &mut Option<(FleetId, moo_core::PlanetId)>,
) -> Option<GameCommand> {
    let (fleet_id, planet_id) = (*pending)?;

    let state = engine.state();
    let Some(planet) = state.galaxy.planet(planet_id) else {
        *pending = None;
        return None;
    };
    let Some(fleet) = state.fleet(fleet_id) else {
        *pending = None;
        return None;
    };

    let mut command = None;
    let mut close = false;
    let mut window_open = true;
    let modal_w = UiLayout::from_ctx(ctx).card_width(420.0);

    egui::Window::new(i18n.t("colonize.confirm.title"))
        .id(egui::Id::new("orion_colonize_confirm_modal"))
        .order(egui::Order::Foreground)
        .open(&mut window_open)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .default_width(modal_w)
        .max_width(modal_w)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some(tex) = sprites.planet(planet.biome) {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.add(egui::Image::new((tex.id(), Vec2::splat(64.0))));
                    });
                }
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(i18n.tf(
                            "colonize.confirm.question",
                            &[("planet", &planet.name)],
                        ))
                        .strong()
                        .size(15.0),
                    );
                    ui.add_space(4.0);
                    ui.label(format!(
                        "{} · {} · {}",
                        i18n.biome(planet.biome),
                        i18n.planet_size(planet.size),
                        i18n.minerals(planet.minerals)
                    ));
                    if let Some(special) = planet.special {
                        ui.colored_label(
                            Color32::from_rgb(255, 215, 95),
                            RichText::new(format!(
                                "{} ({})",
                                i18n.planet_special_name(special),
                                i18n.planet_special_desc(special)
                            ))
                            .small()
                            .strong(),
                        );
                    }
                });
            });

            ui.add_space(8.0);
            ui.colored_label(
                Color32::from_rgb(255, 200, 110),
                RichText::new(i18n.tf(
                    "colonize.confirm.ship_warning",
                    &[("fleet", &i18n.display_fleet_name(&fleet.name))],
                ))
                .small(),
            );
            ui.add_space(12.0);

            ui.horizontal(|ui| {
                if ui
                    .add(theme::primary_button(i18n.t("colonize.confirm.ok"), 14.0))
                    .clicked()
                {
                    command = Some(GameCommand::ColonizePlanet {
                        fleet_id,
                        planet_id,
                    });
                    close = true;
                }
                if ui
                    .add(theme::secondary_button(
                        i18n.t("colonize.confirm.cancel"),
                        14.0,
                    ))
                    .clicked()
                {
                    close = true;
                }
            });
        });

    if close || !window_open {
        *pending = None;
    }

    command
}

fn biome_color(biome: Biome) -> Color32 {
    match biome {
        Biome::Gaia => Color32::from_rgb(70, 215, 130),
        Biome::Terran => Color32::from_rgb(75, 165, 220),
        Biome::Ocean => Color32::from_rgb(45, 120, 220),
        Biome::Swamp => Color32::from_rgb(95, 150, 85),
        Biome::Arid => Color32::from_rgb(195, 145, 85),
        Biome::Desert => Color32::from_rgb(225, 185, 105),
        Biome::Tundra => Color32::from_rgb(175, 205, 225),
        Biome::Barren => Color32::from_rgb(135, 135, 145),
        Biome::Toxic => Color32::from_rgb(165, 195, 65),
        Biome::Radiated => Color32::from_rgb(210, 95, 125),
    }
}
