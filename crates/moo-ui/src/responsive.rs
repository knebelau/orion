use egui::{FontFamily, FontId, TextStyle, Vec2};

/// Viewport-Breite (in logischen Pixeln), unterhalb der das Mobile-Layout aktiviert wird.
pub const MOBILE_BREAKPOINT_PX: f32 = 700.0;

/// Touch-freundliche Mindest-Button-Höhe im Mobile-Modus (Apple/Material Richtlinie: 40–44 px).
pub const TOUCH_MIN_BUTTON_HEIGHT: f32 = 42.0;

/// Responsive Layout-Informationen für den aktuellen Frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiLayout {
    pub is_mobile: bool,
    pub screen_size: Vec2,
}

impl UiLayout {
    /// Ermittelt das Layout anhand der aktuellen `egui`-Viewport-Größe.
    #[must_use]
    pub fn from_ctx(ctx: &egui::Context) -> Self {
        let screen_size = ctx.screen_rect().size();
        Self::from_size(screen_size)
    }

    /// Erzeugt ein `UiLayout` aus einer gegebenen Viewport-Größe (testbar ohne `egui::Context`).
    #[must_use]
    pub fn from_size(screen_size: Vec2) -> Self {
        Self {
            is_mobile: screen_size.x < MOBILE_BREAKPOINT_PX,
            screen_size,
        }
    }

    /// Wendet Touch-freundliche Button-Größen und skalierte Schriftgrößen im Mobile-Modus an
    /// (und stellt auf Desktop kompakte Standardwerte wieder her).
    pub fn apply_style(&self, ctx: &egui::Context) {
        ctx.style_mut(|style| {
            if self.is_mobile {
                style.spacing.interact_size = Vec2::new(42.0, TOUCH_MIN_BUTTON_HEIGHT);
                style.spacing.button_padding = Vec2::new(12.0, 9.0);
                style.spacing.item_spacing = Vec2::new(8.0, 8.0);
                style.text_styles.insert(
                    TextStyle::Body,
                    FontId::new(15.0, FontFamily::Proportional),
                );
                style.text_styles.insert(
                    TextStyle::Button,
                    FontId::new(15.0, FontFamily::Proportional),
                );
                style.text_styles.insert(
                    TextStyle::Small,
                    FontId::new(13.0, FontFamily::Proportional),
                );
                style.text_styles.insert(
                    TextStyle::Heading,
                    FontId::new(20.0, FontFamily::Proportional),
                );
            } else {
                style.spacing.interact_size = Vec2::new(40.0, 20.0);
                style.spacing.button_padding = Vec2::new(6.0, 3.0);
                style.spacing.item_spacing = Vec2::new(6.0, 4.0);
                style.text_styles.insert(
                    TextStyle::Body,
                    FontId::new(13.5, FontFamily::Proportional),
                );
                style.text_styles.insert(
                    TextStyle::Button,
                    FontId::new(13.5, FontFamily::Proportional),
                );
                style.text_styles.insert(
                    TextStyle::Small,
                    FontId::new(11.5, FontFamily::Proportional),
                );
                style.text_styles.insert(
                    TextStyle::Heading,
                    FontId::new(18.0, FontFamily::Proportional),
                );
            }
        });
    }

    /// Berechnet eine sichere Modal-/Fenstergröße, die niemals über den Viewport hinausragt.
    #[must_use]
    pub fn modal_size(&self, desktop_w: f32, desktop_h: f32) -> Vec2 {
        let pad_x = if self.is_mobile { 12.0 } else { 48.0 };
        let pad_y = if self.is_mobile { 24.0 } else { 72.0 };
        let max_w = (self.screen_size.x - pad_x).max(260.0);
        let max_h = (self.screen_size.y - pad_y).max(260.0);
        Vec2::new(desktop_w.min(max_w), desktop_h.min(max_h))
    }

    /// Berechnet eine sichere maximale Breite für schwebende Fenster/Karten.
    #[must_use]
    pub fn card_width(&self, desired_w: f32) -> f32 {
        let margin = if self.is_mobile { 24.0 } else { 48.0 };
        (self.screen_size.x - margin).clamp(240.0, desired_w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoint_detects_mobile_and_desktop() {
        let iphone = UiLayout::from_size(Vec2::new(375.0, 667.0));
        assert!(iphone.is_mobile);

        let tablet_portrait = UiLayout::from_size(Vec2::new(699.0, 1024.0));
        assert!(tablet_portrait.is_mobile);

        let tablet_landscape = UiLayout::from_size(Vec2::new(700.0, 500.0));
        assert!(!tablet_landscape.is_mobile);

        let desktop = UiLayout::from_size(Vec2::new(1280.0, 720.0));
        assert!(!desktop.is_mobile);
    }

    #[test]
    fn modal_size_clamps_within_iphone_viewport() {
        let iphone = UiLayout::from_size(Vec2::new(375.0, 667.0));
        let size = iphone.modal_size(960.0, 680.0);
        assert!(size.x <= 375.0);
        assert!(size.y <= 667.0);
        assert!(size.x >= 350.0);
    }
}
