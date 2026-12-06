use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use moo_core::{Galaxy, GameState, StarType, SystemId};

const MIN_ZOOM: f32 = 0.25;
const MAX_ZOOM: f32 = 3.5;
const CLICK_RADIUS_PX: f32 = 20.0;

/// Kamera-Zustand für die 2D-Sternenkarte (reiner UI-State).
#[derive(Debug, Clone)]
pub struct StarmapCamera {
    /// Welt-Mittelpunkt, der in der Mitte des Viewports angezeigt wird.
    pub center: Pos2,
    /// Zoom-Faktor (Pixel pro Galaxie-Einheit).
    pub zoom: f32,
    /// Ob die Kamera bereits initial auf die Galaxie eingepasst wurde.
    initialized: bool,
}

impl Default for StarmapCamera {
    fn default() -> Self {
        Self {
            center: Pos2::ZERO,
            zoom: 1.0,
            initialized: false,
        }
    }
}

impl StarmapCamera {
    /// Markiert die Kamera zum erneuten automatischen Einpassen auf die Galaxie.
    pub fn reset(&mut self) {
        self.initialized = false;
    }

    fn fit_to_galaxy(&mut self, galaxy: &Galaxy, rect: Rect) {
        self.center = Pos2::new(galaxy.width * 0.5, galaxy.height * 0.5);
        let pad = 40.0;
        let avail_w = (rect.width() - pad * 2.0).max(100.0);
        let avail_h = (rect.height() - pad * 2.0).max(100.0);
        let zoom_x = avail_w / galaxy.width.max(1.0);
        let zoom_y = avail_h / galaxy.height.max(1.0);
        self.zoom = zoom_x.min(zoom_y).clamp(MIN_ZOOM, MAX_ZOOM);
        self.initialized = true;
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

/// Zeichnet die interaktive 2D-Sternenkarte mit Zoom, Pan und System-Selektion.
pub fn draw_starmap(
    ui: &mut egui::Ui,
    state: &GameState,
    camera: &mut StarmapCamera,
    selected: &mut Option<SystemId>,
) {
    let galaxy = &state.galaxy;
    let available = ui.available_size();
    let (rect, response) = ui.allocate_exact_size(available, Sense::click_and_drag());

    if !camera.initialized && rect.width() > 10.0 && rect.height() > 10.0 {
        camera.fit_to_galaxy(galaxy, rect);
    }

    // Pan per Maus-Drag.
    if response.dragged() {
        let delta = response.drag_delta();
        camera.center -= delta / camera.zoom;
    }

    // Zoom per Mausrad (zentriert auf Mauszeiger).
    if response.hovered() {
        let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll_y.abs() > 0.01 {
            let pointer_pos = ui
                .input(|i| i.pointer.hover_pos())
                .unwrap_or_else(|| rect.center());
            let world_before = camera.screen_to_world(pointer_pos, rect);
            let factor = (1.0 + scroll_y * 0.0015).clamp(0.5, 2.0);
            camera.zoom = (camera.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
            let world_after = camera.screen_to_world(pointer_pos, rect);
            camera.center += world_before - world_after;
        }
    }

    // Klick-Selektion auf das nächstgelegene Sternensystem.
    if response.clicked() {
        if let Some(click_pos) = response.interact_pointer_pos() {
            let mut closest: Option<(SystemId, f32)> = None;
            for system in &galaxy.systems {
                let screen_pos = camera.world_to_screen(Pos2::new(system.x, system.y), rect);
                let dist = screen_pos.distance(click_pos);
                if dist <= CLICK_RADIUS_PX {
                    let is_closer = closest.is_none_or(|(_, best)| dist < best);
                    if is_closer {
                        closest = Some((system.id, dist));
                    }
                }
            }
            *selected = closest.map(|(id, _)| id);
        }
    }

    let painter = ui.painter_at(rect);

    // Weltraum-Hintergrund.
    painter.rect_filled(rect, 0.0, Color32::from_rgb(8, 11, 20));

    // Dezentes Koordinatengitter innerhalb der Galaxie-Grenzen.
    draw_galaxy_grid(&painter, galaxy, camera, rect);

    // Sternensysteme zeichnen.
    let hovered_pos = response.hover_pos();
    for system in &galaxy.systems {
        let pos = camera.world_to_screen(Pos2::new(system.x, system.y), rect);
        if !rect.expand(48.0).contains(pos) {
            continue;
        }

        let base_color = star_color(system.star_type);
        let core_radius = (5.5 * camera.zoom.sqrt()).clamp(3.5, 9.0);
        let is_selected = *selected == Some(system.id);
        let is_hovered = hovered_pos.is_some_and(|p| p.distance(pos) <= CLICK_RADIUS_PX);

        // Äußerer Schein.
        let glow_color = Color32::from_rgba_unmultiplied(
            base_color.r(),
            base_color.g(),
            base_color.b(),
            45,
        );
        painter.circle_filled(pos, core_radius * 2.1, glow_color);

        // Sternkern.
        painter.circle_filled(pos, core_radius, base_color);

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
            painter.circle_stroke(
                pos,
                core_radius + 5.5,
                Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(200, 220, 255, 160)),
            );
        }

        // Systemname.
        let label_pos = pos + Vec2::new(0.0, core_radius + 11.0);
        let label_color = if is_selected {
            Color32::from_rgb(180, 240, 255)
        } else {
            Color32::from_rgb(185, 195, 215)
        };
        painter.text(
            label_pos,
            Align2::CENTER_TOP,
            &system.name,
            FontId::proportional(12.0),
            label_color,
        );
    }

    // Dezenter Bedienhinweis unten links.
    painter.text(
        Pos2::new(rect.left() + 10.0, rect.bottom() - 10.0),
        Align2::LEFT_BOTTOM,
        format!(
            "Ziehen: Verschieben  |  Mausrad: Zoom ({:.0}%)  |  Klick: System wählen",
            camera.zoom * 100.0
        ),
        FontId::proportional(11.0),
        Color32::from_rgba_unmultiplied(160, 175, 200, 170),
    );
}

fn draw_galaxy_grid(
    painter: &egui::Painter,
    galaxy: &Galaxy,
    camera: &StarmapCamera,
    rect: Rect,
) {
    let top_left = camera.world_to_screen(Pos2::new(0.0, 0.0), rect);
    let bottom_right = camera.world_to_screen(Pos2::new(galaxy.width, galaxy.height), rect);
    let galaxy_rect = Rect::from_two_pos(top_left, bottom_right);

    let grid_stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(40, 55, 85, 55));
    let step = 150.0_f32;

    let mut x = step;
    while x < galaxy.width {
        let p0 = camera.world_to_screen(Pos2::new(x, 0.0), rect);
        let p1 = camera.world_to_screen(Pos2::new(x, galaxy.height), rect);
        painter.line_segment([p0, p1], grid_stroke);
        x += step;
    }

    let mut y = step;
    while y < galaxy.height {
        let p0 = camera.world_to_screen(Pos2::new(0.0, y), rect);
        let p1 = camera.world_to_screen(Pos2::new(galaxy.width, y), rect);
        painter.line_segment([p0, p1], grid_stroke);
        y += step;
    }

    painter.rect_stroke(
        galaxy_rect,
        4.0,
        Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(70, 95, 140, 120)),
        egui::StrokeKind::Outside,
    );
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
