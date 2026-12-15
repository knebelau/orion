use egui::{Align2, Color32, RichText};

use crate::{
    i18n::I18n,
    responsive::UiLayout,
    theme::{DisplaySettings, MAX_UI_SCALE, MIN_UI_SCALE},
};

/// Zeichnet das Anzeige- & Barrierefreiheits-Einstellungsfenster (M140).
pub fn draw_settings_modal(
    ctx: &egui::Context,
    i18n: &I18n,
    settings: &mut DisplaySettings,
    open: &mut bool,
) {
    if !*open {
        return;
    }
    let layout = UiLayout::from_ctx(ctx);
    let size = layout.modal_size(460.0, 360.0);

    egui::Window::new(i18n.t("settings.title"))
        .id(egui::Id::new("orion_display_settings_modal"))
        .open(open)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .fixed_size(size)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(i18n.t("settings.section.display"))
                    .strong()
                    .color(Color32::from_rgb(135, 220, 255)),
            );
            ui.add_space(6.0);

            // UI-Skalierung (80% - 150%)
            ui.horizontal(|ui| {
                ui.label(i18n.t("settings.ui_scale"));
                let pct = (settings.ui_scale * 100.0).round() as i32;
                ui.strong(format!("{pct}%"));
                if (settings.ui_scale - 1.0).abs() > 0.01
                    && ui.small_button(i18n.t("settings.ui_scale_reset")).clicked()
                {
                    settings.ui_scale = 1.0;
                }
            });
            ui.add(
                egui::Slider::new(&mut settings.ui_scale, MIN_UI_SCALE..=MAX_UI_SCALE)
                    .step_by(0.05)
                    .show_value(false),
            );
            settings.clamp_scale();
            ui.weak(i18n.t("settings.ui_scale_hint"));

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            // System-Animationen
            ui.checkbox(
                &mut settings.system_animations,
                i18n.t("settings.system_animations"),
            );
            ui.weak(i18n.t("settings.system_animations_hint"));

            ui.add_space(6.0);

            // Retro-CRT-/Scanline-Filter
            ui.checkbox(&mut settings.crt_filter, i18n.t("settings.crt_filter"));
            ui.weak(i18n.t("settings.crt_filter_hint"));

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            // Barrierefreiheit / Farbenblind-Modus
            ui.label(
                RichText::new(i18n.t("settings.section.accessibility"))
                    .strong()
                    .color(Color32::from_rgb(135, 220, 255)),
            );
            ui.add_space(4.0);
            ui.checkbox(
                &mut settings.colorblind_mode,
                i18n.t("settings.colorblind_mode"),
            );
            ui.weak(i18n.t("settings.colorblind_mode_hint"));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(
                    settings.positive_color(),
                    format!("{}+12", settings.delta_badge(12)),
                );
                ui.colored_label(
                    Color32::from_rgb(250, 204, 21),
                    format!("{}0", settings.delta_badge(0)),
                );
                ui.colored_label(
                    settings.negative_color(),
                    format!("{}-5", settings.delta_badge(-5)),
                );
            });
        });
}
