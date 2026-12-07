# Orion 4X – Headless Balancing & Telemetrie-Workflow (`moo-sim`)

## 1. Schnellstart
```bash
# 200 deterministische Partien parallel über alle CPU-Kerne simulieren:
cargo run --release -p moo-sim -- --games 200 --max-turns 120 --seed-start 1 --galaxy medium > balance_report.json

# Vorher/Nachher-Vergleich zweier Läufe mit identischen Seeds:
cargo run --release -p moo-sim -- --compare baseline.json balance_report.json

# Interaktiver JSON-Step-Modus für automatisierte Playtests:
cargo run --release -p moo-sim -- --step-json
```

## 2. Balance-Zielkorridore
- **Stabilität:** 0 Panics, 0 `NaN`-Werte, 0 Integer-Overflows über 1000+ vollständige Partien (je 500 Runden).
- **Spieldauer:** Epische Kampagnenlänge von **250–450 Runden** im Schnitt (Galaktischer Rat erst ab Runde 200 mit 75-%-Supermehrheit; skalierte Tier-1–6-Forschungskosten).
- **Wirtschaft:** Pleite-Quote (`bankruptcy_rate_pct`) unter 15 % auf Schwierigkeitsgrad *Normal*.
- **Forschung:** Kein Tech-Zweig darf im Early-/Midgame komplett ungenutzt bleiben (*Dead-Content-Check*).
- **Spieltempo:** Kolonien und Technologien wachsen kontinuierlich über die Runden; mehrere Siegpfade bleiben realistisch erreichbar.

## 3. Reproduzierbarer Tuning-Loop
1. Baseline erzeugen (`--seed-start 1 --games 1000 --max-turns 500 --galaxy medium > baseline.json`).
2. Ausreißer in `assets/data/*.ron` / `crates/moo-core` anpassen.
3. Re-Run mit exakt denselben Seeds (`> current.json`).
4. Diff mit `--compare baseline.json current.json` auswerten und verifizieren.

## 4. Aktueller 1.000-Partien-Benchmark (Medium, max. 500 Runden, Seeds 1..1000)
| Kennzahl | Baseline (vor Tuning) | Aktuell (nach Tuning) | Delta |
|---|---|---|---|
| Ø Runden bis Spielende | 93,2 | **368,7** | **+275,5** |
| Diplomatiesiege | 915 (91,5 %) | **440 (44,0 %)** | **-47,5 pp** |
| Ø Erforschte Techs | 12,39 | **15,72** | **+3,33** |
| Ø Punktestand | 1662,6 | **2771,2** | **+1108,7** |
| Ungenutzte Techs (`dead_content_techs`) | 34 | **15** | **-19** |
| Pleite-Quote | 0,0 % | **0,0 %** | 0,0 % |
