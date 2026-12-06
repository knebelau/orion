use egui::{Color32, RichText, Vec2};
use moo_core::{Biome, Galaxy, SystemId};

use super::starmap::star_color;

/// Zeichnet das rechte Detailpanel für das aktuell ausgewählte Sternensystem.
pub fn draw_system_panel(ui: &mut egui::Ui, galaxy: &Galaxy, selected: Option<SystemId>) {
    ui.heading("System-Details");
    ui.separator();

    let Some(system_id) = selected else {
        ui.label("Klicke ein Sternensystem auf der Karte an, um Planeten und Details zu sehen.");
        return;
    };

    let Some(system) = galaxy.system(system_id) else {
        ui.label("Ausgewähltes System nicht gefunden.");
        return;
    };

    ui.horizontal(|ui| {
        let color = star_color(system.star_type);
        let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), egui::Sense::hover());
        ui.painter()
            .circle_filled(dot_rect.center(), 6.0, color);
        ui.label(RichText::new(&system.name).strong().size(18.0));
    });

    ui.label(format!("Sternentyp: {}", system.star_type.label()));
    ui.label(format!("Koordinaten: ({:.0}, {:.0})", system.x, system.y));
    ui.label(format!("Planeten: {}", system.planets.len()));

    ui.add_space(8.0);
    ui.separator();
    ui.label(RichText::new("Orbits").strong());
    ui.add_space(4.0);

    if system.planets.is_empty() {
        ui.label(RichText::new("Keine Planeten in diesem System.").italics());
        return;
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        for planet in &system.planets {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (icon_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                    ui.painter().circle_filled(
                        icon_rect.center(),
                        7.0,
                        biome_color(planet.biome),
                    );
                    ui.label(
                        RichText::new(format!("Orbit {} – {}", planet.orbit_index, planet.name))
                            .strong(),
                    );
                });
                ui.label(format!("Biom: {}", planet.biome.label()));
                ui.label(format!("Größe: {}", planet.size.label()));
                ui.label(format!("Mineralien: {}", planet.minerals.label()));
            });
            ui.add_space(4.0);
        }
    });
}

const fn biome_color(biome: Biome) -> Color32 {
    match biome {
        Biome::Barren => Color32::from_rgb(135, 130, 125),
        Biome::Toxic => Color32::from_rgb(155, 200, 65),
        Biome::Radiated => Color32::from_rgb(200, 110, 210),
        Biome::Tundra => Color32::from_rgb(175, 215, 230),
        Biome::Desert => Color32::from_rgb(225, 185, 105),
        Biome::Arid => Color32::from_rgb(195, 145, 95),
        Biome::Swamp => Color32::from_rgb(95, 140, 95),
        Biome::Ocean => Color32::from_rgb(65, 135, 220),
        Biome::Terran => Color32::from_rgb(75, 180, 110),
        Biome::Gaia => Color32::from_rgb(70, 225, 165),
    }
}
