use egui::{Color32, RichText, ScrollArea};
use moo_core::{GameCommand, GameEngine, MAX_GOOD_STORAGE};

use crate::{i18n::I18n, responsive::UiLayout, theme};

/// Zeichnet das Handels-, Lager- & Produktionsketten-Fenster (M28).
pub fn draw_market_window(
    ctx: &egui::Context,
    engine: &GameEngine,
    i18n: &I18n,
    open: &mut bool,
) -> Option<GameCommand> {
    if !*open {
        return None;
    }

    let mut command = None;
    let size = UiLayout::from_ctx(ctx).modal_size(600.0, 520.0);

    egui::Window::new(i18n.t("market.window_title"))
        .id(egui::Id::new("orion_market_window"))
        .open(open)
        .default_size(size)
        .max_size(size)
        .resizable(true)
        .show(ctx, |ui| {
            let state = engine.state();
            let db = engine.db();
            let credits = state.empire.credits;

            // Wanderhändler-Banner, falls aktiv
            if let Some(trader) = &state.market.wandering_trader {
                let good_name = db
                    .good(&trader.featured_good)
                    .map_or_else(|| trader.featured_good.as_str().to_string(), |g| g.name.clone());
                egui::Frame::group(ui.style())
                    .fill(Color32::from_rgb(35, 30, 58))
                    .show(ui, |ui| {
                        ui.colored_label(
                            Color32::from_rgb(255, 220, 100),
                            RichText::new(i18n.tf(
                                "market.trader_banner",
                                &[
                                    ("name", &trader.name),
                                    ("good", &good_name),
                                    ("discount", &trader.discount_pct.to_string()),
                                    ("turns", &trader.turns_remaining.to_string()),
                                ],
                            ))
                            .strong(),
                        );
                    });
                ui.add_space(6.0);
            }

            ScrollArea::vertical().show(ui, |ui| {
                for good in &db.goods {
                    let stock = state.market.stock(&good.id);
                    let buy_p = state.market.buy_price(good);
                    let sell_p = state.market.sell_price(good);

                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&good.name).strong().color(theme::TEXT_PRIMARY));
                            if good.is_raw {
                                ui.weak(i18n.t("market.tag_raw"));
                            } else {
                                ui.colored_label(theme::ACCENT_CYAN, i18n.t("market.tag_processed"));
                            }
                            ui.separator();
                            ui.label(format!("{stock} / {MAX_GOOD_STORAGE}"));

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add_enabled(
                                        stock >= 5,
                                        egui::Button::new(format!("-5 (+{} Cr)", sell_p * 5)).small(),
                                    )
                                    .clicked()
                                {
                                    command = Some(GameCommand::TradeGood {
                                        good_id: good.id.clone(),
                                        amount: 5,
                                        is_buy: false,
                                    });
                                }
                                if ui
                                    .add_enabled(
                                        stock >= 1,
                                        egui::Button::new(format!("-1 (+{sell_p} Cr)")).small(),
                                    )
                                    .clicked()
                                {
                                    command = Some(GameCommand::TradeGood {
                                        good_id: good.id.clone(),
                                        amount: 1,
                                        is_buy: false,
                                    });
                                }
                                if ui
                                    .add_enabled(
                                        credits >= buy_p * 5 && stock + 5 <= MAX_GOOD_STORAGE,
                                        egui::Button::new(format!("+5 (-{} Cr)", buy_p * 5)).small(),
                                    )
                                    .clicked()
                                {
                                    command = Some(GameCommand::TradeGood {
                                        good_id: good.id.clone(),
                                        amount: 5,
                                        is_buy: true,
                                    });
                                }
                                if ui
                                    .add_enabled(
                                        credits >= buy_p && stock < MAX_GOOD_STORAGE,
                                        egui::Button::new(format!("+1 (-{buy_p} Cr)")).small(),
                                    )
                                    .clicked()
                                {
                                    command = Some(GameCommand::TradeGood {
                                        good_id: good.id.clone(),
                                        amount: 1,
                                        is_buy: true,
                                    });
                                }
                            });
                        });

                        if !good.inputs.is_empty() {
                            let recipe: Vec<String> = good
                                .inputs
                                .iter()
                                .map(|(id, qty)| {
                                    let n = db
                                        .good(id)
                                        .map_or_else(|| id.as_str().to_string(), |g| g.name.clone());
                                    format!("{qty}× {n}")
                                })
                                .collect();
                            let b_name = good
                                .producer_building
                                .as_ref()
                                .and_then(|bid| db.building(bid))
                                .map_or_else(|| "—".to_string(), |b| i18n.building_name(b).to_string());
                            ui.small(i18n.tf(
                                "market.chain_info",
                                &[
                                    ("inputs", &recipe.join(" + ")),
                                    ("output", &good.name),
                                    ("building", &b_name),
                                ],
                            ));
                        }
                    });
                    ui.add_space(4.0);
                }
            });
        });

    command
}
