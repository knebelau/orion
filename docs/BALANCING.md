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
| Kennzahl | Baseline (1v1, vor Tuning) | 4-Imperien (`--ai-count 3`, nach Tuning) |
|---|---|---|
| Ø Runden bis Spielende | 93,2 | **263,6** |
| Eroberungssiege (`Conquest`) | 0 (0,0 %) | **467 (46,7 %)** |
| Diplomatiesiege (`Diplomatic`) | 915 (91,5 %) | **243 (24,3 %)** |
| Technologiesiege (`Technology`) | 59 (zu früh) | **54 (5,4 %, echtes Endgame)** |
| Offen / Punktesieg ab R500 | 26 (2,6 %) | **236 (23,6 %)** |
| Ø Kolonien (Spieler-KI) | 3,62 | **4,31** |
| Ø Punktestand | 1662,6 | **2197,5** |
| Ungenutzte Techs (`dead_content_techs`) | 34 | **19** |
| Pleite-Quote | 0,0 % | **0,0 %** |
