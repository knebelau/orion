//! Vektor-gezeichnete Imperiums-Wappen (M94).
//!
//! Die Wappen werden als Geometrie gezeichnet statt als Unicode-Glyphen,
//! damit sie unabhängig von der eingebetteten Schriftart immer sichtbar sind.

use egui::{Color32, Painter, Pos2, Rect, Stroke, StrokeKind, TextureHandle, Vec2};
use moo_core::EmblemIcon;

use crate::theme;

/// Zeichnet ein Wappen-Symbol — bevorzugt als getintes Pixelart-PNG,
/// sonst vektorbasiert (Fallback ohne Texturen).
pub fn draw_emblem(
    painter: &Painter,
    texture: Option<&TextureHandle>,
    icon: EmblemIcon,
    center: Pos2,
    size: f32,
    color: Color32,
) {
    if let Some(tex) = texture {
        painter.image(
            tex.id(),
            Rect::from_center_size(center, Vec2::splat(size)),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            color,
        );
    } else {
        draw_emblem_icon(painter, icon, center, size * 0.42, color);
    }
}

/// Zeichnet ein Wappen-Symbol vektorbasiert um `center`.
///
/// `radius` ist die maximale Ausdehnung des Symbols (z. B. Sternspitze).
pub fn draw_emblem_icon(painter: &Painter, icon: EmblemIcon, center: Pos2, radius: f32, color: Color32) {
    match icon {
        EmblemIcon::Star => draw_star(painter, center, radius, color),
        EmblemIcon::Shield => draw_shield(painter, center, radius, color),
        EmblemIcon::Nova => draw_nova(painter, center, radius, color),
        EmblemIcon::Crown => draw_crown(painter, center, radius, color),
        EmblemIcon::Wings => draw_wings(painter, center, radius, color),
        EmblemIcon::Gear => draw_gear(painter, center, radius, color),
    }
}

/// Rendert einen anklickbaren Wappen-Button und gibt `true` zurück, wenn geklickt wurde.
pub fn emblem_icon_button(
    ui: &mut egui::Ui,
    texture: Option<&TextureHandle>,
    icon: EmblemIcon,
    selected: bool,
    icon_color: Color32,
) -> bool {
    let size = Vec2::splat(30.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let painter = ui.painter();

    let fill = if selected {
        Color32::from_rgb(24, 78, 122)
    } else if response.hovered() {
        theme::BG_BUTTON_HOVER
    } else {
        theme::BG_BUTTON
    };
    painter.rect_filled(rect, 6.0, fill);

    let border = if selected { theme::ACCENT_CYAN } else { theme::BORDER_SUBTLE };
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(if selected { 1.5_f32 } else { 1.0_f32 }, border),
        StrokeKind::Inside,
    );

    draw_emblem(painter, texture, icon, rect.center(), 22.0, icon_color);
    response.clicked()
}

/// Füllt ein konvexes Dreieck (alle Wappen-Formen nutzen nur konvexe Teile).
fn fill_triangle(painter: &Painter, a: Pos2, b: Pos2, c: Pos2, color: Color32) {
    painter.add(egui::Shape::convex_polygon(
        vec![a, b, c],
        color,
        egui::Stroke::NONE,
    ));
}

/// Fünfzackiger Stern: Fünf Strahlen-Dreiecke plus Mittelkreis.
fn draw_star(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    for i in 0..5 {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * (2.0 * std::f32::consts::PI / 5.0);
        let dir = Vec2::new(angle.cos(), angle.sin());
        let perp = Vec2::new(-dir.y, dir.x);
        let tip = center + dir * r;
        let base_center = center + dir * (r * 0.34);
        let half_base = r * 0.30;
        fill_triangle(
            painter,
            tip,
            base_center + perp * half_base,
            base_center - perp * half_base,
            color,
        );
    }
    painter.circle_filled(center, r * 0.34, color);
}

/// Schild: konvexes Pentagon.
fn draw_shield(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    let pts = vec![
        center + Vec2::new(-0.72 * r, -0.78 * r),
        center + Vec2::new(0.72 * r, -0.78 * r),
        center + Vec2::new(0.72 * r, 0.05 * r),
        center + Vec2::new(0.0, 0.88 * r),
        center + Vec2::new(-0.72 * r, 0.05 * r),
    ];
    painter.add(egui::Shape::convex_polygon(
        pts,
        color,
        egui::Stroke::NONE,
    ));
    // Innere Kontur als Kontrast-Ring
    let inner = vec![
        center + Vec2::new(-0.42 * r, -0.46 * r),
        center + Vec2::new(0.42 * r, -0.46 * r),
        center + Vec2::new(0.42 * r, 0.02 * r),
        center + Vec2::new(0.0, 0.52 * r),
        center + Vec2::new(-0.42 * r, 0.02 * r),
    ];
    painter.add(egui::Shape::closed_line(
        inner,
        Stroke::new(1.4_f32, theme::BG_CARD),
    ));
}

/// Nova: vierzackiger Funken (N/O/S/W) plus Mittelpunkt.
fn draw_nova(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    for i in 0..4 {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::FRAC_PI_2;
        let dir = Vec2::new(angle.cos(), angle.sin());
        let perp = Vec2::new(-dir.y, dir.x);
        let tip = center + dir * r;
        let base_center = center + dir * (r * 0.22);
        let half_base = r * 0.16;
        fill_triangle(
            painter,
            tip,
            base_center + perp * half_base,
            base_center - perp * half_base,
            color,
        );
    }
    painter.circle_filled(center, r * 0.20, color);
}

/// Krone: Basisband plus drei Spitzen.
fn draw_crown(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    // Basisband
    let band = egui::Rect::from_center_size(
        center + Vec2::new(0.0, 0.55 * r),
        Vec2::new(1.55 * r, 0.28 * r),
    );
    painter.rect_filled(band, 0.06 * r, color);
    // Drei Spitzen (Dreiecke) mit Basis am Band
    let base_y = center.y + 0.42 * r;
    let half_base = 0.26 * r;
    for dx in [-0.55 * r, 0.0, 0.55 * r] {
        let cx = center.x + dx;
        let tip_y = if dx == 0.0 { center.y - 0.85 * r } else { center.y - 0.55 * r };
        fill_triangle(
            painter,
            Pos2::new(cx, tip_y),
            Pos2::new(cx - half_base, base_y),
            Pos2::new(cx + half_base, base_y),
            color,
        );
    }
}

/// Flügel: zwei spiegelbildliche Klingen plus Mittellippe.
fn draw_wings(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    let half_w = 0.95 * r;
    let inner_x = 0.18 * r;
    let inner_y = 0.30 * r;
    let outer_top_y = -0.72 * r;
    let outer_bottom_y = -0.08 * r;
    // Rechte Flügel (Konvex)
    painter.add(egui::Shape::convex_polygon(
        vec![
            center + Vec2::new(inner_x, -0.32 * r),
            center + Vec2::new(half_w, outer_top_y),
            center + Vec2::new(half_w * 0.86, outer_bottom_y),
            center + Vec2::new(inner_x * 1.15, inner_y),
        ],
        color,
        egui::Stroke::NONE,
    ));
    // Linker Flügel (gespiegelt)
    painter.add(egui::Shape::convex_polygon(
        vec![
            center + Vec2::new(-inner_x, -0.32 * r),
            center + Vec2::new(-half_w, outer_top_y),
            center + Vec2::new(-half_w * 0.86, outer_bottom_y),
            center + Vec2::new(-inner_x * 1.15, inner_y),
        ],
        color,
        egui::Stroke::NONE,
    ));
    // Mittelpunkt (Raute)
    painter.add(egui::Shape::convex_polygon(
        vec![
            center + Vec2::new(0.0, -0.42 * r),
            center + Vec2::new(0.24 * r, 0.0),
            center + Vec2::new(0.0, 0.42 * r),
            center + Vec2::new(-0.24 * r, 0.0),
        ],
        color,
        egui::Stroke::NONE,
    ));
}

/// Zahnrad: 8 Zähne, Ring und Nabe.
fn draw_gear(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    let tooth_stroke = Stroke::new(0.20 * r, color);
    for i in 0..8 {
        let angle = i as f32 * (std::f32::consts::PI / 4.0);
        let dir = Vec2::new(angle.cos(), angle.sin());
        painter.line_segment(
            [
                center + dir * (0.60 * r),
                center + dir * (0.95 * r),
            ],
            tooth_stroke,
        );
    }
    painter.circle_stroke(center, 0.52 * r, Stroke::new(0.26 * r, color));
    painter.circle_filled(center, 0.20 * r, color);
}
