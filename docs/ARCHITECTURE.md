# Architektur – Orion (4X-Weltraumspiel)

## 1. Überblick & Stack
Rundenbasiertes 4X-Weltraumspiel (inspiriert von *Master of Orion 2*, erweiterbar um *Stellaris*-artige Erkundungs-Events, größere Galaxien und Pixelart-Sprites).

- **Sprache:** 100 % Rust (Edition 2021)
- **Target:** WebAssembly (`wasm32-unknown-unknown`) + native Tests/CLI
- **UI-Framework:** `eframe` / `egui`
- **Bundler & Deployment:** `trunk` + GitHub Actions → GitHub Pages
- **Datenformat:** RON (`.ron` via `serde` + `ron`) – ideal für typisierte Rust-Enums (z. B. Event-Trigger, Bedingungen, Effekte)

---

## 2. Workspace-Aufbau

```text
orion/
├── Cargo.toml                     # Rust Workspace Root
├── Trunk.toml                     # Trunk-Konfiguration (public_url = "./")
├── index.html                     # WASM-Einstiegspunkt + Canvas
├── .github/
│   └── workflows/
│       └── deploy.yml             # Automatisches Build & Deploy auf GitHub Pages
├── assets/
│   ├── data/                      # Data-Driven Spielinhalte (.ron)
│   │   ├── buildings.ron
│   │   ├── techs.ron
│   │   ├── hulls.ron
│   │   ├── weapons.ron
│   │   └── events.ron
│   └── sprites/                   # (Später) Pixelart-Sprites (PNG)
├── crates/
│   ├── moo-core/                  # Headless Spiellogik (reines Rust)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs             # Öffentliche API (GameEngine, Re-Exports)
│   │       ├── command.rs         # GameCommand & GameError
│   │       ├── state.rs           # GameState, Empire, Turn-Fortschritt
│   │       ├── galaxy.rs          # Galaxie-Generator, StarSystem, Planet
│   │       ├── colony.rs          # Kolonien, Produktion, Bauqueue
│   │       ├── fleet.rs           # Schiffe, Flotten, Bewegung, Kampf
│   │       ├── tech.rs            # Forschung & Tech-Tree
│   │       ├── events.rs          # Generisches EventSystem
│   │       └── data.rs            # GameDatabase (Loader & Validierung)
│   └── moo-ui/                    # egui/eframe Frontend (keine Spiellogik)
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs            # Native & WASM Entrypoint (eframe)
│           ├── app.rs             # OrionApp (hält GameEngine + UI-State)
│           └── views/             # Modulares UI (starmap, colony, tech, events)
└── docs/
    ├── ARCHITECTURE.md
    └── ROADMAP.md
```

---

## 3. Strikte Architektur-Grenzen

| Schicht | Verantwortung | Erlaubt | Verboten |
| :--- | :--- | :--- | :--- |
| **`crates/moo-core`** | Komplette Spielregeln, Simulation, Validierung, KI, EventSystem, Datenladung | `serde`, `ron`, `rand` (`StdRng`), `thiserror` | `egui`, `eframe`, `wasm-bindgen`, `web-sys`, `std::fs` (im Runtime-Code), `std::time::Instant::now()`, `thread_rng()`, `unwrap()`/`expect()` |
| **`crates/moo-ui`** | Rendering, Layout, Kamera (Pan/Zoom), Eingaben in `GameCommand`s übersetzen | `eframe`, `egui`, `web-time`, `moo-core`, UI-lokaler View-State (z. B. selektierter Stern, offenes Modal) | Direkte Mutation von `GameState`, Rundenberechnungen, Kampf-/Wachstumsformeln, `unwrap()`/`expect()` |

### Determinismus & Fehlerbehandlung
- **Zufall:** Ausschließlich deterministische, geseedete RNGs (`rand::rngs::StdRng`). Der RNG-Zustand/Seed ist Teil der Simulation, sodass jeder Durchlauf mit gleichem Seed und gleichen Commands exakt reproduzierbar ist.
- **Error-Handling:** Alle fehlbaren Operationen geben `Result<T, GameError>` zurück. `unwrap()` und `expect()` sind ausschließlich in Unit-Tests erlaubt.
- **WASM-Sicherheit:** Keine `std::time::Instant::now()`-Aufrufe (Panic im Browser) und kein `std::fs` im Produktivcode. Assets werden per `include_str!` / `include_bytes!` eingebettet.

---

## 4. Datenfluss & Command-Pattern

Jede Zustandsänderung in `moo-core` erfolgt ausschließlich über `GameCommand`. Das UI liest nur unveränderliche Referenzen (`&GameState`) und reagiert auf zurückgegebene `GameEvent`s (z. B. Log-Einträge, Benachrichtigungen, Event-Popups).

```text
  ┌─────────────────────┐      GameCommand       ┌──────────────────────────┐
  │    crates/moo-ui    │ ─────────────────────► │     crates/moo-core      │
  │  (egui / eframe)    │                        │      (GameEngine)        │
  │                     │ ◄───────────────────── │  - validiert Command     │
  │  - rendert &State   │  Result<Vec<GameEvent>,│  - mutiert GameState     │
  │  - verwaltet Kamera │          GameError>    │  - triggert EventSystem  │
  └─────────────────────┘                        └──────────────────────────┘
```

### Kern-Schnittstelle (Konzept)
```rust
pub struct GameEngine {
    state: GameState,
    db: GameDatabase,
}

impl GameEngine {
    pub fn state(&self) -> &GameState { ... }
    pub fn db(&self) -> &GameDatabase { ... }
    pub fn execute(&mut self, cmd: GameCommand) -> Result<Vec<GameEvent>, GameError> { ... }
}
```

- **Vorteile:** Vollständig headless testbar, saubere Trennung von KI-Aktionen (KI erzeugt ebenfalls `GameCommand`s), einfaches Save/Load (Serialisierung von `GameState` via `serde`) und deterministisches Replay.

---

## 5. Data-Driven Design (`GameDatabase`)

Statische Spielinhalte werden strikt vom laufenden Spielzustand getrennt:

- **`GameDatabase` (statisch, read-only nach Start):** Enthält Definitionen für Gebäude, Technologien, Schiffsrümpfe, Waffen und Events, adressiert über typisierte String-/Newtype-IDs (z. B. `TechId`, `BuildingId`, `EventId`).
- **Einbettung für WASM:** `moo-core::data` bindet Dateien aus `assets/data/*.ron` via `include_str!` ein und deserialisiert sie beim Start.
- **Validierung:** Beim Laden prüft `GameDatabase::load_embedded()` die Referenzintegrität (z. B. existieren alle referenzierten `TechId`-Voraussetzungen und `WeaponId`s). Ungültige Daten führen zu einem klaren `DataError` (abgedeckt durch Unit-Tests).

---

## 6. Erweiterbares `EventSystem`

Das `EventSystem` in `crates/moo-core/src/events.rs` unterstützt von Beginn an sowohl klassische Zufallsereignisse als auch mehrstufige *Stellaris*-artige Erkundungs-Events.

### Pipeline: `Trigger → Condition → Choice → Effect`
1. **`EventTrigger`:** Wann wird ein Event geprüft?
   - z. B. `OnTurnStart`, `OnSystemExplored`, `OnColonyFounded`, `OnTechResearched`
2. **`EventCondition`:** Welche Voraussetzungen müssen erfüllt sein?
   - z. B. `MinTurn(u32)`, `HasTech(TechId)`, `PlanetBiome(Biome)`, `FlagSet(String)`, `Chance(f32)` (ausgewertet mit deterministischem `StdRng`)
3. **`EventChoice`:** Welche Optionen erhält der Spieler?
   - Jede Option besitzt Text, optionale eigene `Condition` (z. B. Ressourcenkosten oder benötigte Tech) und eine Liste von `EventEffect`s.
4. **`EventEffect`:** Was passiert bei Auswahl?
   - z. B. `AddCredits(i32)`, `AddResearch(i32)`, `SetFlag(String)`, `ModifyPlanet(...)`, `SpawnFleet(...)`, `TriggerFollowUp(EventId)`

### Ablauf im Spielzustand
- Triggert ein Event, wird ein `ActiveEvent` in `state.pending_events` eingereiht und ein `GameEvent::EventTriggered` gemeldet.
- Das UI zeigt das Event als Modal an und sendet bei Klick `GameCommand::ResolveEvent { active_id, choice_index }`.
- Pflicht-Events können `GameCommand::EndTurn` blockieren, bis der Spieler eine Entscheidung getroffen hat.

---

## 7. WASM-Build, Trunk & GitHub Pages

### Relative Pfade (GitHub Pages Subpath-Kompatibilität)
Da GitHub Pages unter `https://<user>.github.io/<repo>/` hostet, müssen alle Pfade relativ sein:

- **`Trunk.toml`:**
  ```toml
  [build]
  target = "index.html"
  dist = "dist"
  public_url = "./"
  ```
- **`index.html`:** Bindet `crates/moo-ui/Cargo.toml` über `<link data-trunk rel="rust" ... />` ein und stellt ein Fullscreen-`<canvas>` für `eframe::WebRunner` bereit.

### CI/CD (`.github/workflows/deploy.yml`)
- **Trigger:** Push auf `main` (und manueller `workflow_dispatch`).
- **Build-Job:**
  1. Rust-Toolchain + Target `wasm32-unknown-unknown` installieren.
  2. `trunk` installieren (z. B. via `jetli/trunk-action` oder `cargo-binstall`).
  3. Qualitäts-Checks ausführen (`cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`).
  4. `trunk build --release --public-url "./"` ausführen.
  5. `dist/` via `actions/upload-pages-artifact` hochladen.
- **Deploy-Job:** Veröffentlicht das Artefakt über `actions/deploy-pages` auf GitHub Pages.

---

## 8. Definition of Done (Pflicht-Checks)
Jeder Meilenstein gilt erst als abgeschlossen, wenn folgende Befehle ohne Fehler/Warnungen durchlaufen:
1. `cargo test --workspace`
2. `cargo check --target wasm32-unknown-unknown`
3. `cargo clippy --workspace --all-targets -- -D warnings`
