# Project Rules & Agent Guidelines

## 1. Projekt-Kontext
Rundenbasiertes 4X-Weltraumspiel (Master of Orion 2-inspiriert) in 100% Rust, kompiliert zu WebAssembly (WASM) mit `eframe`/`egui` und automatisch über GitHub Pages (`trunk`) bereitgestellt.
Lies vor jeder Aufgabe `docs/ARCHITECTURE.md` und `docs/ROADMAP.md`.

## 2. Strikte Architektur-Grenzen
- **`crates/moo-core` (Headless Logik):**
  - Darf KEINE Abhängigkeiten zu `egui`, `eframe`, `wasm-bindgen` oder Grafik-Crates haben.
  - Alle Spielzustands-Änderungen laufen ausschließlich über `GameCommand`.
  - Nutze immer deterministische, geseedete Zufallszahlen (`rand::rngs::StdRng`), niemals ungeseedete globale RNGs – Tests müssen reproduzierbar sein.
- **`crates/moo-ui` (`egui` Frontend):**
  - Enthält KEINE Spiellogik und keine Rundenberechnungen.
  - Liest nur den State aus `moo-core` und sendet `GameCommand`s zurück.
- **Data-Driven Design:**
  - Spielinhalte (Waffen, Techs, Schiffsrümpfe, Events) gehören in Daten-Dateien (`assets/data/`), nicht hartcodiert in Rust-Logik.

## 3. WASM- & GitHub-Pages-Fallen vermeiden
- Verwende niemals `std::time::Instant::now()` (stürzt im Browser/WASM mit Panic ab). Nutze Runden-Zähler oder `web-time`.
- Verwende keine `std::fs`-Aufrufe in Code, der im Browser läuft. Nutze `include_str!` / `include_bytes!` für eingebettete Assets.
- GitHub Pages hostet unter `https://<user>.github.io/<repo>/`. Alle Asset-Pfade und die `Trunk.toml` müssen mit relativen Pfaden (`public_url = "./"`) funktionieren.
- Keine `unwrap()` oder `expect()` im Produktionscode (nur in Tests erlaubt). Nutze sauberes Error-Handling (`Result`).

## 4. Arbeitsweise & Scope
- Implementiere immer **nur** den explizit angefragten Meilenstein aus `docs/ROADMAP.md`. Keine ungefragten Features oder Refactorings außerhalb des Scopes.
- Halte Dateien klein und modular (keine 1000-Zeilen-`lib.rs`).
- Jedes neue Feature in `moo-core` braucht zwingend Unit-Tests.

## 5. Pflicht-Checks vor Abschluss (Definition of Done)
Melde eine Aufgabe erst als erledigt, wenn ALLE folgenden Befehle ohne Fehler durchlaufen:
1. `cargo test --workspace`
2. `cargo check --target wasm32-unknown-unknown`
3. `cargo clippy --workspace --all-targets -- -D warnings`

## 6. IP- & Namens-Regel
- Der Spieltitel ist **Orion 4X**.
- Übernimm Spielmechaniken und Balance-Ideen frei, aber verwende **niemals** geschützte Fraktionsnamen, Eigennamen oder Originaltexte aus *Master of Orion*, *Stellaris* oder *Anno*. Nutze ausschließlich generische Sci-Fi-Begriffe oder neu erfundene Namen und eigene Beschreibungen.

## 7. Festgenagelte Crate-Versionen (nicht ungefragt upgraden)
Nutze die im Workspace bewährten Versionen aus `Cargo.toml`:
- `eframe = "0.31"` (`default-features = false`, Features: `["default_fonts", "glow", "x11", "wayland"]` – `x11`/`wayland` für Linux-CI)
- `egui = "0.31"`
- `rand = "0.8"` (`default-features = false`, Features: `["std", "std_rng"]`)
- `serde = "1"` (Features: `["derive"]`)
- `ron = "0.8"`
- `thiserror = "2"`
- `wasm-bindgen = "0.2"`, `wasm-bindgen-futures = "0.4"`, `web-sys = "0.3"` (nur in `moo-ui` unter `wasm32`)
- `getrandom = "0.2"` (Feature: `["js"]`, nur in `moo-ui` unter `wasm32`)

