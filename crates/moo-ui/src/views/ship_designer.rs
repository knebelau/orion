use egui::{Align2, Color32, FontId, Pos2, ProgressBar, Rect, RichText, ScrollArea, Sense, Stroke, Vec2};
use moo_core::{
    GameCommand, GameDatabase, GameEngine, HullBlueprintSlot, HullId, HullSlotKind, ShipSystemId,
    ShipSystemSlot, WeaponId,
};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas};

/// UI-lokaler Entwurfszustand für den visuellen Modul-Slot-Schiffsdesigner (M61).
#[derive(Debug, Clone)]
pub struct ShipDesignerState {
    pub name: String,
    pub selected_hull: HullId,
    pub weapons: Vec<WeaponId>,
    pub systems: Vec<ShipSystemId>,
    pub selected_slot_index: Option<usize>,
}

impl Default for ShipDesignerState {
    fn default() -> Self {
        Self {
            name: "Korvette Mk I".to_string(),
            selected_hull: HullId("scout_hull".to_string()),
            weapons: vec![WeaponId("laser_cannon".to_string())],
            systems: Vec::new(),
            selected_slot_index: Some(5),
        }
    }
}

fn slot_kind_label(kind: HullSlotKind, i18n: &I18n) -> &str {
    match kind {
        HullSlotKind::Weapon => i18n.t("designer.slot.weapon"),
        HullSlotKind::Shield => i18n.t("designer.slot.shield"),
        HullSlotKind::Armor => i18n.t("designer.slot.armor"),
        HullSlotKind::Computer => i18n.t("designer.slot.computer"),
        HullSlotKind::Drive => i18n.t("designer.slot.drive"),
        HullSlotKind::FuelCell => i18n.t("designer.slot.fuel_cell"),
        HullSlotKind::Special => i18n.t("designer.slot.special"),
    }
}

const fn slot_kind_color(kind: HullSlotKind) -> Color32 {
    match kind {
        HullSlotKind::Weapon => Color32::from_rgb(255, 112, 82),
        HullSlotKind::Shield => Color32::from_rgb(72, 218, 255),
        HullSlotKind::Armor => Color32::from_rgb(232, 184, 78),
        HullSlotKind::Computer => Color32::from_rgb(184, 132, 255),
        HullSlotKind::Drive => Color32::from_rgb(96, 228, 255),
        HullSlotKind::FuelCell => Color32::from_rgb(92, 224, 148),
        HullSlotKind::Special => Color32::from_rgb(242, 124, 212),
    }
}

const fn slot_kind_short(kind: HullSlotKind) -> &'static str {
    match kind {
        HullSlotKind::Weapon => "WPN",
        HullSlotKind::Shield => "SHD",
        HullSlotKind::Armor => "ARM",
        HullSlotKind::Computer => "CPU",
        HullSlotKind::Drive => "DRV",
        HullSlotKind::FuelCell => "FUL",
        HullSlotKind::Special => "SPC",
    }
}

/// Berechnet die lokale Ordinalnummer (0, 1, 2, ...) eines Slots unter allen Slots desselben Typs.
fn slot_kind_ordinal(slots: &[HullBlueprintSlot], slot_idx: usize) -> usize {
    let target = slots[slot_idx].kind;
    slots[..slot_idx].iter().filter(|s| s.kind == target).count()
}

/// Ermittelt den aktuell im Blueprint-Slot `slot_idx` installierten Modul-Namen (falls vorhanden).
fn installed_module_in_slot(
    designer: &ShipDesignerState,
    db: &GameDatabase,
    i18n: &I18n,
    slots: &[HullBlueprintSlot],
    slot_idx: usize,
) -> Option<(String, String)> {
    let slot = slots.get(slot_idx)?;
    let ord = slot_kind_ordinal(slots, slot_idx);
    match slot.kind {
        HullSlotKind::Weapon => {
            let wid = designer.weapons.get(ord)?;
            let def = db.weapon(wid)?;
            let name = i18n.weapon_name(def).to_string();
            let stats = i18n.tf(
                "designer.weapon_stats",
                &[
                    ("atk", &def.damage.to_string()),
                    ("space", &def.space.to_string()),
                    ("power", &def.power.to_string()),
                    ("cost", &def.cost.to_string()),
                ],
            );
            Some((name, stats))
        }
        other => {
            let sys_slot = other.to_system_slot()?;
            let matching: Vec<&ShipSystemId> = designer
                .systems
                .iter()
                .filter(|id| db.ship_system(id).is_some_and(|d| d.slot == sys_slot))
                .collect();
            let sid = *matching.get(ord)?;
            let def = db.ship_system(sid)?;
            let name = i18n.system_name(def).to_string();
            let stats = format!(
                "S:{} E:{} Cr:{} – {}",
                def.space,
                def.power,
                def.cost,
                i18n.system_desc(def)
            );
            Some((name, stats))
        }
    }
}

/// Entfernt das Modul im Blueprint-Slot `slot_idx`.
fn clear_slot(
    designer: &mut ShipDesignerState,
    db: &GameDatabase,
    slots: &[HullBlueprintSlot],
    slot_idx: usize,
) {
    let Some(slot) = slots.get(slot_idx) else {
        return;
    };
    let ord = slot_kind_ordinal(slots, slot_idx);
    match slot.kind {
        HullSlotKind::Weapon => {
            if ord < designer.weapons.len() {
                designer.weapons.remove(ord);
            }
        }
        other => {
            if let Some(sys_slot) = other.to_system_slot() {
                let positions: Vec<usize> = designer
                    .systems
                    .iter()
                    .enumerate()
                    .filter_map(|(i, id)| {
                        db.ship_system(id)
                            .is_some_and(|d| d.slot == sys_slot)
                            .then_some(i)
                    })
                    .collect();
                if let Some(&pos) = positions.get(ord) {
                    designer.systems.remove(pos);
                }
            }
        }
    }
}

/// Zeichnet ein kleines schematisches Modul-Icon direkt in einen Blueprint-Sockel (M61).
fn draw_slot_glyph(painter: &egui::Painter, center: Pos2, kind: HullSlotKind, color: Color32) {
    let stroke = Stroke::new(1.5_f32, color);
    match kind {
        HullSlotKind::Weapon => {
            // Fadenkreuz / Geschützlauf
            painter.circle_stroke(center, 5.5_f32, stroke);
            painter.line_segment(
                [center - Vec2::new(7.0, 0.0), center + Vec2::new(7.0, 0.0)],
                stroke,
            );
            painter.line_segment(
                [center - Vec2::new(0.0, 7.0), center + Vec2::new(0.0, 7.0)],
                stroke,
            );
        }
        HullSlotKind::Shield => {
            // Schild-Bogen + Kern
            painter.circle_stroke(center, 6.0_f32, stroke);
            painter.circle_filled(center, 2.2_f32, color);
        }
        HullSlotKind::Armor => {
            // Gepanzerte Raute
            let pts = vec![
                center + Vec2::new(0.0, -6.5),
                center + Vec2::new(6.5, 0.0),
                center + Vec2::new(0.0, 6.5),
                center + Vec2::new(-6.5, 0.0),
            ];
            painter.add(egui::Shape::closed_line(pts, stroke));
        }
        HullSlotKind::Computer => {
            // Prozessor-Chip
            let r = Rect::from_center_size(center, Vec2::splat(9.0));
            painter.rect_stroke(r, 1.5, stroke, egui::StrokeKind::Inside);
            painter.circle_filled(center, 1.8_f32, color);
        }
        HullSlotKind::Drive => {
            // Schub-Pfeile (>>)
            painter.line_segment(
                [center + Vec2::new(-5.0, -4.5), center + Vec2::new(0.0, 0.0)],
                stroke,
            );
            painter.line_segment(
                [center + Vec2::new(-5.0, 4.5), center + Vec2::new(0.0, 0.0)],
                stroke,
            );
            painter.line_segment(
                [center + Vec2::new(0.0, -4.5), center + Vec2::new(5.0, 0.0)],
                stroke,
            );
            painter.line_segment(
                [center + Vec2::new(0.0, 4.5), center + Vec2::new(5.0, 0.0)],
                stroke,
            );
        }
        HullSlotKind::FuelCell => {
            // Energiezelle
            let r = Rect::from_center_size(center, Vec2::new(8.0, 11.0));
            painter.rect_stroke(r, 1.5, stroke, egui::StrokeKind::Inside);
            painter.rect_filled(r.shrink(2.5), 0.5, color);
        }
        HullSlotKind::Special => {
            // Stern / Spezialmodul
            painter.line_segment(
                [center - Vec2::new(6.0, 0.0), center + Vec2::new(6.0, 0.0)],
                stroke,
            );
            painter.line_segment(
                [center - Vec2::new(0.0, 6.0), center + Vec2::new(0.0, 6.0)],
                stroke,
            );
            painter.line_segment(
                [center - Vec2::new(4.0, 4.0), center + Vec2::new(4.0, 4.0)],
                stroke,
            );
            painter.line_segment(
                [center + Vec2::new(-4.0, 4.0), center + Vec2::new(4.0, -4.0)],
                stroke,
            );
        }
    }
}

/// Zeichnet das grafische Rumpf-Blueprint-Raster mit klickbaren Modul-Sockeln (M61).
fn draw_blueprint_canvas(
    ui: &mut egui::Ui,
    db: &GameDatabase,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    designer: &mut ShipDesignerState,
    slots: &[HullBlueprintSlot],
    is_mobile: bool,
) {
    let canvas_h = if is_mobile { 210.0 } else { 255.0 };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), canvas_h), Sense::click());
    let painter = ui.painter_at(rect);

    // 1. Blueprint-Hintergrund & technisches Raster
    painter.rect_filled(rect, 6.0, Color32::from_rgb(7, 16, 31));
    let grid_stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(45, 130, 195, 32));
    let step = 24.0_f32;
    let mut gx = rect.min.x + step;
    while gx < rect.max.x {
        painter.line_segment(
            [Pos2::new(gx, rect.min.y), Pos2::new(gx, rect.max.y)],
            grid_stroke,
        );
        gx += step;
    }
    let mut gy = rect.min.y + step;
    while gy < rect.max.y {
        painter.line_segment(
            [Pos2::new(rect.min.x, gy), Pos2::new(rect.max.x, gy)],
            grid_stroke,
        );
        gy += step;
    }
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(72, 198, 255, 115)),
        egui::StrokeKind::Inside,
    );

    // 2. Holografische Schiffssilhouette (128x128 Pixelart-Sprite groß im Hintergrund, M89)
    if let Some(tex) = sprites.ship(&designer.selected_hull, false) {
        let ship_px = if is_mobile { 168.0 } else { 236.0 };
        let ship_rect = Rect::from_center_size(rect.center(), Vec2::splat(ship_px));
        painter.image(
            tex.id(),
            ship_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::from_rgba_unmultiplied(185, 232, 255, 115),
        );
    }

    // Blueprint-Kopfzeile oben links
    let hull_label = db
        .hull(&designer.selected_hull)
        .map_or_else(|| designer.selected_hull.as_str().to_string(), |h| {
            i18n.hull_name(h).to_string()
        });
    painter.text(
        rect.min + Vec2::new(10.0, 8.0),
        Align2::LEFT_TOP,
        format!("BLUEPRINT // {}", hull_label.to_uppercase()),
        FontId::monospace(11.0),
        Color32::from_rgba_unmultiplied(115, 215, 255, 200),
    );

    // 3. Klickbare Modul-Sockel auf der Schiffssilhouette
    let sock_size = if is_mobile {
        Vec2::new(34.0, 30.0)
    } else {
        Vec2::new(46.0, 38.0)
    };
    let hover_pos = response.hover_pos();
    let left_click = if response.clicked() {
        response.interact_pointer_pos()
    } else {
        None
    };
    let right_click = if response.secondary_clicked() {
        response.interact_pointer_pos()
    } else {
        None
    };

    let pad_x = 28.0_f32;
    let pad_y = 26.0_f32;
    let inner_w = (rect.width() - pad_x * 2.0).max(40.0);
    let inner_h = (rect.height() - pad_y * 2.0).max(40.0);

    for (idx, slot) in slots.iter().enumerate() {
        let center = Pos2::new(
            (rect.min.x + pad_x + slot.x * inner_w).round(),
            (rect.min.y + pad_y + slot.y * inner_h).round(),
        );
        let sock_rect = Rect::from_center_size(center, sock_size);
        let accent = slot_kind_color(slot.kind);
        let installed = installed_module_in_slot(designer, db, i18n, slots, idx);
        let is_selected = designer.selected_slot_index == Some(idx);
        let is_hovered = hover_pos.is_some_and(|hp| sock_rect.contains(hp));

        let fill = if installed.is_some() {
            Color32::from_rgba_unmultiplied(
                (f32::from(accent.r()) * 0.24) as u8,
                (f32::from(accent.g()) * 0.24) as u8,
                (f32::from(accent.b()) * 0.28) as u8,
                230,
            )
        } else {
            Color32::from_rgba_unmultiplied(11, 20, 36, 215)
        };
        let border_col = if is_selected {
            Color32::from_rgb(255, 228, 95)
        } else if is_hovered {
            Color32::WHITE
        } else if installed.is_some() {
            accent
        } else {
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 135)
        };
        let border_w = if is_selected { 2.2_f32 } else { 1.3_f32 };

        painter.rect_filled(sock_rect, 4.0, fill);
        painter.rect_stroke(
            sock_rect,
            4.0,
            Stroke::new(border_w, border_col),
            egui::StrokeKind::Inside,
        );

        let glyph_center = center - Vec2::new(0.0, 5.0);
        let glyph_col = if installed.is_some() {
            accent
        } else {
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 120)
        };
        draw_slot_glyph(&painter, glyph_center, slot.kind, glyph_col);

        let tag_text = if let Some((ref name, _)) = installed {
            let short: String = name.chars().take(6).collect();
            short
        } else {
            slot_kind_short(slot.kind).to_string()
        };
        painter.text(
            Pos2::new(center.x, sock_rect.max.y - 4.0),
            Align2::CENTER_BOTTOM,
            tag_text,
            FontId::proportional(9.0),
            if installed.is_some() {
                Color32::WHITE
            } else {
                Color32::from_rgb(155, 175, 205)
            },
        );

        if is_hovered {
            egui::show_tooltip_at_pointer(
                ui.ctx(),
                ui.layer_id(),
                egui::Id::new(("blueprint_slot_tip", idx)),
                |ui| {
                    ui.colored_label(
                        accent,
                        RichText::new(slot_kind_label(slot.kind, i18n)).strong(),
                    );
                    if let Some((ref name, ref stats)) = installed {
                        ui.label(RichText::new(name).strong());
                        ui.weak(stats);
                    } else {
                        ui.weak(i18n.t("designer.slot.empty"));
                    }
                },
            );
        }

        if let Some(cp) = left_click {
            if sock_rect.contains(cp) {
                designer.selected_slot_index = Some(idx);
            }
        }
        if let Some(rcp) = right_click {
            if sock_rect.contains(rcp) {
                clear_slot(designer, db, slots, idx);
                designer.selected_slot_index = Some(idx);
            }
        }
    }

    painter.text(
        Pos2::new(rect.center().x, rect.max.y - 6.0),
        Align2::CENTER_BOTTOM,
        i18n.t("designer.blueprint_hint"),
        FontId::proportional(10.0),
        Color32::from_rgba_unmultiplied(150, 185, 220, 190),
    );
}

/// Zeichnet die Modul-Auswahlpalette für den aktuell gewählten Blueprint-Slot (M61).
fn draw_slot_palette(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    i18n: &I18n,
    designer: &mut ShipDesignerState,
    slots: &[HullBlueprintSlot],
) {
    let db = engine.db();
    let unlocked_weapons = engine.unlocked_weapons();
    let unlocked_systems = engine.unlocked_systems();

    let slot_idx = designer
        .selected_slot_index
        .filter(|&i| i < slots.len())
        .unwrap_or(0);
    let Some(slot) = slots.get(slot_idx) else {
        return;
    };
    let accent = slot_kind_color(slot.kind);
    let installed = installed_module_in_slot(designer, db, i18n, slots, slot_idx);
    let ord = slot_kind_ordinal(slots, slot_idx);

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(
                accent,
                RichText::new(i18n.tf(
                    "designer.palette_heading",
                    &[("slot", slot_kind_label(slot.kind, i18n))],
                ))
                .strong(),
            );
            if installed.is_some() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(
                            RichText::new(i18n.t("designer.slot.clear"))
                                .color(Color32::from_rgb(255, 130, 120)),
                        )
                        .clicked()
                    {
                        clear_slot(designer, db, slots, slot_idx);
                    }
                });
            }
        });
        ui.separator();

        match slot.kind {
            HullSlotKind::Weapon => {
                let current_wid = designer.weapons.get(ord).cloned();
                for weapon in &db.weapons {
                    let is_unlocked = unlocked_weapons.iter().any(|w| w.id == weapon.id);
                    let is_current = current_wid.as_ref() == Some(&weapon.id);
                    ui.add_enabled_ui(is_unlocked, |ui| {
                        let stats = i18n.tf(
                            "designer.weapon_stats",
                            &[
                                ("atk", &weapon.damage.to_string()),
                                ("space", &weapon.space.to_string()),
                                ("power", &weapon.power.to_string()),
                                ("cost", &weapon.cost.to_string()),
                            ],
                        );
                        let label = format!("{}  —  {stats}", i18n.weapon_name(weapon));
                        let resp = ui.selectable_label(is_current, label);
                        if resp.clicked() {
                            if ord < designer.weapons.len() {
                                designer.weapons[ord] = weapon.id.clone();
                            } else {
                                designer.weapons.push(weapon.id.clone());
                            }
                        }
                        if !is_unlocked {
                            if let Some(req) = &weapon.required_tech {
                                let tech_name = db.tech(req).map_or_else(
                                    || req.as_str().to_string(),
                                    |t| t.name.clone(),
                                );
                                resp.on_disabled_hover_text(i18n.tf(
                                    "designer.requires_tech",
                                    &[("tech", &tech_name)],
                                ));
                            }
                        }
                    });
                }
            }
            other => {
                let Some(sys_slot) = other.to_system_slot() else {
                    return;
                };
                let current_in_ord = designer
                    .systems
                    .iter()
                    .filter(|id| db.ship_system(id).is_some_and(|d| d.slot == sys_slot))
                    .nth(ord)
                    .cloned();

                for sys in db.systems.iter().filter(|s| s.slot == sys_slot) {
                    let is_unlocked = unlocked_systems.iter().any(|u| u.id == sys.id);
                    let is_current = current_in_ord.as_ref() == Some(&sys.id);
                    ui.add_enabled_ui(is_unlocked, |ui| {
                        let label = format!(
                            "{} (S:{} E:{} Cr:{}) – {}",
                            i18n.system_name(sys),
                            sys.space,
                            sys.power,
                            sys.cost,
                            i18n.system_desc(sys)
                        );
                        let resp = ui.selectable_label(is_current, label);
                        if resp.clicked() {
                            if sys_slot == ShipSystemSlot::Special {
                                // Mehrere Spezial-Slots möglich: gezielt am Ordinal ersetzen oder anhängen
                                let positions: Vec<usize> = designer
                                    .systems
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(i, id)| {
                                        db.ship_system(id)
                                            .is_some_and(|d| d.slot == sys_slot)
                                            .then_some(i)
                                    })
                                    .collect();
                                if let Some(&pos) = positions.get(ord) {
                                    designer.systems[pos] = sys.id.clone();
                                } else if !designer.systems.contains(&sys.id) {
                                    designer.systems.push(sys.id.clone());
                                }
                            } else {
                                designer.systems.retain(|id| {
                                    db.ship_system(id).is_none_or(|d| d.slot != sys_slot)
                                });
                                designer.systems.push(sys.id.clone());
                            }
                        }
                        if !is_unlocked {
                            if let Some(req) = &sys.required_tech {
                                let tech_name = db.tech(req).map_or_else(
                                    || req.as_str().to_string(),
                                    |t| t.name.clone(),
                                );
                                resp.on_disabled_hover_text(i18n.tf(
                                    "designer.requires_tech",
                                    &[("tech", &tech_name)],
                                ));
                            }
                        }
                    });
                }
            }
        }
    });
}

/// Zeichnet das Schiffsdesigner-Fenster mit grafischem Rumpf-Blueprint-Raster (M61),
/// Modul-Palette, Live-Vorschau & Refit. Enthält keine Spiellogik.
pub fn draw_ship_designer_window(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    designer: &mut ShipDesignerState,
    open: &mut bool,
) -> Option<GameCommand> {
    if !*open {
        return None;
    }

    let mut command = None;
    let layout = UiLayout::from_ctx(ctx);
    let size = layout.modal_size(820.0, 660.0);

    egui::Window::new(i18n.t("designer.window_title"))
        .id(egui::Id::new("orion_ship_designer_window"))
        .open(open)
        .default_size(size)
        .max_size(size)
        .resizable(true)
        .show(ctx, |ui| {
            let db = engine.db();
            let unlocked_hulls = engine.unlocked_hulls();

            ScrollArea::vertical().show(ui, |ui| {
                // Name des Designs + Rumpf-Auswahl
                ui.horizontal_wrapped(|ui| {
                    if let Some(tex) = sprites.ship(&designer.selected_hull, false) {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.add(egui::Image::new((tex.id(), Vec2::splat(72.0))));
                        });
                    }
                    ui.vertical(|ui| {
                        ui.label(i18n.t("designer.design_name"));
                        ui.text_edit_singleline(&mut designer.name);
                    });
                });

                ui.add_space(6.0);
                ui.label(RichText::new(i18n.t("designer.select_hull")).strong());
                ui.horizontal_wrapped(|ui| {
                    for hull in &db.hulls {
                        let is_unlocked = unlocked_hulls.iter().any(|h| h.id == hull.id);
                        let is_selected = designer.selected_hull == hull.id;
                        ui.add_enabled_ui(is_unlocked, |ui| {
                            let label = i18n.tf(
                                "designer.hull_option",
                                &[
                                    ("name", i18n.hull_name(hull)),
                                    ("hp", &hull.hit_points.to_string()),
                                    ("space", &hull.space.to_string()),
                                    ("power", &hull.power.to_string()),
                                ],
                            );
                            let resp = ui.selectable_label(is_selected, label);
                            if resp.clicked() && !is_selected {
                                designer.selected_hull = hull.id.clone();
                                let new_slots = hull.blueprint_slots();
                                let max_weapons = new_slots
                                    .iter()
                                    .filter(|s| s.kind == HullSlotKind::Weapon)
                                    .count();
                                designer.weapons.truncate(max_weapons);
                                designer.selected_slot_index = new_slots
                                    .iter()
                                    .position(|s| s.kind == HullSlotKind::Weapon)
                                    .or(Some(0));
                            }
                            if !is_unlocked {
                                if let Some(req) = &hull.required_tech {
                                    let tech_name = db.tech(req).map_or_else(
                                        || req.as_str().to_string(),
                                        |t| t.name.clone(),
                                    );
                                    resp.on_disabled_hover_text(i18n.tf(
                                        "designer.requires_tech",
                                        &[("tech", &tech_name)],
                                    ));
                                }
                            }
                        });
                    }
                });

                ui.add_space(8.0);

                // M61: Grafisches Rumpf-Blueprint-Raster + Modul-Palette
                let slots = db
                    .hull(&designer.selected_hull)
                    .map_or_else(Vec::new, moo_core::HullDef::blueprint_slots);
                if designer
                    .selected_slot_index
                    .is_none_or(|i| i >= slots.len())
                {
                    designer.selected_slot_index = slots
                        .iter()
                        .position(|s| s.kind == HullSlotKind::Weapon)
                        .or_else(|| (!slots.is_empty()).then_some(0));
                }

                draw_blueprint_canvas(
                    ui,
                    db,
                    sprites,
                    i18n,
                    designer,
                    &slots,
                    layout.is_mobile,
                );
                ui.add_space(6.0);
                draw_slot_palette(ui, engine, i18n, designer, &slots);

                ui.add_space(8.0);
                ui.separator();

                // Live-Vorschau aus moo-core
                if let Some(preview) = engine.preview_ship_design(
                    &designer.name,
                    &designer.selected_hull,
                    &designer.weapons,
                    &designer.systems,
                ) {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.label(RichText::new(i18n.t("designer.preview_heading")).strong());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(i18n.tf("designer.stat.hp", &[("val", &preview.max_hp.to_string())]));
                            ui.separator();
                            ui.label(i18n.tf("designer.stat.attack", &[("val", &preview.attack.to_string())]));
                            ui.separator();
                            ui.label(i18n.tf("designer.stat.shields", &[("val", &preview.shields.to_string())]));
                            ui.separator();
                            ui.label(i18n.tf("designer.stat.armor", &[("val", &preview.armor.to_string())]));
                            ui.separator();
                            let hit_total = (70 + preview.hit_chance_bonus).clamp(15, 98);
                            ui.label(i18n.tf("designer.stat.hit", &[("val", &hit_total.to_string())]));
                            ui.separator();
                            ui.label(i18n.tf("designer.stat.evasion", &[("val", &preview.evasion.to_string())]));
                            ui.separator();
                            ui.label(i18n.tf("designer.stat.initiative", &[("val", &preview.initiative.to_string())]));
                            ui.separator();
                            let speed_str = format!("{:.0}", preview.speed);
                            ui.label(i18n.tf("designer.stat.speed", &[("val", &speed_str)]));
                            if preview.fuel_range_bonus > 0.0 {
                                ui.separator();
                                let fuel_str = format!("{:.0}", preview.fuel_range_bonus);
                                ui.label(i18n.tf("designer.stat.fuel", &[("val", &fuel_str)]));
                            }
                            ui.separator();
                            ui.colored_label(
                                Color32::from_rgb(255, 215, 100),
                                i18n.tf("designer.stat.cost", &[("val", &preview.cost.to_string())]),
                            );
                        });

                        let space_ratio = if preview.space_max > 0 {
                            (preview.space_used as f32 / preview.space_max as f32).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let space_bar = ProgressBar::new(space_ratio)
                            .desired_height(13.0)
                            .text(i18n.tf(
                                "designer.bar.space",
                                &[
                                    ("used", &preview.space_used.to_string()),
                                    ("max", &preview.space_max.to_string()),
                                ],
                            ));
                        ui.add(if preview.space_used > preview.space_max {
                            space_bar.fill(Color32::from_rgb(210, 65, 65))
                        } else {
                            space_bar
                        });

                        let power_ratio = if preview.power_max > 0 {
                            (preview.power_used as f32 / preview.power_max as f32).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let power_bar = ProgressBar::new(power_ratio)
                            .desired_height(13.0)
                            .text(i18n.tf(
                                "designer.bar.power",
                                &[
                                    ("used", &preview.power_used.to_string()),
                                    ("max", &preview.power_max.to_string()),
                                ],
                            ));
                        ui.add(if preview.power_used > preview.power_max {
                            power_bar.fill(Color32::from_rgb(210, 65, 65))
                        } else {
                            power_bar
                        });

                        if let Some(err) = &preview.validation_error {
                            ui.colored_label(Color32::from_rgb(255, 115, 115), err);
                        }

                        ui.add_space(4.0);
                        let mini_pct = moo_core::miniaturization_discount_pct(
                            &engine.state().empire.research,
                            engine.db(),
                            None,
                        );
                        if mini_pct > 0 {
                            ui.colored_label(
                                Color32::from_rgb(130, 235, 195),
                                i18n.tf(
                                    "designer.miniaturization",
                                    &[("pct", &mini_pct.to_string())],
                                ),
                            );
                        }
                        let can_save = preview.validation_error.is_none();
                        if ui
                            .add_enabled(
                                can_save,
                                egui::Button::new(
                                    RichText::new(i18n.t("designer.save_button")).strong(),
                                ),
                            )
                            .clicked()
                        {
                            command = Some(GameCommand::SaveShipDesign {
                                name: designer.name.clone(),
                                hull_id: designer.selected_hull.clone(),
                                weapons: designer.weapons.clone(),
                                systems: designer.systems.clone(),
                            });
                        }
                    });
                }

                ui.add_space(8.0);
                ui.separator();
                ui.label(RichText::new(i18n.t("designer.saved_designs")).strong());
                for design in &engine.state().ship_designs {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(i18n.display_ship_name(&design.name)).strong());
                        ui.weak(i18n.tf(
                            "designer.saved_stats",
                            &[
                                ("hp", &design.max_hp.to_string()),
                                ("atk", &design.attack.to_string()),
                                ("cost", &design.cost.to_string()),
                            ],
                        ));
                        if design.shields > 0 || design.armor > 0 {
                            ui.weak(format!("S:{} A:{}", design.shields, design.armor));
                        }
                        if design.can_colonize {
                            ui.colored_label(
                                Color32::from_rgb(120, 225, 150),
                                i18n.t("designer.colony_tag"),
                            );
                        }
                        if !design.weapons.is_empty() {
                            let mut selected_mod = design.weapon_mod;
                            let mod_key = |m: moo_core::WeaponMod| match m {
                                moo_core::WeaponMod::Standard => "designer.weapon_mod.standard",
                                moo_core::WeaponMod::Heavy => "designer.weapon_mod.heavy",
                                moo_core::WeaponMod::RapidFire => "designer.weapon_mod.rapid_fire",
                                moo_core::WeaponMod::ShieldPiercing => {
                                    "designer.weapon_mod.shield_piercing"
                                }
                                moo_core::WeaponMod::PointDefense => {
                                    "designer.weapon_mod.point_defense"
                                }
                                moo_core::WeaponMod::ContinuousBeam => {
                                    "designer.weapon_mod.continuous"
                                }
                            };
                            egui::ComboBox::from_id_salt(("design_wmod", design.id.0))
                                .selected_text(i18n.t(mod_key(selected_mod)))
                                .width(145.0)
                                .show_ui(ui, |ui| {
                                    for m in moo_core::WeaponMod::all() {
                                        ui.selectable_value(
                                            &mut selected_mod,
                                            m,
                                            i18n.t(mod_key(m)),
                                        );
                                    }
                                });
                            if selected_mod != design.weapon_mod {
                                command = Some(GameCommand::ApplyWeaponMod {
                                    design_id: design.id,
                                    weapon_mod: selected_mod,
                                });
                            }
                        }
                    });
                }

                // Refit-Sektion (M18): Bestehende Schiffe im Orbit eigener Kolonien umrüsten
                ui.add_space(8.0);
                ui.separator();
                ui.label(RichText::new(i18n.t("designer.refit_heading")).strong());
                let player_id = engine.state().empire.id;
                let player_credits = engine.state().empire.credits;
                let mut any_refittable = false;

                for fleet in engine.state().fleets.iter().filter(|f| f.owner == player_id) {
                    let Some(orbit_sys) = fleet.orbiting_system() else {
                        continue;
                    };
                    let has_colony = engine
                        .state()
                        .colonies
                        .iter()
                        .any(|c| c.owner == player_id && c.system_id == orbit_sys);
                    if !has_colony {
                        continue;
                    }
                    any_refittable = true;
                    for ship in &fleet.ships {
                        let compatible: Vec<_> = engine
                            .state()
                            .ship_designs
                            .iter()
                            .filter(|d| {
                                d.hull_id == ship.hull_id && ship.design_id != Some(d.id)
                            })
                            .collect();
                        if compatible.is_empty() {
                            continue;
                        }
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!(
                                "{} ({}):",
                                i18n.display_ship_name(&ship.name),
                                i18n.display_fleet_name(&fleet.name)
                            ));
                            for target in compatible {
                                if let Some(cost) =
                                    engine.refit_cost_for_ship(fleet.id, ship.id, target.id)
                                {
                                    let btn_text = i18n.tf(
                                        "designer.refit_button",
                                        &[("name", &target.name), ("cost", &cost.to_string())],
                                    );
                                    if ui
                                        .add_enabled(
                                            player_credits >= cost,
                                            egui::Button::new(btn_text),
                                        )
                                        .clicked()
                                    {
                                        command = Some(GameCommand::RefitShip {
                                            fleet_id: fleet.id,
                                            ship_id: ship.id,
                                            new_design_id: target.id,
                                        });
                                    }
                                }
                            }
                        });
                    }
                }
                if !any_refittable {
                    ui.weak(i18n.t("designer.refit_empty"));
                }
            });
        });

    command
}
