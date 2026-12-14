use egui::{Align2, Color32, RichText};

use crate::{i18n::I18n, responsive::UiLayout};

fn draw_shortcut_row(ui: &mut egui::Ui, keys: &str, desc: &str) {
    ui.horizontal(|ui| {
        egui::Frame::NONE
            .fill(Color32::from_rgb(24, 34, 56))
            .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(72, 115, 168)))
            .corner_radius(4.0)
            .inner_margin(egui::Margin::symmetric(6, 2))
            .show(ui, |ui| {
                ui.set_min_width(105.0);
                ui.label(
                    RichText::new(keys)
                        .monospace()
                        .small()
                        .strong()
                        .color(Color32::from_rgb(135, 225, 255)),
                );
            });
        ui.add_space(6.0);
        ui.label(RichText::new(desc).small());
    });
}

/// Kompaktes Shortcut-Hilfe-Overlay (`?`-Button oder `F1`) (M137).
pub fn draw_shortcuts_help_modal(ctx: &egui::Context, i18n: &I18n, open: &mut bool) {
    if !*open {
        return;
    }
    let layout = UiLayout::from_ctx(ctx);
    let size = layout.modal_size(520.0, 440.0);

    egui::Window::new(i18n.t("shortcuts.title"))
        .id(egui::Id::new("orion_shortcuts_help_modal"))
        .open(open)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .fixed_size(size)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(
                    RichText::new(i18n.t("shortcuts.section.general"))
                        .strong()
                        .color(Color32::from_rgb(135, 220, 255)),
                );
                ui.add_space(3.0);
                draw_shortcut_row(ui, "Enter / Space", i18n.t("shortcuts.enter_space"));
                draw_shortcut_row(ui, "Shift + Enter", i18n.t("shortcuts.shift_enter"));
                draw_shortcut_row(ui, "Tab", i18n.t("shortcuts.tab"));
                draw_shortcut_row(ui, "Esc", i18n.t("shortcuts.esc"));
                draw_shortcut_row(ui, "1 - 5", i18n.t("shortcuts.num_1_5"));
                draw_shortcut_row(ui, "Alt + 1 - 5", i18n.t("shortcuts.alt_1_5"));
                draw_shortcut_row(ui, "F1", i18n.t("shortcuts.f1"));

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                ui.label(
                    RichText::new(i18n.t("shortcuts.section.map"))
                        .strong()
                        .color(Color32::from_rgb(135, 220, 255)),
                );
                ui.add_space(3.0);
                draw_shortcut_row(ui, "WASD / Arrows", i18n.t("shortcuts.wasd"));
                draw_shortcut_row(ui, "+ / -", i18n.t("shortcuts.zoom"));
                draw_shortcut_row(ui, "H / Home", i18n.t("shortcuts.home"));

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                ui.label(
                    RichText::new(i18n.t("shortcuts.section.mouse"))
                        .strong()
                        .color(Color32::from_rgb(135, 220, 255)),
                );
                ui.add_space(3.0);
                draw_shortcut_row(ui, "2x Left Click", i18n.t("shortcuts.double_click"));
                draw_shortcut_row(ui, "Right Click", i18n.t("shortcuts.right_click"));
            });
        });
}
