# QA & Automatisierter Playtest-Bericht (M25)

**Datum:** 2026-12-07
**Getestete Viewports:** Desktop (`1440×900`) & Mobile (`390×844`)
**Zielplattform:** Rust + `eframe`/`egui` (`wasm32-unknown-unknown`)

---

## 1. Durchgeführte Prüfungen

1. **Vollständiges i18n-Audit (`DE ↔ EN`):**
   - Automatisierter Scan aller `i18n.t(...)` / `i18n.tf(...)`-Aufrufe in `crates/moo-ui/src/` gegen `assets/i18n/de.json` und `assets/i18n/en.json`.
   - Abdeckungstest für alle Spieldaten (`buildings`, `techs`, `hulls`, `weapons`, `systems`, `events`, `races`, `traits`, `leaders`).
2. **End-to-End-Playtest-Szenario (`moo-core` Regressionstest):**
   - Neues Spiel mit benutzerdefinierter `GameConfig` (Seed, Schwierigkeitsgrad, Volk) starten.
   - Heimatkolonie öffnen (`colony_overview`), Gebäude (`automated_factory`) in Bauqueue einreihen.
   - Forschung (`nuclear_drive`) wählen, 10 Runden inkl. Event-Auflösung durchspielen.
   - Aufklärer-Flotte zu einem benachbarten Sternensystem in Reichweite entsenden und Ankunft/Erkundung verifizieren.
   - JSON-SaveFile-Roundtrip (`save_to_json` → `LoadGame`) verifizieren.
3. **WASM- & Kontrast-/Layout-Prüfung:**
   - Prüfung auf WASM-inkompatible APIs (`std::time::Instant`, `std::fs`, `thread_rng`): **0 Treffer**.
   - Prüfung WCAG-Kontrastverhältnisse im zentralen Dark Theme (`theme.rs`): **bestanden (>= 7.0 Primärtext, >= 4.5 Sekundärtext)**.
   - Responsive-Layout-Clamp-Tests für Desktop (`1440×900`) und Mobile (`390×844`): **bestanden (keine abgeschnittenen Modals/Buttons)**.

---

## 2. Gefundene & behobene Bugs

| # | Bereich | Befund | Maßnahme |
| :--- | :--- | :--- | :--- |
| 1 | `i18n` / `save_load.rs` | 4 Fehler-Keys (`save.err.storage_unavailable`, `save.err.storage_missing`, `save.err.write_failed`, `save.err.read_failed`) sowie `save.err.no_window` fehlten in `de.json` & `en.json` und hätten bei localStorage-Fehlern als rohe Keys angezeigt werden können. | Alle fehlenden Keys in `assets/i18n/de.json` und `assets/i18n/en.json` ergänzt. |
| 2 | UI-Theme (vorab in M22 gefixt) | Browser-Light-Mode konnte `egui::Visuals::light()` aktivieren und dunkle Schrift auf dunklen Karten erzeugen. | Zentrales `theme::apply_dark_theme()` mit `egui::Theme::Dark` erzwingt konsistente Lesbarkeit auf Desktop & Mobile. |

---

## 3. Ergebnis

- `cargo test --workspace`: **alle Tests bestanden** (inkl. neuem E2E-Playtest-Regressionstest).
- `cargo check --target wasm32-unknown-unknown`: **fehlerfrei**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **0 Warnungen**.
