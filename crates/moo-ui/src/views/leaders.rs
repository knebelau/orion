use egui::{Color32, RichText, ScrollArea, Vec2};
use moo_core::{
    CouncilPost, GameCommand, GameEngine, LeaderAssignment, LeaderRole, LeaderSpecialization,
    LeaderTrait,
};

use crate::{i18n::I18n, responsive::UiLayout};

/// Zeichnet das Anführer-Fenster (angeheuerte Leader verwalten/zuweisen & neue anheuern).
pub fn draw_leaders_window(
    ctx: &egui::Context,
    engine: &GameEngine,
    i18n: &I18n,
    open: &mut bool,
) -> Option<GameCommand> {
    if !*open {
        return None;
    }

    let mut command = None;
    let size = UiLayout::from_ctx(ctx).modal_size(580.0, 540.0);

    egui::Window::new(i18n.t("leaders.window_title"))
        .id(egui::Id::new("orion_leaders_window"))
        .open(open)
        .default_size(size)
        .max_size(size)
        .resizable(true)
        .show(ctx, |ui| {
            let state = engine.state();
            let db = engine.db();
            let player_id = state.empire.id;
            let credits = state.empire.credits;

            ScrollArea::vertical().show(ui, |ui| {
                // M69: Imperiums-Rat (Minister-Posten)
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.label(
                        RichText::new(i18n.t("leaders.council.heading"))
                            .strong()
                            .color(Color32::from_rgb(255, 215, 105)),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for post in CouncilPost::all() {
                            let holder = state
                                .hired_leaders
                                .iter()
                                .find(|l| l.assignment == LeaderAssignment::Council(post))
                                .map_or_else(
                                    || i18n.t("leaders.council.vacant").to_string(),
                                    |l| format!("{} (Lv.{})", l.name, l.level),
                                );
                            ui.small(format!("{}: {holder}", i18n.t(council_post_key(post))));
                            ui.separator();
                        }
                    });
                });
                ui.add_space(6.0);

                ui.heading(i18n.t("leaders.hired_heading"));
                if state.hired_leaders.is_empty() {
                    ui.weak(i18n.t("leaders.hired_empty"));
                } else {
                    for leader in &state.hired_leaders {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                let role_label = match leader.role {
                                    LeaderRole::ColonyGovernor => i18n.t("leaders.role.governor"),
                                    LeaderRole::FleetCommander => i18n.t("leaders.role.commander"),
                                };
                                ui.label(RichText::new(&leader.name).strong());
                                ui.colored_label(
                                    Color32::from_rgb(130, 210, 255),
                                    format!("[{role_label}]"),
                                );
                                ui.weak(i18n.tf(
                                    "leaders.level_xp",
                                    &[
                                        ("level", &leader.level.to_string()),
                                        ("xp", &leader.xp.to_string()),
                                        ("next", &leader.xp_for_next_level().to_string()),
                                        ("upkeep", &leader.upkeep.to_string()),
                                    ],
                                ));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .small_button(i18n.t("leaders.btn_dismiss"))
                                            .clicked()
                                        {
                                            command = Some(GameCommand::DismissLeader {
                                                leader_id: leader.id.clone(),
                                            });
                                        }
                                    },
                                );
                            });

                            // Zuweisungs-Auswahl je nach Rolle
                            let current_text = match leader.assignment {
                                LeaderAssignment::Unassigned => {
                                    i18n.t("leaders.unassigned").to_string()
                                }
                                LeaderAssignment::Colony(cid) => state
                                    .colonies
                                    .iter()
                                    .find(|c| c.id == cid)
                                    .and_then(|c| state.galaxy.planet(c.planet_id))
                                    .map_or_else(
                                        || format!("Colony #{}", cid.0),
                                        |p| p.name.clone(),
                                    ),
                                LeaderAssignment::Fleet(fid) => state
                                    .fleet(fid)
                                    .map_or_else(|| format!("Fleet #{}", fid.0), |f| f.name.clone()),
                                LeaderAssignment::Council(post) => {
                                    i18n.t(council_post_key(post)).to_string()
                                }
                            };

                            // M69: Trait, Spezialisierung & Dienstzeit
                            ui.horizontal_wrapped(|ui| {
                                if let Some(tr) = leader.trait_kind {
                                    ui.colored_label(
                                        Color32::from_rgb(130, 235, 195),
                                        i18n.t(leader_trait_key(tr)),
                                    );
                                }
                                if let Some(spec) = leader.specialization {
                                    ui.colored_label(
                                        Color32::from_rgb(255, 215, 105),
                                        format!("★ {}", i18n.t(leader_spec_key(spec))),
                                    );
                                }
                                ui.weak(i18n.tf(
                                    "leaders.age",
                                    &[
                                        ("age", &leader.age_turns.to_string()),
                                        ("max", &leader.max_age_turns.to_string()),
                                    ],
                                ));
                            });

                            if leader.level >= 2 && leader.specialization.is_none() {
                                ui.horizontal_wrapped(|ui| {
                                    ui.small(i18n.t("leaders.spec.choose"));
                                    for spec in LeaderSpecialization::all() {
                                        if ui
                                            .small_button(i18n.t(leader_spec_key(spec)))
                                            .clicked()
                                        {
                                            command = Some(GameCommand::ChooseLeaderSpecialization {
                                                leader_id: leader.id.clone(),
                                                specialization: spec,
                                            });
                                        }
                                    }
                                });
                            }

                            egui::ComboBox::from_id_salt(("leader_assign", &leader.id.0))
                                .selected_text(current_text)
                                .width(260.0)
                                .show_ui(ui, |ui| {
                                    if ui
                                        .selectable_label(
                                            leader.assignment == LeaderAssignment::Unassigned,
                                            i18n.t("leaders.unassigned"),
                                        )
                                        .clicked()
                                    {
                                        command = Some(GameCommand::AssignLeader {
                                            leader_id: leader.id.clone(),
                                            assignment: LeaderAssignment::Unassigned,
                                        });
                                    }

                                    match leader.role {
                                        LeaderRole::ColonyGovernor => {
                                            for col in
                                                state.colonies.iter().filter(|c| c.owner == player_id)
                                            {
                                                let pname = state
                                                    .galaxy
                                                    .planet(col.planet_id)
                                                    .map_or_else(
                                                        || format!("Colony #{}", col.id.0),
                                                        |p| p.name.clone(),
                                                    );
                                                let assign = LeaderAssignment::Colony(col.id);
                                                if ui
                                                    .selectable_label(
                                                        leader.assignment == assign,
                                                        pname,
                                                    )
                                                    .clicked()
                                                {
                                                    command = Some(GameCommand::AssignLeader {
                                                        leader_id: leader.id.clone(),
                                                        assignment: assign,
                                                    });
                                                }
                                            }
                                        }
                                        LeaderRole::FleetCommander => {
                                            for fl in
                                                state.fleets.iter().filter(|f| f.owner == player_id)
                                            {
                                                let assign = LeaderAssignment::Fleet(fl.id);
                                                if ui
                                                    .selectable_label(
                                                        leader.assignment == assign,
                                                        &fl.name,
                                                    )
                                                    .clicked()
                                                {
                                                    command = Some(GameCommand::AssignLeader {
                                                        leader_id: leader.id.clone(),
                                                        assignment: assign,
                                                    });
                                                }
                                            }
                                        }
                                    }
                                    // M69: Minister-Posten im Imperiums-Rat (für alle Anführer wählbar)
                                    ui.separator();
                                    for post in CouncilPost::all() {
                                        let assign = LeaderAssignment::Council(post);
                                        if ui
                                            .selectable_label(
                                                leader.assignment == assign,
                                                i18n.t(council_post_key(post)),
                                            )
                                            .clicked()
                                        {
                                            command = Some(GameCommand::AssignLeader {
                                                leader_id: leader.id.clone(),
                                                assignment: assign,
                                            });
                                        }
                                    }
                                });
                        });
                        ui.add_space(4.0);
                    }
                }

                ui.add_space(10.0);
                ui.separator();
                ui.heading(i18n.t("leaders.pool_heading"));

                for def in &db.leaders {
                    if state.hired_leaders.iter().any(|h| h.id == def.id) {
                        continue;
                    }
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            let role_label = match def.role {
                                LeaderRole::ColonyGovernor => i18n.t("leaders.role.governor"),
                                LeaderRole::FleetCommander => i18n.t("leaders.role.commander"),
                            };
                            ui.label(RichText::new(i18n.leader_name(def)).strong());
                            ui.weak(format!("– {} [{role_label}]", def.title));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let btn = i18n.tf(
                                        "leaders.btn_hire",
                                        &[("cost", &def.hire_cost.to_string())],
                                    );
                                    if ui
                                        .add_enabled(
                                            credits >= def.hire_cost,
                                            egui::Button::new(btn),
                                        )
                                        .clicked()
                                    {
                                        command = Some(GameCommand::HireLeader {
                                            leader_id: def.id.clone(),
                                        });
                                    }
                                },
                            );
                        });
                        ui.weak(i18n.leader_desc(def));
                    });
                    ui.add_space(4.0);
                }
            });
        });

    command
}

/// Zeichnet das Abstimmungs-Modal für den Galaktischen Rat, sobald eine Sitzung aktiv ist.
pub fn draw_council_modal(
    ctx: &egui::Context,
    engine: &GameEngine,
    i18n: &I18n,
) -> Option<GameCommand> {
    let session = engine.state().active_council.as_ref()?;
    let mut command = None;

    let size = UiLayout::from_ctx(ctx).modal_size(480.0, 380.0);
    let title = i18n.tf("council.window_title", &[("turn", &session.turn.to_string())]);

    egui::Window::new(title)
        .id(egui::Id::new("orion_council_modal"))
        .collapsible(false)
        .resizable(false)
        .default_size(size)
        .max_size(size)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.label(i18n.t("council.description"));
            ui.add_space(8.0);
            ui.label(RichText::new(i18n.t("council.votes_heading")).strong());
            for (_, name, votes) in &session.vote_weights {
                ui.label(format!("• {name}: {votes}"));
            }
            ui.add_space(10.0);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                for (cid, cname) in &session.candidates {
                    let label = i18n.tf("council.btn_vote", &[("name", cname)]);
                    if ui
                        .button(
                            RichText::new(label)
                                .strong()
                                .color(Color32::from_rgb(130, 225, 165)),
                        )
                        .clicked()
                    {
                        command = Some(GameCommand::VoteCouncil {
                            candidate: Some(*cid),
                        });
                    }
                }
                if ui.button(i18n.t("council.btn_abstain")).clicked() {
                    command = Some(GameCommand::VoteCouncil { candidate: None });
                }
            });
        });

    command
}

const fn council_post_key(post: CouncilPost) -> &'static str {
    match post {
        CouncilPost::ResearchDirector => "leaders.council.research_director",
        CouncilPost::TradeMinister => "leaders.council.trade_minister",
        CouncilPost::FleetAdmiral => "leaders.council.fleet_admiral",
    }
}

const fn leader_trait_key(tr: LeaderTrait) -> &'static str {
    match tr {
        LeaderTrait::Visionary => "leaders.trait.visionary",
        LeaderTrait::Logistician => "leaders.trait.logistician",
        LeaderTrait::MerchantPrince => "leaders.trait.merchant_prince",
        LeaderTrait::Tactician => "leaders.trait.tactician",
        LeaderTrait::Inspiring => "leaders.trait.inspiring",
    }
}

const fn leader_spec_key(spec: LeaderSpecialization) -> &'static str {
    match spec {
        LeaderSpecialization::MasterArchitect => "leaders.spec.master_architect",
        LeaderSpecialization::ChiefScientist => "leaders.spec.chief_scientist",
        LeaderSpecialization::GrandTactician => "leaders.spec.grand_tactician",
    }
}
