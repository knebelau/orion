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
- **Stabilität:** 0 Panics, 0 `NaN`-Werte, 0 Integer-Overflows über 100+ vollständige Partien.
- **Wirtschaft:** Pleite-Quote (`bankruptcy_rate_pct`) unter 15 % auf Schwierigkeitsgrad *Normal*.
- **Forschung:** Kein Tech-Zweig darf im Lategame komplett ungenutzt bleiben (*Dead-Content-Check*).
- **Spieltempo:** Kolonien und Technologien wachsen kontinuierlich über die Runden; mehrere Siegpfade bleiben realistisch erreichbar.

## 3. Reproduzierbarer Tuning-Loop
1. Baseline erzeugen (`--seed-start 1 --games 100 > baseline.json`).
2. Ausreißer in `assets/data/*.ron` / `megastructures.json` anpassen.
3. Re-Run mit exakt denselben Seeds (`> current.json`).
4. Diff mit `--compare baseline.json current.json` auswerten und verifizieren.
