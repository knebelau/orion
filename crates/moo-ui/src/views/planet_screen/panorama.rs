use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BuildingSlotZone {
    Orbit,
    Horizon,
    Midground,
    Surface,
}

pub(super) fn building_slot_zone(id: &moo_core::BuildingId) -> BuildingSlotZone {
    match id.as_str() {
        "orbital_shipyard"
        | "star_base"
        | "star_fortress"
        | "artemis_system_net"
        | "planetary_shield_gen"
        | "grand_shipyard"
        | "eternal_shipyard"
        | "free_trade_port"
        | "orbital_space_elevator" => BuildingSlotZone::Orbit,
        "research_lab"
        | "supercomputer"
        | "quantum_institute"
        | "missile_base"
        | "fusion_plant"
        | "deep_space_observatory"
        | "deep_space_sensor_array"
        | "subspace_jammer"
        | "planetary_flak_battery"
        | "weather_control_net"
        | "solar_array"
        | "fusion_reactor"
        | "antimatter_plant"
        | "singularity_power_core"
        | "singular_reactor" => BuildingSlotZone::Horizon,
        "automated_factory"
        | "robo_miner_plant"
        | "hydroponic_farm"
        | "soil_enrichment"
        | "pollution_processor"
        | "hydroponic_tower"
        | "algae_bioreactor"
        | "geothermal_plant"
        | "automated_foundry"
        | "nano_assembly_hall"
        | "robotic_manufacturing"
        | "gravity_forge"
        | "eco_filter"
        | "nuclear_waste_disposal"
        | "atmosphere_purifier"
        | "recycling_complex" => BuildingSlotZone::Midground,
        _ => BuildingSlotZone::Surface,
    }
}

pub(super) fn biome_panorama_palette(biome: moo_core::Biome) -> (Color32, Color32, Color32) {
    use moo_core::Biome;
    match biome {
        Biome::Gaia => (
            Color32::from_rgb(16, 44, 82),
            Color32::from_rgb(38, 128, 72),
            Color32::from_rgb(52, 155, 84),
        ),
        Biome::Terran => (
            Color32::from_rgb(18, 40, 78),
            Color32::from_rgb(44, 112, 68),
            Color32::from_rgb(62, 134, 78),
        ),
        Biome::Ocean => (
            Color32::from_rgb(14, 36, 76),
            Color32::from_rgb(24, 82, 145),
            Color32::from_rgb(32, 108, 175),
        ),
        Biome::Swamp => (
            Color32::from_rgb(24, 42, 40),
            Color32::from_rgb(56, 88, 52),
            Color32::from_rgb(70, 104, 58),
        ),
        Biome::Desert | Biome::Arid => (
            Color32::from_rgb(42, 32, 54),
            Color32::from_rgb(148, 108, 58),
            Color32::from_rgb(176, 134, 74),
        ),
        Biome::Tundra => (
            Color32::from_rgb(20, 34, 62),
            Color32::from_rgb(122, 154, 178),
            Color32::from_rgb(154, 184, 206),
        ),
        Biome::Toxic => (
            Color32::from_rgb(28, 44, 26),
            Color32::from_rgb(92, 118, 44),
            Color32::from_rgb(112, 142, 52),
        ),
        Biome::Radiated => (
            Color32::from_rgb(48, 22, 38),
            Color32::from_rgb(116, 56, 72),
            Color32::from_rgb(138, 68, 86),
        ),
        Biome::Barren => (
            Color32::from_rgb(14, 18, 30),
            Color32::from_rgb(76, 80, 92),
            Color32::from_rgb(96, 100, 112),
        ),
    }
}

/// Berechneter Platzierungs-Slot für ein Gebäude auf der Planetenoberfläche (M53).
#[derive(Debug, Clone)]
pub(super) struct PlacedBuildingSlot {
    pub(super) building_id: moo_core::BuildingId,
    pub(super) zone: BuildingSlotZone,
    pub(super) center: egui::Pos2,
    pub(super) size_px: f32,
}

/// Berechnet organische, tiefengestaffelte Panorama-Slots über 4 Landschaftsebenen (M78):
/// Orbit/Himmel oberhalb der Landschaft sowie 3 gestaffelte Terrassen-Ebenen (Hintergrund,
/// Mittelgrund, Vordergrund) strikt im unteren Bodenbereich – perspektivisch skaliert
/// und garantiert 2D-überlappungsfrei auf Desktop und Mobile.
pub(super) fn compute_building_slots(
    buildings: &[moo_core::BuildingId],
    canvas_rect: egui::Rect,
    split_y: f32,
    is_mobile: bool,
) -> Vec<PlacedBuildingSlot> {
    let mut orbit_blds = Vec::new();
    let mut horizon_blds = Vec::new();
    let mut midground_blds = Vec::new();
    let mut surface_blds = Vec::new();
    for bid in buildings {
        match building_slot_zone(bid) {
            BuildingSlotZone::Orbit => orbit_blds.push(bid.clone()),
            BuildingSlotZone::Horizon => horizon_blds.push(bid.clone()),
            BuildingSlotZone::Midground => midground_blds.push(bid.clone()),
            BuildingSlotZone::Surface => surface_blds.push(bid.clone()),
        }
    }

    let clamped_split = split_y.clamp(
        canvas_rect.min.y + 24.0,
        (canvas_rect.max.y - 60.0).max(canvas_rect.min.y + 24.0),
    );
    let pano_h = (clamped_split - canvas_rect.min.y).max(24.0);
    let terrace_h = (canvas_rect.max.y - clamped_split).max(60.0);

    let base_px = if is_mobile { 32.0_f32 } else { 52.0_f32 };
    let min_gap = if is_mobile { 4.0_f32 } else { 10.0_f32 };
    let side_pad = if is_mobile { 10.0_f32 } else { 24.0_f32 };
    let usable_w = (canvas_rect.width() - side_pad * 2.0).max(32.0);

    // 4 klar getrennte Tiefenebenen:
    // - Orbit bleibt hoch im Himmel (oberhalb der Berge/Gewässer).
    // - Alle Bodengebäude (Horizon, Midground, Surface) stehen strikt auf der unteren Terrasse (>= split_y).
    // (zone, band_center_y, band_max_h, y_min, y_max, wave_amp_px, depth_scale, x_phase_offset, items)
    let layers = [
        (
            BuildingSlotZone::Orbit,
            canvas_rect.min.y + pano_h * 0.22,
            (pano_h * 0.30).max(20.0),
            canvas_rect.min.y + 2.0,
            clamped_split - 2.0,
            pano_h * 0.03,
            0.78_f32,
            0.0_f32,
            orbit_blds,
        ),
        (
            BuildingSlotZone::Horizon,
            clamped_split + terrace_h * 0.19,
            (terrace_h * 0.29).max(20.0),
            clamped_split + 1.0,
            canvas_rect.max.y - 2.0,
            terrace_h * 0.025,
            0.74_f32,
            0.35_f32,
            horizon_blds,
        ),
        (
            BuildingSlotZone::Midground,
            clamped_split + terrace_h * 0.50,
            (terrace_h * 0.31).max(20.0),
            clamped_split + 1.0,
            canvas_rect.max.y - 2.0,
            terrace_h * 0.025,
            0.88_f32,
            -0.30_f32,
            midground_blds,
        ),
        (
            BuildingSlotZone::Surface,
            clamped_split + terrace_h * 0.82,
            (terrace_h * 0.32).max(20.0),
            clamped_split + 1.0,
            canvas_rect.max.y - 2.0,
            terrace_h * 0.02,
            1.00_f32,
            0.20_f32,
            surface_blds,
        ),
    ];

    let max_per_layer = (((usable_w + min_gap) / (20.0 + min_gap)).floor() as usize).max(1);
    let mut placed = Vec::with_capacity(buildings.len().min(max_per_layer * 4));

    for (
        zone,
        band_center_y,
        band_max_h,
        y_min,
        y_max,
        wave_amp_px,
        depth_scale,
        phase_offset,
        mut items,
    ) in layers
    {
        if items.len() > max_per_layer {
            items.truncate(max_per_layer);
        }
        let count = items.len();
        if count == 0 {
            continue;
        }
        let target_px = (base_px * depth_scale).min(band_max_h);
        let max_slot_w = ((usable_w - min_gap * (count.saturating_sub(1) as f32)) / count as f32)
            .clamp(20.0, target_px);
        let size_px = max_slot_w.min(target_px).floor().max(20.0);
        let half = size_px * 0.5;

        let step = if count == 1 {
            0.0
        } else {
            ((usable_w - size_px) / (count as f32 - 1.0)).min(size_px * 2.45)
        };
        let total_span = step * (count.saturating_sub(1) as f32) + size_px;
        let max_shift = ((usable_w - total_span) * 0.5).max(0.0);
        let shift_px = (phase_offset * size_px * 0.55).clamp(-max_shift, max_shift);
        let start_x = canvas_rect.center().x - total_span * 0.5 + half + shift_px;

        let max_wave = ((band_max_h - size_px) * 0.40).max(0.0).min(wave_amp_px);

        for (idx, bid) in items.into_iter().enumerate() {
            let cx = (start_x + idx as f32 * step)
                .clamp(
                    canvas_rect.min.x + side_pad + half,
                    canvas_rect.max.x - side_pad - half,
                )
                .round();
            // Organische Höhenvariation (leichte Bogen-/Hügellinie je Gebäude-Index)
            let wave = if count <= 1 {
                0.0
            } else {
                let t = (idx as f32 / (count as f32 - 1.0)) * std::f32::consts::PI;
                let dir = if idx % 2 == 0 { -1.0 } else { 0.85 };
                (t.sin() * 0.65 + dir * 0.35) * max_wave
            };
            let min_cy = y_min + half;
            let max_cy = (y_max - half).max(min_cy);
            let cy = (band_center_y + wave).clamp(min_cy, max_cy).round();
            placed.push(PlacedBuildingSlot {
                building_id: bid,
                zone,
                center: egui::Pos2::new(cx, cy),
                size_px,
            });
        }
    }

    // Maler-Reihenfolge: von hinten (kleines y) nach vorne (großes y)
    placed.sort_by(|a, b| a.center.y.total_cmp(&b.center.y));
    placed
}

/// Gekapselte Slot-Zeichenfunktion für ein Gebäude in der Planeten-Landschaft (M32/M33/M53).
/// Zeichnet Bau-Plattform, Bodenschatten, Pixelart-Sprite sowie Hover-/Auswahl-Highlight.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_building_slot(
    painter: &egui::Painter,
    sprites: &SpriteAtlas,
    building_id: &moo_core::BuildingId,
    zone: BuildingSlotZone,
    center: egui::Pos2,
    size_px: f32,
    hovered: bool,
    selected: bool,
) -> egui::Rect {
    let px = size_px.max(22.0);
    let snapped = egui::Pos2::new(center.x.round(), center.y.round());
    let slot_rect = egui::Rect::from_center_size(snapped, Vec2::splat(px));

    // Bodenschatten für Landschaftsgebäude, subtiler Orbit-Ring für Raumstationen (M78)
    if zone == BuildingSlotZone::Orbit {
        painter.circle_stroke(
            snapped,
            px * 0.54,
            egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(110, 210, 255, 55)),
        );
    } else {
        let shadow_alpha = match zone {
            BuildingSlotZone::Horizon => 85,
            BuildingSlotZone::Midground => 115,
            BuildingSlotZone::Surface => 140,
            BuildingSlotZone::Orbit => 0,
        };
        let pad_rect = egui::Rect::from_center_size(
            egui::Pos2::new(snapped.x, slot_rect.max.y - 2.0),
            Vec2::new(px * 0.88, (px * 0.20).max(5.0)),
        );
        painter.rect_filled(
            pad_rect,
            px * 0.22,
            Color32::from_rgba_unmultiplied(10, 14, 24, shadow_alpha),
        );
    }

    if let Some(tex) = sprites.building(building_id) {
        let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0));
        painter.image(tex.id(), slot_rect, uv, Color32::WHITE);
    } else {
        painter.rect_filled(slot_rect.shrink(4.0), 3.0, Color32::from_rgb(140, 185, 225));
    }

    if selected {
        painter.rect_stroke(
            slot_rect.expand(2.0),
            2.0,
            egui::Stroke::new(2.0_f32, Color32::from_rgb(255, 220, 90)),
            egui::StrokeKind::Outside,
        );
    } else if hovered {
        painter.rect_filled(
            slot_rect,
            2.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 28),
        );
        painter.rect_stroke(
            slot_rect.expand(1.0),
            2.0,
            egui::Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(210, 240, 255, 230)),
            egui::StrokeKind::Outside,
        );
    }

    slot_rect
}

/// Zeichnet ein vertikal interpoliertes Farbverlaufs-Rechteck (GPU-glatt ohne Stufen).
fn paint_vertical_gradient(
    painter: &egui::Painter,
    rect: egui::Rect,
    top_col: Color32,
    bottom_col: Color32,
) {
    let mut mesh = egui::Mesh::default();
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.left_top(),
        uv: egui::epaint::WHITE_UV,
        color: top_col,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.right_top(),
        uv: egui::epaint::WHITE_UV,
        color: top_col,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.right_bottom(),
        uv: egui::epaint::WHITE_UV,
        color: bottom_col,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.left_bottom(),
        uv: egui::epaint::WHITE_UV,
        color: bottom_col,
    });
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(egui::Shape::mesh(mesh));
}

/// Zeichnet ein horizontal interpoliertes Farbverlaufs-Rechteck (z. B. für sanfte Rand-Vignette).
fn paint_horizontal_gradient(
    painter: &egui::Painter,
    rect: egui::Rect,
    left_col: Color32,
    right_col: Color32,
) {
    let mut mesh = egui::Mesh::default();
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.left_top(),
        uv: egui::epaint::WHITE_UV,
        color: left_col,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.right_top(),
        uv: egui::epaint::WHITE_UV,
        color: right_col,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.right_bottom(),
        uv: egui::epaint::WHITE_UV,
        color: right_col,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.left_bottom(),
        uv: egui::epaint::WHITE_UV,
        color: left_col,
    });
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(egui::Shape::mesh(mesh));
}

fn scale_color(c: Color32, r_mul: f32, g_mul: f32, b_mul: f32) -> Color32 {
    Color32::from_rgb(
        (f32::from(c.r()) * r_mul).clamp(0.0, 255.0) as u8,
        (f32::from(c.g()) * g_mul).clamp(0.0, 255.0) as u8,
        (f32::from(c.b()) * b_mul).clamp(0.0, 255.0) as u8,
    )
}

/// Zeichnet die weich verlaufende, atmosphärische Kolonie-Terrasse im unteren Panorama-Bereich.
fn draw_colony_terrace_ground(
    painter: &egui::Painter,
    canvas_rect: egui::Rect,
    terrace_rect: egui::Rect,
    split_y: f32,
    hill_col: Color32,
    ground_col: Color32,
    colony_seed: u64,
) {
    let th = terrace_rect.height().max(1.0);
    let tw = terrace_rect.width().max(1.0);
    let cx = terrace_rect.center().x;

    // 1. Durchgehend weicher 4-Stopp-Farbverlauf ohne harte Kanten
    let top_ground = scale_color(
        crate::theme::lerp_color(ground_col, hill_col, 0.25),
        0.72,
        0.75,
        0.70,
    );
    let upper_mid = scale_color(ground_col, 0.54, 0.57, 0.56);
    let lower_mid = scale_color(ground_col, 0.38, 0.41, 0.43);
    let deep_ground = scale_color(ground_col, 0.24, 0.27, 0.31);

    let y1 = terrace_rect.min.y + th * 0.34;
    let y2 = terrace_rect.min.y + th * 0.68;
    paint_vertical_gradient(
        painter,
        egui::Rect::from_min_max(terrace_rect.min, egui::Pos2::new(terrace_rect.max.x, y1)),
        top_ground,
        upper_mid,
    );
    paint_vertical_gradient(
        painter,
        egui::Rect::from_min_max(
            egui::Pos2::new(terrace_rect.min.x, y1),
            egui::Pos2::new(terrace_rect.max.x, y2),
        ),
        upper_mid,
        lower_mid,
    );
    paint_vertical_gradient(
        painter,
        egui::Rect::from_min_max(egui::Pos2::new(terrace_rect.min.x, y2), terrace_rect.max),
        lower_mid,
        deep_ground,
    );

    // 2. Weicher Alpha-Übergang über die Nahtstelle zum oberen Pixelart-Panorama
    let blend_top = Color32::from_rgba_unmultiplied(top_ground.r(), top_ground.g(), top_ground.b(), 0);
    paint_vertical_gradient(
        painter,
        egui::Rect::from_min_max(
            egui::Pos2::new(canvas_rect.min.x, split_y - 24.0),
            egui::Pos2::new(canvas_rect.max.x, split_y + 2.0),
        ),
        blend_top,
        top_ground,
    );

    // 3. Sanfte organische Gelände-Lichtungen & Bodenwellen (auf terrace_rect begrenzt)
    let terrace_painter = painter.with_clip_rect(terrace_rect);
    let light_tint = scale_color(ground_col, 1.05, 1.10, 0.96);
    let dark_tint = scale_color(ground_col, 0.18, 0.20, 0.24);
    for (fx, fy, rx, ry, is_light) in [
        (0.22_f32, 0.28_f32, 0.24_f32, 0.22_f32, true),
        (0.76_f32, 0.34_f32, 0.26_f32, 0.24_f32, true),
        (0.50_f32, 0.56_f32, 0.34_f32, 0.28_f32, true),
        (0.14_f32, 0.78_f32, 0.28_f32, 0.30_f32, false),
        (0.86_f32, 0.80_f32, 0.28_f32, 0.30_f32, false),
    ] {
        let base = if is_light { light_tint } else { dark_tint };
        let alpha = if is_light { 16 } else { 22 };
        let rect = egui::Rect::from_center_size(
            egui::Pos2::new(terrace_rect.min.x + tw * fx, terrace_rect.min.y + th * fy),
            Vec2::new(tw * rx * 2.0, th * ry * 2.0),
        );
        terrace_painter.rect_filled(
            rect,
            th * ry,
            Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), alpha),
        );
    }

    // 4. Perspektivische Kolonie-Promenade (dezente zentrale Allee mit sanftem Bodenlicht)
    let road_top_half = (tw * 0.018).clamp(8.0, 18.0);
    let road_bot_half = (tw * 0.068).clamp(28.0, 66.0);
    let road_top_col = Color32::from_rgba_unmultiplied(150, 175, 195, 16);
    let road_bot_col = Color32::from_rgba_unmultiplied(130, 160, 185, 34);
    let mut road_mesh = egui::Mesh::default();
    road_mesh.vertices.push(egui::epaint::Vertex {
        pos: egui::Pos2::new(cx - road_top_half, terrace_rect.min.y),
        uv: egui::epaint::WHITE_UV,
        color: road_top_col,
    });
    road_mesh.vertices.push(egui::epaint::Vertex {
        pos: egui::Pos2::new(cx + road_top_half, terrace_rect.min.y),
        uv: egui::epaint::WHITE_UV,
        color: road_top_col,
    });
    road_mesh.vertices.push(egui::epaint::Vertex {
        pos: egui::Pos2::new(cx + road_bot_half, terrace_rect.max.y),
        uv: egui::epaint::WHITE_UV,
        color: road_bot_col,
    });
    road_mesh.vertices.push(egui::epaint::Vertex {
        pos: egui::Pos2::new(cx - road_bot_half, terrace_rect.max.y),
        uv: egui::epaint::WHITE_UV,
        color: road_bot_col,
    });
    road_mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    terrace_painter.add(egui::Shape::mesh(road_mesh));

    // Dezente Rand-Markierungen entlang der Promenade
    let edge_col = Color32::from_rgba_unmultiplied(180, 215, 240, 26);
    terrace_painter.line_segment(
        [
            egui::Pos2::new(cx - road_top_half, terrace_rect.min.y),
            egui::Pos2::new(cx - road_bot_half, terrace_rect.max.y),
        ],
        egui::Stroke::new(1.0_f32, edge_col),
    );
    terrace_painter.line_segment(
        [
            egui::Pos2::new(cx + road_top_half, terrace_rect.min.y),
            egui::Pos2::new(cx + road_bot_half, terrace_rect.max.y),
        ],
        egui::Stroke::new(1.0_f32, edge_col),
    );

    // 5. Deterministische Mikro-Terrain-Struktur (feine Gras-/Gesteins-Akzente mit Tiefenskalierung)
    for i in 0..48_u64 {
        let mut h = i
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(colony_seed.wrapping_mul(1_442_695_040_888_963_407))
            .wrapping_add(1_013_904_223);
        h ^= h >> 27;
        let fx = ((h & 0xFFFF) as f32) / 65535.0;
        let fy = (((h >> 16) & 0xFFFF) as f32) / 65535.0;
        let px = terrace_rect.min.x + 8.0 + fx * (tw - 16.0).max(1.0);
        let py = terrace_rect.min.y + 4.0 + fy * (th - 8.0).max(1.0);
        let w = 2.0 + fy * 5.0;
        let h_px = 1.0 + fy * 1.2;
        let col = if (h >> 32) & 1 == 0 {
            Color32::from_rgba_unmultiplied(light_tint.r(), light_tint.g(), light_tint.b(), 24)
        } else {
            Color32::from_rgba_unmultiplied(dark_tint.r(), dark_tint.g(), dark_tint.b(), 30)
        };
        terrace_painter.rect_filled(
            egui::Rect::from_center_size(egui::Pos2::new(px, py), Vec2::new(w, h_px)),
            1.0,
            col,
        );
    }

    // 6. Sanfte seitliche Vignette für mehr Raumtiefe
    let vig_w = (tw * 0.14).clamp(24.0, 120.0);
    let vig_edge = Color32::from_rgba_unmultiplied(6, 10, 18, 55);
    let vig_clear = Color32::from_rgba_unmultiplied(6, 10, 18, 0);
    paint_horizontal_gradient(
        &terrace_painter,
        egui::Rect::from_min_max(
            terrace_rect.min,
            egui::Pos2::new(terrace_rect.min.x + vig_w, terrace_rect.max.y),
        ),
        vig_edge,
        vig_clear,
    );
    paint_horizontal_gradient(
        &terrace_painter,
        egui::Rect::from_min_max(
            egui::Pos2::new(terrace_rect.max.x - vig_w, terrace_rect.min.y),
            terrace_rect.max,
        ),
        vig_clear,
        vig_edge,
    );
}

/// Zeichnet das visuelle Planeten-Panorama mit Pixelart-Biom-Hintergrund und großzügiger Bau-Terrasse (M32/M33/M53).
pub(super) fn draw_planet_panorama(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    overview: &moo_core::ColonyOverview,
    colony: &Colony,
    is_mobile: bool,
) -> Option<GameCommand> {
    let mut cmd = None;
    let sel_key = egui::Id::new(("panorama_selected_bld", colony.id.0));
    let mut selected_bld: Option<moo_core::BuildingId> = ui
        .ctx()
        .data(|d| d.get_temp::<Option<moo_core::BuildingId>>(sel_key))
        .unwrap_or(None);

    // Bereinigen, falls Gebäude abgerissen wurde
    if let Some(ref bid) = selected_bld {
        if !colony.buildings.contains(bid) {
            selected_bld = None;
        }
    }

    // M53: Großzügige Gesamtfläche = oberes Biom-Panorama + untere Kolonie-Bauterrasse
    let canvas_h = if is_mobile { 204.0 } else { 336.0 };
    let pano_h = if is_mobile { 112.0 } else { 172.0 };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), canvas_h), egui::Sense::click());
    let painter = ui.painter_at(rect);
    let split_y = (rect.min.y + pano_h).round();
    let pano_rect = egui::Rect::from_min_max(rect.min, egui::Pos2::new(rect.max.x, split_y));
    let terrace_rect = egui::Rect::from_min_max(egui::Pos2::new(rect.min.x, split_y), rect.max);
    let (sky_col, hill_col, ground_col) = biome_panorama_palette(overview.biome);

    // 1. Pixelart-Biom-Panorama im oberen Bereich (640x240 NEAREST) mit prozeduralem Fallback
    if let Some(pano_tex) = sprites.biome_panorama(overview.biome) {
        let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0));
        painter.image(pano_tex.id(), pano_rect, uv, Color32::WHITE);
    } else {
        let horizon_y = pano_rect.min.y + pano_rect.height() * 0.56;
        painter.rect_filled(pano_rect, 4.0, sky_col);
        for i in 0..24_u32 {
            let h = i.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let sx = pano_rect.min.x + ((h & 0xFFFF) as f32 / 65535.0) * pano_rect.width();
            let sy =
                pano_rect.min.y + (((h >> 16) & 0xFFFF) as f32 / 65535.0) * (pano_rect.height() * 0.45);
            painter.circle_filled(
                egui::Pos2::new(sx, sy),
                1.1_f32,
                Color32::from_rgba_unmultiplied(230, 240, 255, 130),
            );
        }
        for hill_i in 0..5 {
            let hx = pano_rect.min.x + pano_rect.width() * (0.1 + hill_i as f32 * 0.21);
            let hr = pano_rect.height() * (0.34 + (hill_i % 2) as f32 * 0.08);
            painter.circle_filled(egui::Pos2::new(hx, horizon_y + hr * 0.35), hr, hill_col);
        }
        let ground_rect =
            egui::Rect::from_min_max(egui::Pos2::new(pano_rect.min.x, horizon_y), pano_rect.max);
        painter.rect_filled(ground_rect, 0.0, ground_col);
    }

    // 1a. Weich verlaufende, atmosphärische Kolonie-Bauterrasse im unteren Bereich
    draw_colony_terrace_ground(
        &painter,
        rect,
        terrace_rect,
        split_y,
        hill_col,
        ground_col,
        u64::from(colony.id.0),
    );

    // 1b. Dezente Kolonie-Siedlungslichter am Panorama-Horizont (M47)
    let hab_count = (colony.population as usize).clamp(1, 12);
    let skyline_y = split_y - 6.0;
    for i in 0..hab_count {
        let frac = (i as f32 + 0.5) / (hab_count as f32);
        let hx = (rect.min.x + 56.0 + frac * (rect.width() - 112.0).max(24.0)).round();
        let tw = if is_mobile { 6.0 } else { 9.0 };
        let th_dome = if is_mobile {
            6.0 + ((i * 5) % 5) as f32
        } else {
            9.0 + ((i * 7) % 8) as f32
        };
        let hy = (skyline_y + ((i % 3) as f32 - 1.0) * 2.5).round();
        let dome_r = tw * 0.45;
        painter.circle_filled(
            egui::Pos2::new(hx, hy - th_dome * 0.4),
            dome_r,
            Color32::from_rgba_unmultiplied(125, 205, 235, 155),
        );
        let base = egui::Rect::from_min_max(
            egui::Pos2::new(hx - tw * 0.5, hy - th_dome * 0.4),
            egui::Pos2::new(hx + tw * 0.5, hy),
        );
        painter.rect_filled(base, 1.0, Color32::from_rgba_unmultiplied(48, 62, 86, 205));
        painter.rect_filled(
            egui::Rect::from_min_size(egui::Pos2::new(hx - 2.0, hy - 3.0), Vec2::new(4.0, 2.0)),
            0.0,
            Color32::from_rgb(252, 226, 132),
        );
    }

    // Außenrahmen um das gesamte Planeten-Canvas
    painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(120, 145, 180, 110)),
        egui::StrokeKind::Inside,
    );

    // Namensplakette oben links + Gebäudezähler oben rechts
    let badge_text = format!(
        "{}  |  Pop {}/{}",
        overview.planet_name, colony.population, colony.max_population
    );
    let badge_rect = egui::Rect::from_min_size(
        egui::Pos2::new(rect.min.x + 8.0, rect.min.y + 7.0),
        Vec2::new(
            (badge_text.len() as f32 * 6.8 + 16.0).min(rect.width() * 0.62),
            20.0,
        ),
    );
    painter.rect_filled(
        badge_rect,
        3.0,
        Color32::from_rgba_unmultiplied(10, 15, 28, 195),
    );
    painter.rect_stroke(
        badge_rect,
        3.0,
        egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(110, 165, 215, 130)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        egui::Pos2::new(badge_rect.min.x + 8.0, badge_rect.center().y),
        egui::Align2::LEFT_CENTER,
        badge_text,
        egui::FontId::proportional(11.5),
        Color32::from_rgb(215, 235, 255),
    );

    let bld_count_text = format!(
        "{}: {}/{}",
        i18n.t("colony.buildings.built"),
        colony.buildings.len(),
        engine.db().buildings.len()
    );
    let count_w = (bld_count_text.len() as f32 * 6.2 + 16.0).min(rect.width() * 0.34);
    let count_rect = egui::Rect::from_min_size(
        egui::Pos2::new(rect.max.x - count_w - 8.0, rect.min.y + 7.0),
        Vec2::new(count_w, 20.0),
    );
    painter.rect_filled(
        count_rect,
        3.0,
        Color32::from_rgba_unmultiplied(10, 15, 28, 195),
    );
    painter.rect_stroke(
        count_rect,
        3.0,
        egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(110, 165, 215, 130)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        count_rect.center(),
        egui::Align2::CENTER_CENTER,
        bld_count_text,
        egui::FontId::proportional(10.5),
        Color32::from_rgb(195, 225, 255),
    );

    // 2. Gebaute Gebäude überlappungsfrei auf Orbit & 2-reihige Bau-Terrassen verteilen (M53)
    let slots = compute_building_slots(&colony.buildings, rect, split_y, is_mobile);
    let show_inline_labels = !is_mobile && slots.len() <= 10;

    let hover_pos = response.hover_pos();
    let click_pos = if response.clicked() {
        response.interact_pointer_pos()
    } else {
        None
    };

    for slot in &slots {
        let hit_rect = egui::Rect::from_center_size(slot.center, Vec2::splat(slot.size_px));
        let is_hovered = hover_pos.is_some_and(|hp| hit_rect.contains(hp));
        let is_sel = selected_bld.as_ref() == Some(&slot.building_id);
        let slot_rect = draw_building_slot(
            &painter,
            sprites,
            &slot.building_id,
            slot.zone,
            slot.center,
            slot.size_px,
            is_hovered,
            is_sel,
        );

        // Kompaktes Namensschild unter dem Gebäude (bei Hover/Auswahl oder <= 10 Gebäuden auf Desktop)
        if is_hovered || is_sel || show_inline_labels {
            if let Some(def) = engine.db().building(&slot.building_id) {
                let raw_name = i18n.building_name(def);
                let short_name: String = if !is_hovered && !is_sel && raw_name.chars().count() > 14
                {
                    let mut s: String = raw_name.chars().take(13).collect();
                    s.push('.');
                    s
                } else {
                    raw_name.to_string()
                };
                let label_w = (short_name.chars().count() as f32 * 5.6 + 8.0)
                    .min(rect.width() * 0.28)
                    .max(36.0);
                let label_y = (slot_rect.max.y + 7.0).min(rect.max.y - 8.0);
                let label_rect = egui::Rect::from_center_size(
                    egui::Pos2::new(
                        slot.center
                            .x
                            .clamp(rect.min.x + label_w * 0.5 + 4.0, rect.max.x - label_w * 0.5 - 4.0),
                        label_y,
                    ),
                    Vec2::new(label_w, 13.0),
                );
                let bg_alpha = if is_hovered || is_sel { 225 } else { 165 };
                painter.rect_filled(
                    label_rect,
                    2.0,
                    Color32::from_rgba_unmultiplied(8, 12, 22, bg_alpha),
                );
                let txt_col = if is_sel {
                    Color32::from_rgb(255, 225, 110)
                } else if is_hovered {
                    Color32::WHITE
                } else {
                    Color32::from_rgb(205, 220, 240)
                };
                painter.text(
                    label_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    short_name,
                    egui::FontId::proportional(9.5),
                    txt_col,
                );
            }
        }

        if is_hovered {
            if let Some(def) = engine.db().building(&slot.building_id) {
                egui::show_tooltip_at_pointer(
                    ui.ctx(),
                    ui.layer_id(),
                    egui::Id::new(("pano_bld_tip", slot.building_id.as_str())),
                    |ui| {
                        ui.label(RichText::new(i18n.building_name(def)).strong());
                        ui.weak(building_bonus_summary(def, i18n));
                        ui.small(i18n.t("panorama.click_hint"));
                    },
                );
            }
        }
        if let Some(cp) = click_pos {
            if slot_rect.contains(cp) {
                selected_bld = if is_sel {
                    None
                } else {
                    Some(slot.building_id.clone())
                };
            }
        }
    }

    if colony.buildings.is_empty() {
        painter.text(
            terrace_rect.center(),
            egui::Align2::CENTER_CENTER,
            i18n.t("panorama.empty_hint"),
            egui::FontId::proportional(12.0),
            Color32::from_rgba_unmultiplied(220, 232, 248, 195),
        );
    }

    // Detail- & Abriss-Leiste für das ausgewählte Gebäude im Panorama
    if let Some(bid) = selected_bld.clone() {
        if let Some(def) = engine.db().building(&bid) {
            let refund = (def.cost / 2).max(5);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(i18n.building_name(def)).strong());
                ui.weak(building_bonus_summary(def, i18n));
                let btn = i18n.tf("panorama.btn_demolish", &[("refund", &refund.to_string())]);
                if ui
                    .button(RichText::new(btn).color(Color32::from_rgb(255, 130, 130)))
                    .clicked()
                {
                    cmd = Some(GameCommand::DemolishBuilding {
                        colony_id: colony.id,
                        building_id: bid.clone(),
                    });
                    selected_bld = None;
                }
            });
        }
    }

    ui.ctx().data_mut(|d| d.insert_temp(sel_key, selected_bld));
    cmd
}

