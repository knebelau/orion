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

## 4. Aktueller 1.000-Partien-Benchmark (max. 500 Runden, Seeds 1..1000)
| Kennzahl | Ur-Baseline (1v1, vor Tuning) | 4-Imperien (Medium) | **8-Spieler (Large, `--ai-count 7`)** |
|---|---|---|---|
| Ø Runden bis Spielende | 93,2 | 263,6 | **381,0** |
| Eroberungssiege (`Conquest`) | 0 (0,0 %) | 467 (46,7 %) | **159 (15,9 %)** |
| Diplomatiesiege (`Diplomatic`) | 915 (91,5 %) | 243 (24,3 %) | **271 (27,1 %)** |
| Technologiesiege (`Technology`) | 59 (zu früh) | 54 (5,4 %) | **95 (9,5 %)** |
| Offen / Punktesieg ab R500 | 26 (2,6 %) | 236 (23,6 %) | **475 (47,5 %)** |
| Ø Kolonien (Spieler-KI) | 3,62 | 4,31 | **8,53** |
| Ø Punktestand | 1662,6 | 2197,5 | **4225,8** |
| Ungenutzte Techs (`dead_content_techs`) | 34 | 19 | **15** |
| Pleite-Quote | 0,0 % | 0,0 % | **0,0 %** |

### 8-Spieler-Endlos-Benchmark (`--games 1000 --max-turns 5000 --galaxy large --ai-count 7`)
- **Vorher (Post-M131 Baseline):** 780 / 1000 abgeschlossen (580 Eroberung, 156 Diplomatie, 44 Technologie; 220 Patt nach R5000, Ø 1191,2 Runden, 0,8 % Pleiten, Ø Score 7427,6; Torvak 125 vs. Terraner 59).
- **Nach Trait-Tuning (`warlike` +25 % → +18 %, `fertile` +50 % → +40 %, `thrifty` +1 → +2 Cr/Pop):**
  - **Abgeschlossene Partien:** **783 / 1000** (581 Eroberung, 151 Diplomatie, 51 Technologie; 217 Patt nach R5000, Ø **1184,7 Runden**, 0 Panics/Overflows, **0,3 % Pleiten**, Ø Score **10377,0**).
  - **8-Völker-Siege:** Virex `126`, Torvak `117`, Xylar `117`, Ätherianer `102`, Umbran `96`, Nyxari `89`, Altair `80`, Terraner `56` (Spieler-Slot inkl. Krisen-/Event-Last).
