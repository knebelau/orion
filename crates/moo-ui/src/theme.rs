use egui::{Color32, Id, LayerId, Order, Pos2, RichText, Stroke, Visuals};

/// Mindest- und Maximalwerte der UI-Skalierung (M140).
pub const MIN_UI_SCALE: f32 = 0.80;
pub const MAX_UI_SCALE: f32 = 1.50;

/// Persistierte Anzeige- & Barrierefreiheits-Einstellungen (M140).
#[derive(Debug, Clone, PartialEq)]
pub struct DisplaySettings {
    /// Optionaler Retro-CRT-/Scanline-Filter über den Ansichten (Default: Aus).
    pub crt_filter: bool,
    /// UI-Skalierung in `[0.80, 1.50]` (Default: `1.0`).
    pub ui_scale: f32,
    /// Farbenblind-Modus mit eindeutigen Symbolen und Blau/Orange-Kontrastpalette (Default: Aus).
    pub colorblind_mode: bool,
    /// Subtile Animationen in der System-Ansicht (Default: An).
    pub system_animations: bool,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            crt_filter: false,
            ui_scale: 1.0,
            colorblind_mode: false,
            system_animations: true,
        }
    }
}

impl DisplaySettings {
    /// Begrenzt `ui_scale` sicher auf `[0.80, 1.50]`.
    pub fn clamp_scale(&mut self) {
        self.ui_scale = self.ui_scale.clamp(MIN_UI_SCALE, MAX_UI_SCALE);
    }

    /// Farbe für positive Bilanzen / eigene Einheiten (Blau im Farbenblind-Modus, sonst Grün).
    #[must_use]
    pub const fn positive_color(&self) -> Color32 {
        if self.colorblind_mode {
            Color32::from_rgb(72, 195, 255)
        } else {
            ACCENT_GREEN
        }
    }

    /// Farbe für negative Bilanzen / feindliche Einheiten (Orange im Farbenblind-Modus, sonst Rot).
    #[must_use]
    pub const fn negative_color(&self) -> Color32 {
        if self.colorblind_mode {
            Color32::from_rgb(255, 158, 68)
        } else {
            ACCENT_RED
        }
    }

    /// Eindeutiges Symbol-Präfix für positive/neutrale/negative Werte im Farbenblind-Modus.
    #[must_use]
    pub const fn delta_badge(&self, value: i32) -> &'static str {
        if !self.colorblind_mode {
            return "";
        }
        if value > 0 {
            "[+] "
        } else if value < 0 {
            "[-] "
        } else {
            "[=] "
        }
    }

    /// Lädt gespeicherte Anzeige-Einstellungen aus `eframe::Storage`.
    #[must_use]
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        let mut s = Self::default();
        let Some(store) = storage else {
            return s;
        };
        if let Some(v) = store.get_string("orion_crt_filter") {
            s.crt_filter = v == "1" || v == "true";
        }
        if let Some(v) = store.get_string("orion_ui_scale") {
            if let Ok(parsed) = v.parse::<f32>() {
                s.ui_scale = parsed;
                s.clamp_scale();
            }
        }
        if let Some(v) = store.get_string("orion_colorblind_mode") {
            s.colorblind_mode = v == "1" || v == "true";
        }
        if let Some(v) = store.get_string("orion_system_animations") {
            s.system_animations = v != "0" && v != "false";
        }
        s
    }

    /// Speichert Anzeige-Einstellungen in `eframe::Storage`.
    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        storage.set_string(
            "orion_crt_filter",
            if self.crt_filter { "1" } else { "0" }.to_string(),
        );
        storage.set_string("orion_ui_scale", format!("{:.2}", self.ui_scale));
        storage.set_string(
            "orion_colorblind_mode",
            if self.colorblind_mode { "1" } else { "0" }.to_string(),
        );
        storage.set_string(
            "orion_system_animations",
            if self.system_animations { "1" } else { "0" }.to_string(),
        );
    }
}

/// Zeichnet ein sehr dezentes, nicht-blockierendes Retro-CRT-Scanline-Overlay (M140).
pub fn draw_crt_scanline_overlay(ctx: &egui::Context) {
    let rect = ctx.screen_rect();
    if rect.width() < 10.0 || rect.height() < 10.0 {
        return;
    }
    let painter = ctx.layer_painter(LayerId::new(
        Order::Foreground,
        Id::new("orion_crt_scanlines"),
    ));
    let line_col = Color32::from_rgba_unmultiplied(0, 0, 0, 18);
    let step = 3.0_f32;
    let mut y = rect.top();
    while y < rect.bottom() {
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            Stroke::new(1.0_f32, line_col),
        );
        y += step;
    }
    // Dezente CRT-Randvignette
    painter.rect_stroke(
        rect.shrink(1.0),
        0.0,
        Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(8, 18, 32, 48)),
        egui::StrokeKind::Inside,
    );
}

/// Mischt zwei Farben linear (z. B. für Rundenwechsel-Highlight-Fade, M140).
#[must_use]
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let blend = |x: u8, y: u8| -> u8 {
        (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round().clamp(0.0, 255.0) as u8
    };
    Color32::from_rgba_unmultiplied(
        blend(a.r(), b.r()),
        blend(a.g(), b.g()),
        blend(a.b(), b.b()),
        blend(a.a(), b.a()),
    )
}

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

    #[test]
    fn m140_display_settings_defaults_clamp_and_colorblind_badges() {
        let mut s = DisplaySettings::default();
        assert!(!s.crt_filter);
        assert!(!s.colorblind_mode);
        assert!(s.system_animations);
        assert!((s.ui_scale - 1.0).abs() < f32::EPSILON);
        assert_eq!(s.delta_badge(5), "");

        s.ui_scale = 2.5;
        s.clamp_scale();
        assert!((s.ui_scale - MAX_UI_SCALE).abs() < f32::EPSILON);

        s.ui_scale = 0.2;
        s.clamp_scale();
        assert!((s.ui_scale - MIN_UI_SCALE).abs() < f32::EPSILON);

        s.colorblind_mode = true;
        assert_eq!(s.delta_badge(10), "[+] ");
        assert_eq!(s.delta_badge(0), "[=] ");
        assert_eq!(s.delta_badge(-3), "[-] ");
        assert_ne!(s.positive_color(), ACCENT_GREEN);
        assert_ne!(s.negative_color(), ACCENT_RED);
    }
}
