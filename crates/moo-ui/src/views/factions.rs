use egui::{Align2, Color32, RichText, ScrollArea};
use moo_core::{
    DiplomaticStance, Empire, GameCommand, GameEngine, SpyMission, TechId, DEFAULT_SYSTEM_COUNT,
    PEACE_TREATY_COST, SPY_RECRUIT_COST, TRADE_AGREEMENT_CREDITS_BONUS,
};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas};

/// Zeichnet das Diplomatie- & Fraktionen-Fenster (Verträge, Geschenke, Tech-Tausch, Porträts).
pub fn draw_factions_window(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    open: &mut bool,
) -> Option<GameCommand> {
    if !*open {
        return None;
    }

    let state = engine.state();
    let total_techs = engine.db().techs.len();
    let mut command = None;
    let size = UiLayout::from_ctx(ctx).modal_size(520.0, 460.0);

    egui::Window::new(i18n.t("diplomacy.window_title"))
        .id(egui::Id::new("orion_factions_window"))
        .open(open)
        .default_size(size)
        .max_size(size)
        .resizable(true)
        .show(ctx, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                draw_player_card(ui, engine, sprites, i18n, &state.empire, total_techs);
                ui.add_space(6.0);

                // M42: Galaktische Krise Status-Banner
                if state.crisis.spawned {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if state.crisis.defeated {
                            ui.colored_label(
                                Color32::from_rgb(110, 235, 145),
                                RichText::new(i18n.t("crisis.banner_defeated")).strong(),
                            );
                        } else {
                            let origin_name = state
                                .crisis
                                .origin_system
                                .and_then(|sid| state.galaxy.system(sid))
                                .map_or_else(|| "?".to_string(), |s| s.name.clone());
                            ui.colored_label(
                                Color32::from_rgb(255, 100, 100),
                                RichText::new(i18n.tf(
                                    "crisis.banner_active",
                                    &[("system", &origin_name)],
                                ))
                                .strong(),
                            );
                        }
                    });
                    ui.add_space(6.0);
                }

                // Spionage-Übersicht (M20)
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(i18n.t("espionage.heading")).strong());
                        ui.separator();
                        ui.label(i18n.tf(
                            "espionage.counter_spies",
                            &[("count", &state.espionage.counter_spies.to_string())],
                        ));
                        let btn = i18n.tf(
                            "espionage.btn_recruit",
                            &[("cost", &SPY_RECRUIT_COST.to_string())],
                        );
                        if ui
                            .add_enabled(
                                state.empire.credits >= SPY_RECRUIT_COST,
                                egui::Button::new(btn),
                            )
                            .clicked()
                        {
                            command = Some(GameCommand::RecruitSpy);
                        }
                    });
                });
                ui.add_space(8.0);

                for ai in &state.ai_empires {
                    if let Some(cmd) =
                        draw_ai_diplomacy_card(ui, engine, sprites, i18n, ai, total_techs)
                    {
                        command = Some(cmd);
                    }
                    ui.add_space(8.0);
                }
            });
        });

    command
}

fn draw_player_card(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    empire: &Empire,
    total_techs: usize,
) {
    let state = engine.state();
    let colonies: Vec<_> = state
        .colonies
        .iter()
        .filter(|c| c.owner == empire.id)
        .collect();
    let population: u32 = colonies.iter().map(|c| c.population).sum();
    let fleets_count = state
        .fleets
        .iter()
        .filter(|f| f.owner == empire.id)
        .count();

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let rid = empire
                .race_id
                .as_ref()
                .map_or("terrans", |r| r.as_str());
            if let Some(tex) = sprites.race_portrait(rid) {
                ui.add(egui::Image::new((tex.id(), egui::Vec2::splat(48.0))));
            }
            ui.colored_label(
                Color32::from_rgb(100, 225, 165),
                RichText::new(&empire.name).strong(),
            );
            ui.weak(i18n.t("diplomacy.tag_player"));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(i18n.tf("diplomacy.colonies", &[("val", &colonies.len().to_string())]));
            ui.separator();
            ui.label(i18n.tf("diplomacy.population", &[("val", &population.to_string())]));
            ui.separator();
            ui.label(i18n.tf("diplomacy.fleets", &[("val", &fleets_count.to_string())]));
            ui.separator();
            ui.label(i18n.tf(
                "diplomacy.techs",
                &[
                    ("done", &empire.research.unlocked_techs.len().to_string()),
                    ("total", &total_techs.to_string()),
                ],
            ));
        });
    });
}

fn draw_ai_diplomacy_card(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    ai: &Empire,
    total_techs: usize,
) -> Option<GameCommand> {
    let state = engine.state();
    let db = engine.db();
    let mut command = None;

    let colonies: Vec<_> = state.colonies.iter().filter(|c| c.owner == ai.id).collect();
    let population: u32 = colonies.iter().map(|c| c.population).sum();
    let fleets_count = state.fleets.iter().filter(|f| f.owner == ai.id).count();
    let relation = state.relation(ai.id);
    let stance = relation.map_or(DiplomaticStance::Neutral, |r| r.stance);
    let trust = relation.map_or(0, |r| r.trust);

    let stance_color = match stance {
        DiplomaticStance::Neutral => Color32::from_rgb(200, 205, 220),
        DiplomaticStance::NonAggressionPact => Color32::from_rgb(120, 210, 255),
        DiplomaticStance::TradeAgreement => Color32::from_rgb(120, 235, 155),
        DiplomaticStance::DefensePact => Color32::from_rgb(110, 225, 255),
        DiplomaticStance::Alliance => Color32::from_rgb(255, 220, 95),
        DiplomaticStance::War => Color32::from_rgb(255, 110, 110),
    };

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let rid = ai.race_id.as_ref().map_or("aetherians", |r| r.as_str());
            if let Some(tex) = sprites.race_portrait(rid) {
                ui.add(egui::Image::new((tex.id(), egui::Vec2::splat(48.0))));
            }
            let pers = moo_core::AiPersonality::for_empire(ai.id, ai.race_id.as_ref());
            let pers_key = format!("ai.personality.{}", pers.key());
            ui.vertical(|ui| {
                ui.colored_label(
                    Color32::from_rgb(245, 200, 120),
                    RichText::new(i18n.t(&pers_key)).small(),
                );
            });
            ui.colored_label(
                Color32::from_rgb(255, 165, 110),
                RichText::new(&ai.name).strong(),
            );
            ui.weak(i18n.t("diplomacy.tag_ai"));
            ui.separator();
            ui.colored_label(stance_color, RichText::new(i18n.stance(stance)).strong());
            ui.separator();
            let trust_str = format!("{trust:+}");
            ui.label(i18n.tf("diplomacy.trust", &[("val", &trust_str)]));
        });

        ui.horizontal_wrapped(|ui| {
            ui.label(i18n.tf("diplomacy.colonies", &[("val", &colonies.len().to_string())]));
            ui.separator();
            ui.label(i18n.tf("diplomacy.population", &[("val", &population.to_string())]));
            ui.separator();
            ui.label(i18n.tf("diplomacy.fleets", &[("val", &fleets_count.to_string())]));
            ui.separator();
            ui.label(i18n.tf(
                "diplomacy.techs",
                &[
                    ("done", &ai.research.unlocked_techs.len().to_string()),
                    ("total", &total_techs.to_string()),
                ],
            ));
        });

        ui.add_space(6.0);
        ui.label(RichText::new(i18n.t("diplomacy.treaties_heading")).small().strong());
        ui.horizontal_wrapped(|ui| {
            if ui.button(i18n.t("diplomacy.btn.gift")).clicked() {
                command = Some(GameCommand::SendGift {
                    target_empire: ai.id,
                    credits: 25,
                });
            }

            if stance == DiplomaticStance::War {
                if ui
                    .button(i18n.tf(
                        "diplomacy.btn.peace",
                        &[("cost", &PEACE_TREATY_COST.to_string())],
                    ))
                    .clicked()
                {
                    command = Some(GameCommand::ProposeTreaty {
                        target_empire: ai.id,
                        stance: DiplomaticStance::Neutral,
                    });
                }
            } else {
                if stance != DiplomaticStance::NonAggressionPact
                    && stance != DiplomaticStance::TradeAgreement
                    && ui.button(i18n.t("diplomacy.btn.nap")).clicked()
                {
                    command = Some(GameCommand::ProposeTreaty {
                        target_empire: ai.id,
                        stance: DiplomaticStance::NonAggressionPact,
                    });
                }

                if stance != DiplomaticStance::TradeAgreement
                    && stance != DiplomaticStance::DefensePact
                    && stance != DiplomaticStance::Alliance
                    && ui
                        .button(i18n.tf(
                            "diplomacy.btn.trade",
                            &[("bonus", &TRADE_AGREEMENT_CREDITS_BONUS.to_string())],
                        ))
                        .clicked()
                {
                    command = Some(GameCommand::ProposeTreaty {
                        target_empire: ai.id,
                        stance: DiplomaticStance::TradeAgreement,
                    });
                }

                if stance != DiplomaticStance::DefensePact
                    && stance != DiplomaticStance::Alliance
                    && ui.button(i18n.t("diplomacy.btn.defense_pact")).clicked()
                {
                    command = Some(GameCommand::ProposeTreaty {
                        target_empire: ai.id,
                        stance: DiplomaticStance::DefensePact,
                    });
                }

                if stance != DiplomaticStance::Alliance
                    && ui.button(i18n.t("diplomacy.btn.alliance")).clicked()
                {
                    command = Some(GameCommand::ProposeTreaty {
                        target_empire: ai.id,
                        stance: DiplomaticStance::Alliance,
                    });
                }

                if stance != DiplomaticStance::Neutral
                    && ui.button(i18n.t("diplomacy.btn.cancel_treaty")).clicked()
                {
                    command = Some(GameCommand::ProposeTreaty {
                        target_empire: ai.id,
                        stance: DiplomaticStance::Neutral,
                    });
                }

                if ui
                    .button(
                        RichText::new(i18n.t("diplomacy.btn.declare_war"))
                            .color(Color32::from_rgb(255, 130, 130)),
                    )
                    .clicked()
                {
                    command = Some(GameCommand::ProposeTreaty {
                        target_empire: ai.id,
                        stance: DiplomaticStance::War,
                    });
                }
            }
        });

        // Tech-Tausch-Bereich
        let offerable: Vec<&TechId> = state
            .empire
            .research
            .unlocked_techs
            .iter()
            .filter(|t| !ai.research.is_unlocked(t))
            .collect();
        let requestable: Vec<&TechId> = ai
            .research
            .unlocked_techs
            .iter()
            .filter(|t| !state.empire.research.is_unlocked(t))
            .collect();

        ui.add_space(6.0);
        ui.label(RichText::new(i18n.t("diplomacy.tech_trade_heading")).small().strong());
        if stance == DiplomaticStance::War {
            ui.weak(i18n.t("diplomacy.tech_trade_war"));
        } else if offerable.is_empty() || requestable.is_empty() {
            ui.weak(i18n.t("diplomacy.tech_trade_none"));
        } else {
            for &offer_id in &offerable {
                let offer_name = db
                    .tech(offer_id)
                    .map_or_else(|| offer_id.as_str().to_string(), |t| t.name.clone());
                for &req_id in &requestable {
                    let req_name = db
                        .tech(req_id)
                        .map_or_else(|| req_id.as_str().to_string(), |t| t.name.clone());
                    ui.horizontal(|ui| {
                        ui.small(i18n.tf(
                            "diplomacy.tech_trade_row",
                            &[("offer", &offer_name), ("receive", &req_name)],
                        ));
                        if ui.small_button(i18n.t("diplomacy.btn.trade_tech")).clicked() {
                            command = Some(GameCommand::TradeTech {
                                target_empire: ai.id,
                                offer_tech: offer_id.clone(),
                                request_tech: req_id.clone(),
                            });
                        }
                    });
                }
            }
        }

        // Spionage-Zuweisung für diese Fraktion (M20)
        ui.add_space(6.0);
        let (assigned_count, current_mission) = state
            .espionage
            .assigned
            .get(&ai.id)
            .copied()
            .unwrap_or((0, SpyMission::CounterEspionage));
        ui.horizontal_wrapped(|ui| {
            ui.small(i18n.tf(
                "espionage.assigned_count",
                &[("count", &assigned_count.to_string())],
            ));
            let can_deploy = state.espionage.counter_spies > 0 || assigned_count > 0;
            if ui
                .add_enabled(
                    can_deploy,
                    egui::Button::new(i18n.t("espionage.btn_steal_tech")).small(),
                )
                .clicked()
            {
                command = Some(GameCommand::AssignSpy {
                    target_empire: ai.id,
                    mission: SpyMission::StealTech,
                });
            }
            if ui
                .add_enabled(
                    can_deploy,
                    egui::Button::new(i18n.t("espionage.btn_sabotage")).small(),
                )
                .clicked()
            {
                command = Some(GameCommand::AssignSpy {
                    target_empire: ai.id,
                    mission: SpyMission::Sabotage,
                });
            }
            if assigned_count > 0 {
                ui.weak(format!("[{current_mission:?}]"));
                if ui
                    .small_button(i18n.t("espionage.btn_recall"))
                    .clicked()
                {
                    command = Some(GameCommand::RecallSpy {
                        target_empire: ai.id,
                    });
                }
            }
        });
    });

    command
}

/// Zeichnet den Sieg-/Niederlage-Bildschirm, sobald `state.game_result` gesetzt ist.
pub fn draw_game_over_modal(
    ctx: &egui::Context,
    engine: &GameEngine,
    i18n: &I18n,
) -> Option<GameCommand> {
    let result = engine.state().game_result.as_ref()?;
    let is_victory = result.winner == engine.state().empire.id;
    let mut command = None;

    let title = if is_victory {
        i18n.t("gameover.victory_title")
    } else {
        i18n.t("gameover.defeat_title")
    };
    let color = if is_victory {
        Color32::from_rgb(110, 235, 145)
    } else {
        Color32::from_rgb(255, 110, 110)
    };
    let kind_text = i18n.victory_kind(result.kind);

    let modal_w = UiLayout::from_ctx(ctx).card_width(540.0);

    egui::Window::new(title)
        .id(egui::Id::new("orion_game_over_modal"))
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .default_width(modal_w)
        .max_width(modal_w)
        .show(ctx, |ui| {
            ui.colored_label(
                color,
                RichText::new(format!("{} — {kind_text}", result.winner_name))
                    .strong()
                    .size(18.0),
            );
            ui.add_space(6.0);
            if is_victory {
                ui.label(i18n.tf(
                    "gameover.victory_body",
                    &[("turn", &result.turn.to_string())],
                ));
            } else {
                ui.label(i18n.tf(
                    "gameover.defeat_body",
                    &[
                        ("winner", &result.winner_name),
                        ("turn", &result.turn.to_string()),
                    ],
                ));
            }
            if !engine.state().history.is_empty() {
                ui.add_space(8.0);
                ui.separator();
                ui.label(RichText::new(i18n.t("gameover.history_heading")).strong());
                crate::views::empire_screens::draw_history_chart(
                    ui,
                    engine,
                    i18n,
                    crate::views::empire_screens::HistoryMetric::Population,
                    150.0,
                );
            }
            ui.add_space(12.0);
            if is_victory
                && ui
                    .add_sized(
                        [ui.available_width(), 30.0],
                        egui::Button::new(i18n.t("gameover.continue")),
                    )
                    .clicked()
            {
                command = Some(GameCommand::ContinueAfterVictory);
            }
            ui.add_space(4.0);
            if ui
                .add_sized(
                    [ui.available_width(), 32.0],
                    egui::Button::new(RichText::new(i18n.t("gameover.new_game")).strong()),
                )
                .clicked()
            {
                command = Some(GameCommand::NewGame {
                    seed: engine.state().seed.wrapping_add(1),
                    system_count: DEFAULT_SYSTEM_COUNT,
                });
            }
        });

    command
}
