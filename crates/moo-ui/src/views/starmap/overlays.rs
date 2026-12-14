use super::*;

pub(super) fn draw_parallax_starfield(
    painter: &egui::Painter,
    camera: &mut StarmapCamera,
    rect: Rect,
    galaxy_seed: u64,
    time: f64,
) {
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);
    camera.starfield_cache.ensure_updated(galaxy_seed);

    for star in &camera.starfield_cache.stars {
        let px = (star.nx * w - camera.center.x * star.speed).rem_euclid(w);
        let py = (star.ny * h - camera.center.y * star.speed).rem_euclid(h);
        let tint = StarfieldCache::star_color(star, time);
        painter.circle_filled(
            Pos2::new(rect.min.x + px, rect.min.y + py),
            star.radius,
            tint,
        );
    }
}

pub(super) fn draw_nebulae_and_wormholes(
    painter: &egui::Painter,
    state: &moo_core::GameState,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    camera: &StarmapCamera,
    rect: Rect,
) {
    let galaxy = &state.galaxy;
    // Organische prozedurale Nebel-Wolken (M50: gecachte LINEAR-Texturen ohne harte Kreiskanten)
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    for (idx, neb) in galaxy.nebulae.iter().enumerate() {
        let center = camera.world_to_screen(Pos2::new(neb.x, neb.y), rect);
        let side = neb.radius * 2.5 * camera.zoom;
        let neb_rect = Rect::from_center_size(center, Vec2::splat(side));
        if !rect.expand(side * 0.5).intersects(neb_rect) {
            continue;
        }
        if let Some(tex) = sprites.nebula(neb.color_index as usize + idx) {
            painter.image(tex.id(), neb_rect, uv, Color32::WHITE);
        }
    }

    // Wurmloch-Verbindungen
    let wh_stroke = Stroke::new(1.6_f32, Color32::from_rgba_unmultiplied(190, 120, 255, 165));
    // Entdeckte Hyperraum-Korridore zeichnen (M60: nur wenn mindestens ein Ende erkundet & keins Unknown ist).
    if galaxy.hyperlane_mode {
        let lane_stroke = Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(90, 175, 235, 95));
        for &(a_id, b_id) in &galaxy.hyperlanes {
            if (!state.is_explored(a_id) && !state.is_explored(b_id))
                || !state.is_detected_or_explored(a_id)
                || !state.is_detected_or_explored(b_id)
            {
                continue;
            }
            if let (Some(a), Some(b)) = (galaxy.system(a_id), galaxy.system(b_id)) {
                let p0 = camera.world_to_screen(Pos2::new(a.x, a.y), rect);
                let p1 = camera.world_to_screen(Pos2::new(b.x, b.y), rect);
                painter.line_segment([p0, p1], lane_stroke);
            }
        }
    }

    // M63/M65: Aktive interstellare Handelsrouten & Frachter-Konvois zeichnen (eskortiert in Cyan-Gold).
    let unescorted_stroke = Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(255, 205, 85, 115));
    let escorted_stroke = Stroke::new(1.8_f32, Color32::from_rgba_unmultiplied(110, 235, 210, 145));
    for route in &state.market.trade_routes {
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
            if a.id != b.id {
                let p0 = camera.world_to_screen(Pos2::new(a.x, a.y), rect);
                let p1 = camera.world_to_screen(Pos2::new(b.x, b.y), rect);
                let is_escorted = route.escort_fleet.is_some();
                painter.line_segment(
                    [p0, p1],
                    if is_escorted {
                        escorted_stroke
                    } else {
                        unescorted_stroke
                    },
                );
                let phase = ((state.turn as f32) * 0.27 + (route.id.0 as f32) * 0.31)
                    .fract()
                    .clamp(0.15, 0.85);
                let convoy_pos = Pos2::new(p0.x + (p1.x - p0.x) * phase, p0.y + (p1.y - p0.y) * phase);
                let r = 3.8_f32;
                let diamond = vec![
                    convoy_pos + Vec2::new(0.0, -r),
                    convoy_pos + Vec2::new(r, 0.0),
                    convoy_pos + Vec2::new(0.0, r),
                    convoy_pos + Vec2::new(-r, 0.0),
                ];
                let convoy_fill = if is_escorted {
                    Color32::from_rgb(125, 240, 215)
                } else {
                    Color32::from_rgb(255, 215, 85)
                };
                painter.add(egui::Shape::convex_polygon(
                    diamond,
                    convoy_fill,
                    Stroke::new(1.0_f32, Color32::from_rgb(35, 45, 50)),
                ));
            }
        }
    }

    // Wurmlöcher erst zeigen, wenn mindestens ein Endpunkt erkundet wurde (M54).
    for wh in &galaxy.wormholes {
        if !state.is_explored(wh.from) && !state.is_explored(wh.to) {
            continue;
        }
        if let (Some(a), Some(b)) = (galaxy.system(wh.from), galaxy.system(wh.to)) {
            let p0 = camera.world_to_screen(Pos2::new(a.x, a.y), rect);
            let p1 = camera.world_to_screen(Pos2::new(b.x, b.y), rect);
            painter.line_segment([p0, p1], wh_stroke);
            painter.circle_stroke(p0, 13.0_f32, wh_stroke);
            painter.circle_stroke(p1, 13.0_f32, wh_stroke);
        }
    }

    // Orion-System erst nach Entdeckung hervorheben (M49: strikter Fog of War)
    for sys in &galaxy.systems {
        if sys.is_orion && state.is_explored(sys.id) {
            let p = camera.world_to_screen(Pos2::new(sys.x, sys.y), rect);
            painter.circle_stroke(
                p,
                18.0_f32,
                Stroke::new(2.0_f32, Color32::from_rgb(255, 215, 70)),
            );
            painter.text(
                p + Vec2::new(0.0, -21.0),
                Align2::CENTER_BOTTOM,
                i18n.t("starmap.orion_tag"),
                FontId::proportional(11.0),
                Color32::from_rgb(255, 225, 95),
            );
        }
    }

    // M70: Entdeckte archäologische Ausgrabungsstätten mit violettem [R]-Ring markieren
    for site in &state.excavation_sites {
        if site.completed || !state.is_explored(site.system_id) {
            continue;
        }
        if let Some(sys) = galaxy.system(site.system_id) {
            let p = camera.world_to_screen(Pos2::new(sys.x, sys.y), rect);
            painter.circle_stroke(
                p,
                14.0_f32,
                Stroke::new(1.5_f32, Color32::from_rgb(195, 130, 255)),
            );
            painter.text(
                p + Vec2::new(-16.0, -10.0),
                Align2::RIGHT_CENTER,
                "[R]",
                FontId::proportional(10.0),
                Color32::from_rgb(215, 165, 255),
            );
        }
    }

    // M71: Raumschlacht-Trümmerfelder auf der Sternenkarte markieren
    for debris in &state.debris_fields {
        if !state.is_explored(debris.system_id) {
            continue;
        }
        if let Some(sys) = galaxy.system(debris.system_id) {
            let p = camera.world_to_screen(Pos2::new(sys.x, sys.y), rect);
            painter.text(
                p + Vec2::new(15.0, 11.0),
                Align2::LEFT_CENTER,
                "[D]",
                FontId::proportional(10.0),
                Color32::from_rgb(130, 230, 245),
            );
        }
    }

    // M74: Aktive Mid-Game-Krise & erwachtes Vorläufer-Reich auf der Sternenkarte hervorheben
    let mut alert_systems = Vec::new();
    if !state.midgame_crisis.defeated {
        if let Some(sid) = state.midgame_crisis.origin_system {
            alert_systems.push((sid, Color32::from_rgb(255, 95, 95), "[!]"));
        }
    }
    if state.precursor.awakened && !state.precursor.defeated {
        if let Some(sid) = state.precursor.home_system {
            alert_systems.push((sid, Color32::from_rgb(255, 165, 70), "[P]"));
        }
    }
    for (sid, col, tag) in alert_systems {
        if let Some(sys) = galaxy.system(sid) {
            let p = camera.world_to_screen(Pos2::new(sys.x, sys.y), rect);
            painter.circle_stroke(p, 17.0_f32, Stroke::new(1.8_f32, col));
            painter.text(
                p + Vec2::new(0.0, -20.0),
                Align2::CENTER_BOTTOM,
                tag,
                FontId::proportional(11.0),
                col,
            );
        }
    }

    // M75: Eigene Megastrukturen auf der Sternenkarte mit goldenem [M] markieren
    for (&sid, inst) in &state.megastructures {
        if inst.owner != state.empire.id {
            continue;
        }
        if let Some(sys) = galaxy.system(sid) {
            let p = camera.world_to_screen(Pos2::new(sys.x, sys.y), rect);
            painter.text(
                p + Vec2::new(-15.0, 11.0),
                Align2::RIGHT_CENTER,
                "[M]",
                FontId::proportional(10.0),
                Color32::from_rgb(255, 215, 95),
            );
        }
    }

    // M83: Systeme mit aktivem Subraum-Blockierer markieren
    for &sid in &state.snared_systems {
        if let Some(sys) = galaxy.system(sid) {
            let p = camera.world_to_screen(Pos2::new(sys.x, sys.y), rect);
            painter.circle_stroke(
                p,
                16.0_f32,
                Stroke::new(1.4_f32, Color32::from_rgb(135, 165, 255)),
            );
        }
    }
}

pub(super) fn draw_minimap(
    ui: &egui::Ui,
    engine: &GameEngine,
    i18n: &I18n,
    camera: &mut StarmapCamera,
    map_rect: Rect,
) {
    let state = engine.state();
    let galaxy = &state.galaxy;
    let mm_size = Vec2::new(150.0, 110.0);
    let mm_pos = Pos2::new(map_rect.min.x + 12.0, map_rect.max.y - mm_size.y - 32.0);

    egui::Area::new(egui::Id::new("starmap_minimap"))
        .fixed_pos(mm_pos)
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style())
                .fill(Color32::from_rgba_unmultiplied(10, 14, 26, 215))
                .inner_margin(4.0)
                .show(ui, |ui| {
                    let (mm_rect, resp) =
                        ui.allocate_exact_size(mm_size - Vec2::splat(8.0), Sense::click_and_drag());
                    let p = ui.painter_at(mm_rect);
                    p.rect_filled(mm_rect, 2.0, Color32::from_rgb(6, 9, 18));

                    let sx = mm_rect.width() / galaxy.width.max(1.0);
                    let sy = mm_rect.height() / galaxy.height.max(1.0);

                    // Hyperraum-Korridore auf Minimap (M60)
                    if galaxy.hyperlane_mode {
                        let mm_lane =
                            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(90, 170, 230, 85));
                        for &(a_id, b_id) in &galaxy.hyperlanes {
                            if (!state.is_explored(a_id) && !state.is_explored(b_id))
                                || !state.is_detected_or_explored(a_id)
                                || !state.is_detected_or_explored(b_id)
                            {
                                continue;
                            }
                            if let (Some(a), Some(b)) = (galaxy.system(a_id), galaxy.system(b_id)) {
                                let p0 =
                                    Pos2::new(mm_rect.min.x + a.x * sx, mm_rect.min.y + a.y * sy);
                                let p1 =
                                    Pos2::new(mm_rect.min.x + b.x * sx, mm_rect.min.y + b.y * sy);
                                p.line_segment([p0, p1], mm_lane);
                            }
                        }
                    }

                    // Wurmlöcher auf Minimap (M54: nur wenn mindestens ein Ende erkundet ist)
                    for wh in &galaxy.wormholes {
                        if !state.is_explored(wh.from) && !state.is_explored(wh.to) {
                            continue;
                        }
                        if let (Some(a), Some(b)) = (galaxy.system(wh.from), galaxy.system(wh.to)) {
                            let p0 = Pos2::new(mm_rect.min.x + a.x * sx, mm_rect.min.y + a.y * sy);
                            let p1 = Pos2::new(mm_rect.min.x + b.x * sx, mm_rect.min.y + b.y * sy);
                            p.line_segment(
                                [p0, p1],
                                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(190, 120, 255, 140)),
                            );
                        }
                    }

                    // Systeme auf Minimap (M49/M54: Unknown komplett unsichtbar, Detected gedimmt)
                    for sys in &galaxy.systems {
                        let vis = state.exploration_state(sys.id);
                        if vis == ExplorationState::Unknown {
                            continue;
                        }
                        let pos = Pos2::new(mm_rect.min.x + sys.x * sx, mm_rect.min.y + sys.y * sy);
                        let explored = vis == ExplorationState::Explored;
                        let color = if !explored {
                            Color32::from_rgb(85, 95, 115)
                        } else if sys.is_orion {
                            Color32::from_rgb(255, 215, 70)
                        } else if state.system_has_colony(sys.id) {
                            Color32::from_rgb(80, 230, 140)
                        } else {
                            Color32::from_rgb(170, 195, 235)
                        };
                        let r = if explored && sys.is_orion {
                            3.0
                        } else if explored {
                            2.0
                        } else {
                            1.5
                        };
                        p.circle_filled(pos, r, color);
                    }

                    p.text(
                        mm_rect.min + Vec2::new(4.0, 2.0),
                        Align2::LEFT_TOP,
                        i18n.t("starmap.minimap"),
                        FontId::proportional(9.5),
                        Color32::from_rgba_unmultiplied(170, 185, 215, 160),
                    );

                    // Aktuelles Viewport-Rechteck auf der Minimap anzeigen (M135)
                    let view_min = camera.screen_to_world(map_rect.min, map_rect);
                    let view_max = camera.screen_to_world(map_rect.max, map_rect);
                    let vp_rect = Rect::from_min_max(
                        Pos2::new(
                            (mm_rect.min.x + view_min.x * sx).clamp(mm_rect.min.x, mm_rect.max.x),
                            (mm_rect.min.y + view_min.y * sy).clamp(mm_rect.min.y, mm_rect.max.y),
                        ),
                        Pos2::new(
                            (mm_rect.min.x + view_max.x * sx).clamp(mm_rect.min.x, mm_rect.max.x),
                            (mm_rect.min.y + view_max.y * sy).clamp(mm_rect.min.y, mm_rect.max.y),
                        ),
                    );
                    p.rect_stroke(
                        vp_rect,
                        1.0,
                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(120, 215, 255, 165)),
                        egui::StrokeKind::Inside,
                    );

                    // Klick gleitet sanft, Drag verschiebt direkt (M135)
                    if resp.dragged() {
                        if let Some(ptr) = resp.interact_pointer_pos() {
                            let world_x = ((ptr.x - mm_rect.min.x) / sx).clamp(0.0, galaxy.width);
                            let world_y = ((ptr.y - mm_rect.min.y) / sy).clamp(0.0, galaxy.height);
                            camera.cancel_animation();
                            camera.center = Pos2::new(world_x, world_y);
                            camera.clamp_center(galaxy, map_rect);
                        }
                    } else if resp.clicked() {
                        if let Some(ptr) = resp.interact_pointer_pos() {
                            let world_x = ((ptr.x - mm_rect.min.x) / sx).clamp(0.0, galaxy.width);
                            let world_y = ((ptr.y - mm_rect.min.y) / sy).clamp(0.0, galaxy.height);
                            camera.pan_to(Pos2::new(world_x, world_y));
                        }
                    }
                });
        });
}

pub(super) fn pick_orbiting_fleet(
    engine: &GameEngine,
    camera: &StarmapCamera,
    rect: Rect,
    pointer_pos: Pos2,
    is_mobile: bool,
) -> Option<(FleetId, SystemId)> {
    let state = engine.state();
    let hit_r = if is_mobile { 20.0_f32 } else { 14.0_f32 };
    for system in &state.galaxy.systems {
        let vis = state.exploration_state(system.id);
        if vis == ExplorationState::Unknown {
            continue;
        }
        let explored = vis == ExplorationState::Explored;
        let orbiting: Vec<_> = state
            .fleets_orbiting(system.id)
            .into_iter()
            .filter(|f| state.is_fleet_visible(f))
            .collect();
        let Some(lead_fleet) = orbiting.first() else {
            continue;
        };
        let core_radius = if explored {
            (5.5 * camera.zoom.sqrt()).clamp(3.5, 9.0)
        } else {
            (4.2 * camera.zoom.sqrt()).clamp(2.8, 7.0)
        };
        let pos = camera.world_to_screen(Pos2::new(system.x, system.y), rect);
        let marker_pos = pos + Vec2::new(core_radius + 15.0, -core_radius - 7.0);
        if marker_pos.distance(pointer_pos) <= hit_r {
            return Some((lead_fleet.id, system.id));
        }
    }
    None
}

pub(super) fn pick_system(
    state: &GameState,
    camera: &StarmapCamera,
    rect: Rect,
    pointer_pos: Pos2,
    click_radius: f32,
) -> Option<SystemId> {
    let mut closest: Option<(SystemId, f32)> = None;
    for system in &state.galaxy.systems {
        if state.exploration_state(system.id) == ExplorationState::Unknown {
            continue;
        }
        let screen_pos = camera.world_to_screen(Pos2::new(system.x, system.y), rect);
        let dist = screen_pos.distance(pointer_pos);
        if dist <= click_radius {
            let is_closer = closest.is_none_or(|(_, best)| dist < best);
            if is_closer {
                closest = Some((system.id, dist));
            }
        }
    }
    closest.map(|(id, _)| id)
}

pub(super) fn draw_transit_fleets(
    painter: &egui::Painter,
    engine: &GameEngine,
    i18n: &I18n,
    camera: &StarmapCamera,
    rect: Rect,
    time: f64,
) {
    let state = engine.state();
    let galaxy = &state.galaxy;

    for fleet in &state.fleets {
        if !state.is_fleet_visible(fleet) {
            continue;
        }
        let FleetStatus::InTransit {
            origin,
            destination,
            turns_remaining,
            total_turns,
        } = fleet.status
        else {
            continue;
        };

        let (Some(orig_sys), Some(dest_sys)) = (galaxy.system(origin), galaxy.system(destination))
        else {
            continue;
        };

        let p0 = camera.world_to_screen(Pos2::new(orig_sys.x, orig_sys.y), rect);
        let p1 = camera.world_to_screen(Pos2::new(dest_sys.x, dest_sys.y), rect);
        let route_bounds = Rect::from_two_pos(p0, p1);
        if !rect.expand(48.0).intersects(route_bounds) {
            continue;
        }

        let is_hostile = fleet.owner != state.empire.id;
        let is_auto = state.is_auto_exploring(fleet.id);
        let base_rgb: [u8; 3] = if is_hostile {
            [255, 115, 105]
        } else if is_auto {
            [105, 240, 165]
        } else {
            [95, 225, 255]
        };

        let progress = if total_turns > 0 {
            1.0 - (turns_remaining as f32 / total_turns as f32)
        } else {
            0.5
        }
        .clamp(0.12, 0.88);

        let ship_pos = Pos2::new(
            p0.x + (p1.x - p0.x) * progress,
            p0.y + (p1.y - p0.y) * progress,
        );
        let delta = p1 - p0;
        let dist = delta.length();
        let dir = if dist > 0.001 {
            delta / dist
        } else {
            Vec2::new(0.0, -1.0)
        };

        // M135: Gestrichelte, leicht animierte Bewegungslinie (zurückgelegter Teil gedimmt, Reststrecke leuchtend).
        if dist > 8.0 {
            let dash_len = 8.0_f32;
            let gap_len = 6.0_f32;
            let stride = dash_len + gap_len;
            let phase = ((time as f32) * 22.0).rem_euclid(stride);
            let arrow_inset = 12.0_f32.min(dist * 0.25);
            let end_dist = (dist - arrow_inset).max(0.0);
            let ship_dist = dist * progress;

            let mut d = phase - stride;
            while d < end_dist {
                let seg_start = d.max(0.0);
                let seg_end = (d + dash_len).min(end_dist);
                if seg_end > seg_start + 0.5 {
                    let a = p0 + dir * seg_start;
                    let b = p0 + dir * seg_end;
                    let alpha = if seg_end <= ship_dist { 75 } else { 185 };
                    let width = if seg_end <= ship_dist { 1.3_f32 } else { 1.8_f32 };
                    painter.line_segment(
                        [a, b],
                        Stroke::new(
                            width,
                            Color32::from_rgba_unmultiplied(
                                base_rgb[0],
                                base_rgb[1],
                                base_rgb[2],
                                alpha,
                            ),
                        ),
                    );
                }
                d += stride;
            }

            // Pfeilspitze kurz vor dem Zielsystem (M135).
            let arrow_tip = p1 - dir * arrow_inset;
            let right = Vec2::new(-dir.y, dir.x);
            let arrow_len = 7.5_f32;
            let arrow_half_w = 4.2_f32;
            let wing_l = arrow_tip - dir * arrow_len - right * arrow_half_w;
            let wing_r = arrow_tip - dir * arrow_len + right * arrow_half_w;
            painter.add(egui::Shape::convex_polygon(
                vec![arrow_tip, wing_l, wing_r],
                Color32::from_rgba_unmultiplied(base_rgb[0], base_rgb[1], base_rgb[2], 220),
                Stroke::NONE,
            ));
        }

        draw_ship_triangle_colored(
            painter,
            ship_pos,
            dir,
            6.5,
            Color32::from_rgb(base_rgb[0], base_rgb[1], base_rgb[2]),
        );

        // M135: Kompaktes Runden-Badge direkt auf der Strecke.
        let turns_label = i18n.tf(
            "starmap.turns_short",
            &[("turns", &turns_remaining.to_string())],
        );
        let transit_text = if is_auto {
            format!("{turns_label} [A]")
        } else {
            turns_label
        };
        let badge_color = Color32::from_rgb(base_rgb[0], base_rgb[1], base_rgb[2]);
        let badge_center = ship_pos + Vec2::new(0.0, -14.0);
        let badge_w = (transit_text.len() as f32 * 6.0 + 10.0).max(26.0);
        let badge_rect = Rect::from_center_size(badge_center, Vec2::new(badge_w, 15.0));
        painter.rect_filled(
            badge_rect,
            4.0,
            Color32::from_rgba_unmultiplied(10, 16, 28, 228),
        );
        painter.rect_stroke(
            badge_rect,
            4.0,
            Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(base_rgb[0], base_rgb[1], base_rgb[2], 195),
            ),
            egui::StrokeKind::Inside,
        );
        painter.text(
            badge_center,
            Align2::CENTER_CENTER,
            transit_text,
            FontId::proportional(10.0),
            badge_color,
        );
    }
}

pub(super) fn draw_ship_triangle(painter: &egui::Painter, center: Pos2, dir: Vec2, size: f32) {
    draw_ship_triangle_colored(painter, center, dir, size, Color32::from_rgb(95, 225, 255));
}

pub(super) fn draw_ship_triangle_colored(
    painter: &egui::Painter,
    center: Pos2,
    dir: Vec2,
    size: f32,
    fill: Color32,
) {
    let forward = if dir.length_sq() > 0.001 {
        dir.normalized()
    } else {
        Vec2::new(0.0, -1.0)
    };
    let right = Vec2::new(-forward.y, forward.x);

    let tip = center + forward * size;
    let back_left = center - forward * (size * 0.7) - right * (size * 0.65);
    let back_right = center - forward * (size * 0.7) + right * (size * 0.65);

    painter.add(egui::Shape::convex_polygon(
        vec![tip, back_left, back_right],
        fill,
        Stroke::new(1.0_f32, Color32::from_rgb(20, 45, 70)),
    ));
}

pub(super) fn draw_galaxy_grid(
    painter: &egui::Painter,
    camera: &StarmapCamera,
    rect: Rect,
) {
    let grid_stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(40, 55, 85, 55));
    let step = 150.0_f32;

    // Quadranten über den gesamten sichtbaren Bereich ziehen (kein Rahmen).
    let world_min = camera.screen_to_world(rect.min, rect);
    let world_max = camera.screen_to_world(rect.max, rect);

    let mut x = (world_min.x / step).floor() * step;
    while x <= world_max.x {
        let p0 = camera.world_to_screen(Pos2::new(x, world_min.y), rect);
        let p1 = camera.world_to_screen(Pos2::new(x, world_max.y), rect);
        painter.line_segment([p0, p1], grid_stroke);
        x += step;
    }

    let mut y = (world_min.y / step).floor() * step;
    while y <= world_max.y {
        let p0 = camera.world_to_screen(Pos2::new(world_min.x, y), rect);
        let p1 = camera.world_to_screen(Pos2::new(world_max.x, y), rect);
        painter.line_segment([p0, p1], grid_stroke);
        y += step;
    }
}

/// Liefert die Darstellungsfarbe für einen `StarType`.
#[must_use]
pub const fn star_color(star_type: StarType) -> Color32 {
    match star_type {
        StarType::Blue => Color32::from_rgb(120, 185, 255),
        StarType::White => Color32::from_rgb(235, 242, 255),
        StarType::Yellow => Color32::from_rgb(255, 224, 115),
        StarType::Orange => Color32::from_rgb(255, 160, 80),
        StarType::Red => Color32::from_rgb(235, 90, 80),
    }
}

pub(super) fn empire_border_color(state: &GameState, owner: EmpireId, lens: MapLens) -> Color32 {
    if lens == MapLens::Diplomacy {
        if owner == state.empire.id {
            return Color32::from_rgb(75, 220, 140);
        }
        let stance = state
            .relations
            .iter()
            .find(|r| r.empire_id == owner)
            .map(|r| r.stance);
        return match stance {
            Some(
                DiplomaticStance::Alliance
                    | DiplomaticStance::NonAggressionPact
                    | DiplomaticStance::TradeAgreement,
            ) => {
                Color32::from_rgb(80, 220, 130)
            }
            Some(DiplomaticStance::War) => Color32::from_rgb(245, 85, 85),
            _ => Color32::from_rgb(240, 205, 85),
        };
    }

    if owner == state.empire.id {
        let rgb = state.empire.emblem.primary_rgb;
        return Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
    }
    const AI_PALETTE: [[u8; 3]; 7] = [
        [235, 95, 95],
        [240, 165, 75],
        [185, 110, 245],
        [95, 215, 140],
        [245, 115, 190],
        [105, 195, 245],
        [235, 215, 95],
    ];
    let rgb = AI_PALETTE[(owner.0 as usize) % AI_PALETTE.len()];
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

pub(super) fn draw_political_borders(
    painter: &egui::Painter,
    state: &GameState,
    camera: &StarmapCamera,
    rect: Rect,
) {
    let (fill_alpha, stroke_alpha, stroke_width) = match camera.lens {
        MapLens::Standard => (5_u8, 24_u8, 0.8_f32),
        MapLens::Diplomacy => (14_u8, 58_u8, 1.0_f32),
        MapLens::TradePiracy => (3_u8, 14_u8, 0.7_f32),
        MapLens::Resources | MapLens::RangeSensors => (4_u8, 18_u8, 0.75_f32),
    };

    for territory in &camera.border_cache.territories {
        let screen_min = camera.world_to_screen(territory.bounds.min, rect);
        let screen_max = camera.world_to_screen(territory.bounds.max, rect);
        if !rect
            .expand(120.0)
            .intersects(Rect::from_min_max(screen_min, screen_max))
        {
            continue;
        }
        let base = empire_border_color(state, territory.owner, camera.lens);
        let fill = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), fill_alpha);
        let stroke = Stroke::new(
            stroke_width,
            Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), stroke_alpha),
        );

        if !territory.fill_triangles.is_empty() && fill_alpha > 0 {
            let mut mesh = egui::Mesh::default();
            mesh.vertices.reserve(territory.fill_triangles.len() * 3);
            mesh.indices.reserve(territory.fill_triangles.len() * 3);
            for tri in &territory.fill_triangles {
                let base_idx = mesh.vertices.len() as u32;
                for &wp in tri {
                    mesh.vertices.push(egui::epaint::Vertex {
                        pos: camera.world_to_screen(wp, rect),
                        uv: egui::epaint::WHITE_UV,
                        color: fill,
                    });
                }
                mesh.indices
                    .extend_from_slice(&[base_idx, base_idx + 1, base_idx + 2]);
            }
            painter.add(egui::Shape::mesh(mesh));
        }

        for loop_pts in &territory.contour_loops {
            if loop_pts.len() < 3 {
                continue;
            }
            let screen_pts: Vec<Pos2> = loop_pts
                .iter()
                .map(|&wp| camera.world_to_screen(wp, rect))
                .collect();
            painter.add(egui::Shape::closed_line(screen_pts, stroke));
        }
    }
}

pub(super) fn draw_resource_lens_badges(
    painter: &egui::Painter,
    state: &GameState,
    i18n: &I18n,
    camera: &StarmapCamera,
    rect: Rect,
) {
    for sys in &state.galaxy.systems {
        if !state.is_explored(sys.id) {
            continue;
        }
        let pos = camera.world_to_screen(Pos2::new(sys.x, sys.y), rect);
        if !rect.expand(48.0).contains(pos) {
            continue;
        }
        let mut tags: Vec<(&str, Color32)> = Vec::new();
        if sys.wonder.is_some() {
            tags.push((i18n.t("lens.tag.wonder"), Color32::from_rgb(255, 220, 95)));
        }
        for planet in &sys.planets {
            if let Some(dep) = planet.deposit {
                let (tag, col) = match dep {
                    ResourceDeposit::RichOreVeins => ("Fe", Color32::from_rgb(220, 165, 115)),
                    ResourceDeposit::CrystalVeins => ("KR", Color32::from_rgb(100, 235, 245)),
                    ResourceDeposit::Helium3Pockets => ("He3", Color32::from_rgb(255, 195, 95)),
                    ResourceDeposit::ExoticSpores => ("BIO", Color32::from_rgb(185, 130, 255)),
                };
                if !tags.iter().any(|(t, _)| *t == tag) {
                    tags.push((tag, col));
                }
            }
            let colonized = state.colonies.iter().any(|c| c.planet_id == planet.id);
            if !colonized
                && matches!(planet.biome, Biome::Gaia | Biome::Terran | Biome::Ocean)
                && !tags.iter().any(|(t, _)| *t == "★")
            {
                tags.push(("★", Color32::from_rgb(120, 240, 160)));
            }
        }
        if !tags.is_empty() {
            let mut x_off = -((tags.len() as f32 - 1.0) * 14.0);
            for (tag, col) in tags {
                let badge_pos = Pos2::new(pos.x + x_off, pos.y - 16.0);
                let bg = Rect::from_center_size(badge_pos, Vec2::new(26.0, 14.0));
                painter.rect_filled(bg, 3.0, Color32::from_rgba_unmultiplied(12, 18, 32, 225));
                painter.rect_stroke(
                    bg,
                    3.0,
                    Stroke::new(1.0_f32, col),
                    egui::StrokeKind::Inside,
                );
                painter.text(
                    badge_pos,
                    Align2::CENTER_CENTER,
                    tag,
                    FontId::proportional(9.5),
                    col,
                );
                x_off += 28.0;
            }
        }
    }
}

pub(super) fn draw_lens_toolbar(ctx: &egui::Context, camera: &mut StarmapCamera, i18n: &I18n, is_mobile: bool) {
    egui::Area::new(egui::Id::new("orion_map_lens_toolbar"))
        .anchor(Align2::CENTER_BOTTOM, [0.0, if is_mobile { -48.0 } else { -10.0 }])
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(Color32::from_rgba_unmultiplied(12, 18, 32, 232))
                .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(56, 82, 122)))
                .corner_radius(8.0)
                .inner_margin(egui::Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(i18n.t(camera.lens.legend_key()))
                                .small()
                                .color(Color32::from_rgb(175, 200, 230)),
                        );
                        ui.horizontal_wrapped(|ui| {
                            for lens in MapLens::ALL {
                                let active = camera.lens == lens;
                                let label = format!(
                                    "[{}] {}",
                                    lens.hotkey_num(),
                                    i18n.t(lens.i18n_key())
                                );
                                if ui
                                    .selectable_label(
                                        active,
                                        RichText::new(label).small().strong().color(if active {
                                            Color32::from_rgb(125, 225, 255)
                                        } else {
                                            Color32::from_rgb(190, 205, 225)
                                        }),
                                    )
                                    .clicked()
                                {
                                    camera.lens = lens;
                                }
                            }
                        });
                    });
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use moo_core::Galaxy;

    #[test]
    fn starmap_camera_zoom_never_panics_on_large_viewport() {
        let galaxy = Galaxy::generate(42, 8);
        let huge_viewport = Rect::from_min_size(Pos2::ZERO, Vec2::new(3840.0, 2160.0));
        let mut cam = StarmapCamera::default();
        cam.fit_to_galaxy(&galaxy, huge_viewport);
        assert!(cam.zoom <= MAX_ZOOM && cam.zoom > 0.0);
        cam.zoom_by(0.8, &galaxy, huge_viewport);
        cam.zoom_by(1.25, &galaxy, huge_viewport);
        assert!(cam.zoom <= MAX_ZOOM && cam.zoom > 0.0);
        cam.clamp_center(&galaxy, huge_viewport);
    }
}
