use std::collections::BTreeMap;

use moo_core::{
    generate_ai_commands, Difficulty, GalaxySize, GameCommand, GameConfig, GameEngine,
    VictoryKind,
};
use serde::{Deserialize, Serialize};

/// Konfigurations-Parameter für einen Headless-Simulationslauf (M113).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimConfig {
    pub games: usize,
    pub max_turns: u32,
    pub seed_start: u64,
    pub galaxy_size: GalaxySize,
    pub ai_count: usize,
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            games: 20,
            max_turns: 40,
            seed_start: 1,
            galaxy_size: GalaxySize::Small,
            ai_count: 1,
        }
    }
}

/// Einzel-Ergebnis einer deterministisch simulierten Partie (M113).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SingleGameSummary {
    pub seed: u64,
    pub final_turn: u32,
    pub player_colonies: usize,
    pub player_techs: usize,
    pub player_credits: i32,
    pub player_score: u32,
    pub bankrupt_turns: u32,
    pub victory_kind: Option<String>,
    pub winner_name: Option<String>,
    pub unlocked_tech_ids: Vec<String>,
}

/// Aggregierter Telemetrie- & Balance-Report über N simulierte Partien (M113).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BalanceReport {
    pub games_simulated: usize,
    pub avg_turns: f64,
    pub avg_player_colonies: f64,
    pub avg_player_techs: f64,
    pub avg_player_score: f64,
    pub bankruptcy_rate_pct: f64,
    pub victory_counts: BTreeMap<String, usize>,
    #[serde(default)]
    pub winner_factions: BTreeMap<String, usize>,
    pub dead_content_techs: Vec<String>,
}

fn clear_turn_blockers(engine: &mut GameEngine) {
    for _ in 0..32 {
        let mut progressed = false;
        if engine.state().active_tactical_combat.is_some()
            && engine.execute(GameCommand::TacticalAutoResolve).is_ok()
        {
            progressed = true;
        }
        if let Some(council) = engine.state().active_council.clone() {
            let player_id = engine.state().empire.id;
            let candidate = council
                .candidates
                .iter()
                .find(|(id, _)| *id == player_id)
                .map(|(id, _)| *id);
            if engine.execute(GameCommand::VoteCouncil { candidate }).is_ok()
                || engine
                    .execute(GameCommand::VoteCouncil { candidate: None })
                    .is_ok()
            {
                progressed = true;
            }
        }
        if let Some(ev) = engine.state().pending_events.first().cloned() {
            let mut resolved = false;
            for choice_index in 0..4 {
                if engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index,
                    })
                    .is_ok()
                {
                    resolved = true;
                    break;
                }
            }
            if resolved {
                progressed = true;
            }
        }
        if !progressed {
            break;
        }
    }
}

/// Simuliert eine einzelne deterministische KI-vs-KI-Partie bis `max_turns` oder Spielende (M113).
pub fn simulate_single_game(
    seed: u64,
    max_turns: u32,
    galaxy_size: GalaxySize,
    ai_count: usize,
) -> Result<SingleGameSummary, String> {
    let cfg = GameConfig {
        galaxy_size,
        ai_count,
        difficulty: Difficulty::Normal,
        seed: Some(seed),
        ..GameConfig::default()
    };
    let mut engine = GameEngine::from_config(&cfg).map_err(|e| e.to_string())?;
    let mut bankrupt_turns = 0_u32;

    for _ in 0..max_turns {
        if engine.state().game_result.is_some() {
            break;
        }
        clear_turn_blockers(&mut engine);
        // Spieler-Imperium durch KI-Kommandos steuern
        let player_id = engine.state().empire.id;
        let cmds = generate_ai_commands(engine.state(), engine.db(), player_id);
        for cmd in cmds {
            let _ = engine.execute(cmd);
        }
        clear_turn_blockers(&mut engine);
        if engine.state().empire.credits < 0 {
            bankrupt_turns += 1;
        }
        if engine.execute(GameCommand::EndTurn).is_err() {
            break;
        }
    }

    let st = engine.state();
    let player_id = st.empire.id;
    let player_colonies = st.colonies.iter().filter(|c| c.owner == player_id).count();
    let unlocked_tech_ids: Vec<String> = st
        .empire
        .research
        .unlocked_techs
        .iter()
        .map(|t| t.as_str().to_string())
        .collect();
    let victory_kind = st.game_result.as_ref().map(|r| match r.kind {
        VictoryKind::Conquest => "Conquest".to_string(),
        VictoryKind::Technology => "Technology".to_string(),
        VictoryKind::Diplomatic => "Diplomatic".to_string(),
        VictoryKind::Score => "Score".to_string(),
    });
    let winner_name = st.game_result.as_ref().map(|r| r.winner_name.clone());

    Ok(SingleGameSummary {
        seed,
        final_turn: st.turn,
        player_colonies,
        player_techs: unlocked_tech_ids.len(),
        player_credits: st.empire.credits,
        player_score: st.empire_score(player_id),
        bankrupt_turns,
        victory_kind,
        winner_name,
        unlocked_tech_ids,
    })
}

/// Führt einen parallelen Batch aus `cfg.games` Partien über mehrere CPU-Kerne aus (M113).
pub fn run_batch_simulation(cfg: &SimConfig) -> Result<BalanceReport, String> {
    let seeds: Vec<u64> = (0..cfg.games as u64)
        .map(|i| cfg.seed_start.wrapping_add(i))
        .collect();
    let threads = std::thread::available_parallelism()
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(2)
        .min(seeds.len().max(1));

    let chunk_size = seeds.len().div_ceil(threads).max(1);
    let mut all_summaries: Vec<SingleGameSummary> = Vec::with_capacity(seeds.len());

    std::thread::scope(|scope| -> Result<(), String> {
        let mut handles = Vec::new();
        for chunk in seeds.chunks(chunk_size) {
            let chunk_vec = chunk.to_vec();
            let max_turns = cfg.max_turns;
            let gsize = cfg.galaxy_size;
            let ai_count = cfg.ai_count;
            handles.push(scope.spawn(move || {
                let mut local = Vec::with_capacity(chunk_vec.len());
                for seed in chunk_vec {
                    local.push(simulate_single_game(seed, max_turns, gsize, ai_count)?);
                }
                Ok::<Vec<SingleGameSummary>, String>(local)
            }));
        }
        for h in handles {
            let part = h
                .join()
                .map_err(|_| "Worker-Thread abgebrochen.".to_string())??;
            all_summaries.extend(part);
        }
        Ok(())
    })?;

    all_summaries.sort_by_key(|s| s.seed);
    let n = all_summaries.len().max(1) as f64;
    let avg_turns = all_summaries.iter().map(|s| f64::from(s.final_turn)).sum::<f64>() / n;
    let avg_player_colonies = all_summaries
        .iter()
        .map(|s| s.player_colonies as f64)
        .sum::<f64>()
        / n;
    let avg_player_techs = all_summaries
        .iter()
        .map(|s| s.player_techs as f64)
        .sum::<f64>()
        / n;
    let avg_player_score = all_summaries
        .iter()
        .map(|s| f64::from(s.player_score))
        .sum::<f64>()
        / n;
    let bankrupt_games = all_summaries
        .iter()
        .filter(|s| s.bankrupt_turns > 0)
        .count() as f64;
    let bankruptcy_rate_pct = (bankrupt_games / n) * 100.0;

    let mut victory_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut winner_factions: BTreeMap<String, usize> = BTreeMap::new();
    let mut tech_usage: BTreeMap<String, usize> = BTreeMap::new();
    for s in &all_summaries {
        if let Some(ref vk) = s.victory_kind {
            *victory_counts.entry(vk.clone()).or_insert(0) += 1;
        }
        if let Some(ref wn) = s.winner_name {
            *winner_factions.entry(wn.clone()).or_insert(0) += 1;
        }
        for t in &s.unlocked_tech_ids {
            *tech_usage.entry(t.clone()).or_insert(0) += 1;
        }
    }

    let db = moo_core::GameDatabase::load_embedded().map_err(|e| e.to_string())?;
    let min_usage = ((all_summaries.len() * 5) / 100).max(1);
    let dead_content_techs: Vec<String> = db
        .techs
        .iter()
        .filter(|t| tech_usage.get(t.id.as_str()).copied().unwrap_or(0) < min_usage)
        .map(|t| t.id.as_str().to_string())
        .collect();

    Ok(BalanceReport {
        games_simulated: all_summaries.len(),
        avg_turns,
        avg_player_colonies,
        avg_player_techs,
        avg_player_score,
        bankruptcy_rate_pct,
        victory_counts,
        winner_factions,
        dead_content_techs,
    })
}

/// Vergleicht zwei `BalanceReport`-Objekte und formatiert die Deltas (M113).
#[must_use]
pub fn format_report_diff(baseline: &BalanceReport, current: &BalanceReport) -> String {
    format!(
        "Games: {} -> {}\nAvg Turns: {:.1} -> {:.1} ({:+.1})\nAvg Colonies: {:.2} -> {:.2} ({:+.2})\nAvg Techs: {:.2} -> {:.2} ({:+.2})\nAvg Score: {:.1} -> {:.1} ({:+.1})\nBankruptcy %: {:.1}% -> {:.1}% ({:+.1}%)",
        baseline.games_simulated,
        current.games_simulated,
        baseline.avg_turns,
        current.avg_turns,
        current.avg_turns - baseline.avg_turns,
        baseline.avg_player_colonies,
        current.avg_player_colonies,
        current.avg_player_colonies - baseline.avg_player_colonies,
        baseline.avg_player_techs,
        current.avg_player_techs,
        current.avg_player_techs - baseline.avg_player_techs,
        baseline.avg_player_score,
        current.avg_player_score,
        current.avg_player_score - baseline.avg_player_score,
        baseline.bankruptcy_rate_pct,
        current.bankruptcy_rate_pct,
        current.bankruptcy_rate_pct - baseline.bankruptcy_rate_pct,
    )
}

#[cfg(test)]
mod tests {
    use super::{run_batch_simulation, simulate_single_game, SimConfig};
    use moo_core::GalaxySize;

    #[test]
    fn simulator_is_100_percent_deterministic_for_identical_seeds() {
        let a = simulate_single_game(42, 15, GalaxySize::Small, 1).expect("sim a");
        let b = simulate_single_game(42, 15, GalaxySize::Small, 1).expect("sim b");
        assert_eq!(a, b, "Identical seeds must produce bit-identical telemetry");
    }

    #[test]
    fn stability_gate_runs_100_games_without_panic_or_overflow() {
        let cfg = SimConfig {
            games: 100,
            max_turns: 12,
            seed_start: 1000,
            galaxy_size: GalaxySize::Small,
            ai_count: 1,
        };
        let report = run_batch_simulation(&cfg).expect("100-game batch must finish cleanly");
        assert_eq!(report.games_simulated, 100);
        assert!(report.avg_turns >= 1.0 && !report.avg_turns.is_nan());
        assert!(!report.avg_player_score.is_nan());
    }
}
