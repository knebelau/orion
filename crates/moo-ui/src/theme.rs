use egui::{Color32, RichText, Stroke, Visuals};

/// Zentrale Sci-Fi-Dark-Theme-Farbpalette (M22 – WCAG-tauglicher Kontrast).
pub const BG_SPACE: Color32 = Color32::from_rgb(8, 11, 20);
pub const BG_PANEL: Color32 = Color32::from_rgb(15, 23, 42);
pub const BG_CARD: Color32 = Color32::from_rgb(22, 32, 51);
pub const BG_BUTTON: Color32 = Color32::from_rgb(30, 41, 59);
pub const BG_BUTTON_HOVER: Color32 = Color32::from_rgb(43, 59, 84);
pub const BG_BUTTON_ACTIVE: Color32 = Color32::from_rgb(51, 65, 85);
pub const BG_PRIMARY_BTN: Color32 = Color32::from_rgb(16, 92, 62);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(51, 65, 85);
pub const BORDER_ACCENT: Color32 = Color32::from_rgb(56, 189, 248);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(226, 232, 240);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);
pub const ACCENT_CYAN: Color32 = Color32::from_rgb(120, 215, 255);
pub const ACCENT_GREEN: Color32 = Color32::from_rgb(110, 231, 183);
pub const ACCENT_RED: Color32 = Color32::from_rgb(248, 113, 113);

/// Wendet einmalig beim App-Start das zentrale Sci-Fi-Dark-Theme auf den `egui::Context` an
/// und verhindert, dass der Browser-Light-Mode die Farben überschreibt.
pub fn apply_dark_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);

    let mut visuals = Visuals::dark();
    visuals.override_text_color = Some(TEXT_PRIMARY);
    visuals.panel_fill = BG_PANEL;
    visuals.window_fill = BG_CARD;
    visuals.faint_bg_color = BG_CARD;
    visuals.extreme_bg_color = BG_SPACE;
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);

    // Nicht-interaktive Labels & Trennlinien
    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.weak_bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);

    // Inaktive Buttons, Checkboxen & Selectables (hell lesbar auf dunklem Grund)
    visuals.widgets.inactive.bg_fill = BG_BUTTON;
    visuals.widgets.inactive.weak_bg_fill = BG_BUTTON;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);

    // Hover-Zustand
    visuals.widgets.hovered.bg_fill = BG_BUTTON_HOVER;
    visuals.widgets.hovered.weak_bg_fill = BG_BUTTON_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, BORDER_ACCENT);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);

    // Aktiver/gedrückter Zustand
    visuals.widgets.active.bg_fill = BG_BUTTON_ACTIVE;
    visuals.widgets.active.weak_bg_fill = BG_BUTTON_ACTIVE;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, ACCENT_CYAN);
    visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);

    // Selektierte Optionen (z. B. aktive Tabs/Auswahl-Buttons)
    visuals.selection.bg_fill = Color32::from_rgb(24, 78, 122);
    visuals.selection.stroke = Stroke::new(1.2_f32, ACCENT_CYAN);

    ctx.set_visuals_of(egui::Theme::Dark, visuals.clone());
    ctx.set_visuals(visuals);
}

/// Kontrastreicher Primär-Button (satter dunkler Akzent-Hintergrund mit weißer Schrift).
pub fn primary_button(text: impl Into<String>, size: f32) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.into())
            .size(size)
            .strong()
            .color(Color32::WHITE),
    )
    .fill(BG_PRIMARY_BTN)
    .stroke(Stroke::new(1.2_f32, ACCENT_GREEN))
}

/// Sekundär-Button im einheitlichen Dark-Theme.
pub fn secondary_button(text: impl Into<String>, size: f32) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.into())
            .size(size)
            .color(TEXT_PRIMARY),
    )
    .fill(BG_BUTTON)
    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relative_luminance(c: Color32) -> f32 {
        let to_lin = |v: u8| {
            let s = f32::from(v) / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * to_lin(c.r()) + 0.7152 * to_lin(c.g()) + 0.0722 * to_lin(c.b())
    }

    fn contrast_ratio(a: Color32, b: Color32) -> f32 {
        let l1 = relative_luminance(a);
        let l2 = relative_luminance(b);
        let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn dark_theme_meets_wcag_aa_contrast_ratios() {
        assert!(
            contrast_ratio(TEXT_PRIMARY, BG_CARD) >= 7.0,
            "Primärtext auf Karte braucht hohen Kontrast"
        );
        assert!(
            contrast_ratio(TEXT_PRIMARY, BG_BUTTON) >= 7.0,
            "Primärtext auf Button braucht hohen Kontrast"
        );
        assert!(
            contrast_ratio(TEXT_MUTED, BG_CARD) >= 4.5,
            "Sekundärtext auf Karte muss WCAG AA (>= 4.5) erfüllen"
        );
        assert!(
            contrast_ratio(Color32::WHITE, BG_PRIMARY_BTN) >= 7.0,
            "Weißer Text auf Primär-Button muss WCAG AAA (>= 7.0) erfüllen"
        );
    }
}
