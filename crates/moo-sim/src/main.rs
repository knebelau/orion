use std::io::{self, BufRead, Write};

use moo_core::{GalaxySize, GameCommand, GameEngine};
use moo_sim::{format_report_diff, run_batch_simulation, BalanceReport, SimConfig};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--step-json") {
        run_step_json_mode();
        return;
    }

    if let Some(pos) = args.iter().position(|a| a == "--compare") {
        if let (Some(base_p), Some(curr_p)) = (args.get(pos + 1), args.get(pos + 2)) {
            let Ok(base_raw) = std::fs::read_to_string(base_p) else {
                eprintln!("Could not read baseline report: {base_p}");
                return;
            };
            let Ok(curr_raw) = std::fs::read_to_string(curr_p) else {
                eprintln!("Could not read current report: {curr_p}");
                return;
            };
            if let (Ok(base), Ok(curr)) = (
                serde_json::from_str::<BalanceReport>(&base_raw),
                serde_json::from_str::<BalanceReport>(&curr_raw),
            ) {
                println!("{}", format_report_diff(&base, &curr));
            }
        }
        return;
    }

    let mut cfg = SimConfig::default();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--games" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse() {
                    cfg.games = v;
                }
                i += 2;
            }
            "--max-turns" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse() {
                    cfg.max_turns = v;
                }
                i += 2;
            }
            "--seed-start" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse() {
                    cfg.seed_start = v;
                }
                i += 2;
            }
            "--galaxy" if i + 1 < args.len() => {
                cfg.galaxy_size = match args[i + 1].as_str() {
                    "medium" => GalaxySize::Medium,
                    "large" => GalaxySize::Large,
                    _ => GalaxySize::Small,
                };
                i += 2;
            }
            "--ai-count" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse() {
                    cfg.ai_count = v;
                }
                i += 2;
            }
            _ => i += 1,
        }
    }

    match run_batch_simulation(&cfg) {
        Ok(report) => {
            if let Ok(json) = serde_json::to_string_pretty(&report) {
                println!("{json}");
            }
        }
        Err(err) => {
            eprintln!("Simulation failed: {err}");
        }
    }
}

fn run_step_json_mode() {
    let Ok(mut engine) = GameEngine::new(42) else {
        eprintln!("Failed to initialize GameEngine");
        return;
    };
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed == "quit" {
            break;
        }
        match serde_json::from_str::<GameCommand>(trimmed) {
            Ok(cmd) => match engine.execute(cmd) {
                Ok(events) => {
                    let out = serde_json::json!({
                        "ok": true,
                        "turn": engine.state().turn,
                        "credits": engine.state().empire.credits,
                        "events_count": events.len(),
                    });
                    let _ = writeln!(stdout, "{out}");
                }
                Err(e) => {
                    let out = serde_json::json!({ "ok": false, "error": e.to_string() });
                    let _ = writeln!(stdout, "{out}");
                }
            },
            Err(e) => {
                let out = serde_json::json!({ "ok": false, "parse_error": e.to_string() });
                let _ = writeln!(stdout, "{out}");
            }
        }
    }
}
