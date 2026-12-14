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

            // M66: Kompakte Imperiums-Lagerübersicht & Auto-Kontor-Status
            let total_stored: u32 = db.goods.iter().map(|g| state.market.stock(&g.id)).sum();
            let total_capacity: u32 = (db.goods.len() as u32) * MAX_GOOD_STORAGE;
            let active_rules = state.market.auto_trade_rules.len();
            ui.small(i18n.tf(
                "market.kontor.summary",
                &[
                    ("stored", &total_stored.to_string()),
                    ("capacity", &total_capacity.to_string()),
                    ("rules", &active_rules.to_string()),
                ],
            ));
            ui.add_space(4.0);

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
                // M117: Visuelle 3-Stufen-Produktionsketten-Übersicht (Input -> Fabrik -> Output)
                egui::CollapsingHeader::new(
                    RichText::new(i18n.t("market.chains_heading"))
                        .strong()
                        .color(theme::ACCENT_CYAN),
                )
                .default_open(false)
                .show(ui, |ui| {
                    for good in db.goods.iter().filter(|g| !g.is_raw) {
                        let inputs_txt: Vec<String> = good
                            .inputs
                            .iter()
                            .map(|(in_id, qty)| {
                                let name = db
                                    .good(in_id)
                                    .map_or(in_id.as_str(), |g| g.name.as_str());
                                format!("{qty}× {name}")
                            })
                            .collect();
                        let bld_name = good
                            .producer_building
                            .as_ref()
                            .and_then(|bid| db.building(bid))
                            .map_or("—", |b| i18n.building_name(b));
                        let out_stock = state.market.stock(&good.id);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(inputs_txt.join(" + "));
                            ui.weak("->");
                            ui.colored_label(
                                Color32::from_rgb(245, 210, 105),
                                format!("[{bld_name}]"),
                            );
                            ui.weak("->");
                            ui.label(
                                RichText::new(format!("{} ({out_stock})", good.name)).strong(),
                            );
                        });
                    }
                });
                ui.add_space(6.0);

                for good in &db.goods {
                    let stock = state.market.stock(&good.id);
                    let buy_p = state.market.buy_price(good);
                    let sell_p = state.market.sell_price(good);

                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&good.name).strong().color(theme::TEXT_PRIMARY));
                            if good.is_raw {
                                ui.weak(i18n.t("market.tag_raw"));
                            } else if good.inputs.iter().any(|(in_id, _)| {
                                db.good(in_id).is_some_and(|g| !g.is_raw)
                            }) {
                                ui.colored_label(
                                    Color32::from_rgb(255, 200, 95),
                                    i18n.t("market.tag_hightech"),
                                );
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

                        // M66: Automatisches Waren-Kontor (Kauf-/Verkaufs-Schwellenwerte)
                        let rule = state
                            .market
                            .auto_trade_rules
                            .get(&good.id)
                            .copied()
                            .unwrap_or_default();
                        let mut new_buy = rule.buy_below;
                        let mut new_sell = rule.sell_above;
                        let off_label = i18n.t("market.kontor.off");
                        ui.horizontal_wrapped(|ui| {
                            ui.weak(i18n.t("market.kontor.buy_below"));
                            let buy_text = new_buy.map_or_else(|| off_label.to_string(), |v| v.to_string());
                            egui::ComboBox::from_id_salt(("kontor_buy", good.id.as_str()))
                                .selected_text(buy_text)
                                .width(58.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut new_buy, None, off_label);
                                    for v in [5_u32, 10, 20, 40, 80] {
                                        if new_sell.is_none_or(|s| v <= s) {
                                            ui.selectable_value(&mut new_buy, Some(v), v.to_string());
                                        }
                                    }
                                });
                            ui.add_space(6.0);
                            ui.weak(i18n.t("market.kontor.sell_above"));
                            let sell_text =
                                new_sell.map_or_else(|| off_label.to_string(), |v| v.to_string());
                            egui::ComboBox::from_id_salt(("kontor_sell", good.id.as_str()))
                                .selected_text(sell_text)
                                .width(58.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut new_sell, None, off_label);
                                    for v in [10_u32, 20, 40, 80, 120] {
                                        if new_buy.is_none_or(|b| b <= v) {
                                            ui.selectable_value(&mut new_sell, Some(v), v.to_string());
                                        }
                                    }
                                });
                        });
                        if new_buy != rule.buy_below || new_sell != rule.sell_above {
                            command = Some(GameCommand::SetAutoTradeRule {
                                good_id: good.id.clone(),
                                buy_below: new_buy,
                                sell_above: new_sell,
                            });
                        }
                    });
                    ui.add_space(4.0);
                }

                // M63: Interstellare Handelsrouten & Frachter-Konvois
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(4.0);
                let total_fr = state.empire.freighters;
                let used_fr = state.market.assigned_route_freighters();
                let free_fr = total_fr.saturating_sub(used_fr);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(i18n.t("market.routes.heading"))
                            .strong()
                            .color(theme::ACCENT_CYAN),
                    );
                    ui.separator();
                    ui.weak(i18n.tf(
                        "market.routes.freighters",
                        &[
                            ("free", &free_fr.to_string()),
                            ("total", &total_fr.to_string()),
                        ],
                    ));
                });
                ui.add_space(4.0);

                let own_colonies: Vec<(moo_core::ColonyId, String)> = state
                    .colonies
                    .iter()
                    .filter(|c| c.owner == state.empire.id)
                    .map(|c| {
                        let name = state
                            .galaxy
                            .planet(c.planet_id)
                            .map_or_else(|| format!("#{}", c.id.0), |p| p.name.clone());
                        (c.id, name)
                    })
                    .collect();

                let combat_fleets: Vec<(moo_core::FleetId, String)> = state
                    .fleets
                    .iter()
                    .filter(|f| {
                        f.owner == state.empire.id && moo_core::fleet_has_combat_ship(state, f.id)
                    })
                    .map(|f| (f.id, format!("#{} ({}x)", f.id.0, f.ships.len())))
                    .collect();

                if state.market.trade_routes.is_empty() {
                    ui.weak(i18n.t("market.routes.empty"));
                } else {
                    for route in &state.market.trade_routes {
                        let from_name = own_colonies
                            .iter()
                            .find(|(id, _)| *id == route.from_colony)
                            .map_or_else(|| format!("#{}", route.from_colony.0), |(_, n)| n.clone());
                        let to_name = own_colonies
                            .iter()
                            .find(|(id, _)| *id == route.to_colony)
                            .map_or_else(|| format!("#{}", route.to_colony.0), |(_, n)| n.clone());
                        let good_name = db
                            .good(&route.good_id)
                            .map_or_else(|| route.good_id.as_str().to_string(), |g| g.name.clone());
                        let cr_gain = (route.freighters_assigned as i32)
                            * moo_core::TRADE_ROUTE_CREDITS_PER_FREIGHTER;
                        let escort_label = route.escort_fleet.map_or_else(
                            || i18n.t("market.routes.no_escort").to_string(),
                            |fid| {
                                combat_fleets
                                    .iter()
                                    .find(|(id, _)| *id == fid)
                                    .map_or_else(|| format!("#{}", fid.0), |(_, n)| n.clone())
                            },
                        );
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.colored_label(
                                    Color32::from_rgb(255, 215, 95),
                                    RichText::new(format!("{from_name} -> {to_name}")).strong(),
                                );
                                ui.label(format!(
                                    "· {} (+{}/R., +{} Cr/R.)",
                                    good_name, route.freighters_assigned, cr_gain
                                ));
                                if route.escort_fleet.is_some() {
                                    ui.colored_label(
                                        Color32::from_rgb(110, 235, 175),
                                        i18n.t("market.routes.escorted"),
                                    );
                                } else {
                                    ui.colored_label(
                                        Color32::from_rgb(245, 175, 85),
                                        i18n.t("market.routes.unescorted"),
                                    );
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .small_button(i18n.t("market.routes.cancel"))
                                            .clicked()
                                        {
                                            command = Some(GameCommand::CancelTradeRoute {
                                                route_id: route.id,
                                            });
                                        }
                                        let mut chosen_escort = route.escort_fleet;
                                        egui::ComboBox::from_id_salt(("route_escort", route.id.0))
                                            .selected_text(escort_label)
                                            .width(105.0)
                                            .show_ui(ui, |ui| {
                                                ui.selectable_value(
                                                    &mut chosen_escort,
                                                    None,
                                                    i18n.t("market.routes.no_escort"),
                                                );
                                                for (fid, label) in &combat_fleets {
                                                    ui.selectable_value(
                                                        &mut chosen_escort,
                                                        Some(*fid),
                                                        label,
                                                    );
                                                }
                                            });
                                        if chosen_escort != route.escort_fleet {
                                            command = Some(GameCommand::AssignTradeEscort {
                                                route_id: route.id,
                                                fleet_id: chosen_escort,
                                            });
                                        }
                                    },
                                );
                            });
                        });
                    }
                }

                ui.add_space(6.0);
                if own_colonies.len() < 2 {
                    ui.weak(i18n.t("market.routes.need_two_colonies"));
                } else if !db.goods.is_empty() {
                    let draft_key = egui::Id::new("market_trade_route_draft");
                    let mut draft: (usize, usize, usize, u32) = ui
                        .ctx()
                        .data(|d| d.get_temp(draft_key))
                        .unwrap_or((0, 1, 0, 1));
                    draft.0 = draft.0.min(own_colonies.len() - 1);
                    draft.1 = draft.1.min(own_colonies.len() - 1);
                    if draft.0 == draft.1 {
                        draft.1 = (draft.0 + 1) % own_colonies.len();
                    }
                    draft.2 = draft.2.min(db.goods.len() - 1);
                    draft.3 = draft.3.clamp(1, free_fr.clamp(1, 3));

                    ui.horizontal_wrapped(|ui| {
                        egui::ComboBox::from_id_salt("route_from_col")
                            .selected_text(&own_colonies[draft.0].1)
                            .width(110.0)
                            .show_ui(ui, |ui| {
                                for (i, (_, n)) in own_colonies.iter().enumerate() {
                                    ui.selectable_value(&mut draft.0, i, n);
                                }
                            });
                        ui.label("->");
                        egui::ComboBox::from_id_salt("route_to_col")
                            .selected_text(&own_colonies[draft.1].1)
                            .width(110.0)
                            .show_ui(ui, |ui| {
                                for (i, (_, n)) in own_colonies.iter().enumerate() {
                                    ui.selectable_value(&mut draft.1, i, n);
                                }
                            });
                        egui::ComboBox::from_id_salt("route_good")
                            .selected_text(&db.goods[draft.2].name)
                            .width(110.0)
                            .show_ui(ui, |ui| {
                                for (i, g) in db.goods.iter().enumerate() {
                                    ui.selectable_value(&mut draft.2, i, &g.name);
                                }
                            });
                        if ui
                            .add_enabled(
                                free_fr >= draft.3 && draft.0 != draft.1,
                                theme::primary_button(i18n.t("market.routes.create"), 12.5),
                            )
                            .clicked()
                        {
                            command = Some(GameCommand::CreateTradeRoute {
                                from_colony: own_colonies[draft.0].0,
                                to_colony: own_colonies[draft.1].0,
                                good_id: db.goods[draft.2].id.clone(),
                                freighters: draft.3,
                            });
                        }
                    });
                    ui.ctx().data_mut(|d| d.insert_temp(draft_key, draft));
                }

                // M65: KI-Lieferverträge
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(4.0);
                ui.label(
                    RichText::new(i18n.t("market.contracts.heading"))
                        .strong()
                        .color(Color32::from_rgb(255, 215, 95)),
                );
                ui.add_space(4.0);
                if state.market.contracts.is_empty() {
                    ui.weak(i18n.t("market.contracts.empty"));
                } else {
                    for contract in &state.market.contracts {
                        let good_name = db
                            .good(&contract.good_id)
                            .map_or_else(|| contract.good_id.as_str().to_string(), |g| g.name.clone());
                        let stock = state.market.stock(&contract.good_id);
                        let can_deliver = stock >= contract.quantity;
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(i18n.tf(
                                    "market.contracts.row",
                                    &[
                                        ("issuer", &contract.issuer_name),
                                        ("qty", &contract.quantity.to_string()),
                                        ("good", &good_name),
                                        ("credits", &contract.reward_credits.to_string()),
                                        ("trust", &contract.reward_trust.to_string()),
                                        ("turns", &contract.turns_remaining.to_string()),
                                    ],
                                ));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add_enabled(
                                                can_deliver,
                                                theme::primary_button(
                                                    i18n.t("market.contracts.deliver"),
                                                    12.0,
                                                ),
                                            )
                                            .clicked()
                                        {
                                            command = Some(GameCommand::FulfillDeliveryContract {
                                                contract_id: contract.id,
                                            });
                                        }
                                    },
                                );
                            });
                        });
                    }
                }
            });
        });

    command
}
