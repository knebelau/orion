# Orion 4X

**Orion 4X** ist ein rundenbasiertes 4X-Weltraum-Strategiespiel (*Explore, Expand, Exploit, Exterminate*), entwickelt in **100 % Rust**, kompiliert zu **WebAssembly (WASM)** mit `eframe`/`egui` und direkt im Browser spielbar.

👉 **Live im Browser spielen:** [https://knebelau.github.io/orion/](https://knebelau.github.io/orion/)

---

## Highlights & Features

- **Interaktive 2D-Galaxiekarte:** Zoom, Pan, Minimap, Parallax-Sternenhintergrund, Fog of War, Nebel, Wurmlöcher und das legendäre Orion-System.
- **Visuelle System- & Planeten-Ansichten:**
  - Klick auf ein erkundetes Sternensystem öffnet die **System-Ansicht** mit Stern & Umlaufbahnen.
  - Klick auf eine eigene Kolonie öffnet die **Planeten-Oberfläche** mit handgefertigten 16-Bit-Biom-Panoramen (`320×120` px), wachsender Sci-Fi-Arkologie-Skyline und 1:1-Gebäude-Pixelart (`32×32` px, `NEAREST`-Skalierung).
- **Flotten-Inspektor & Schiffsdesigner:**
  - Direkter Klick auf Flotten zeigt alle einzelnen Schiffe mit Sprites, HP-Balken, Bewaffnung & Subsystemen.
  - Eigener **Schiffsdesigner** von Aufklärern und Fregatten bis zu Schlachtschiffen, Titanen und Doom Stars.
- **2D-Taktikkampf & Autokampf:** Rundenbasierte Raumschlachten, Orbit-Verteidigung (Raketenbasis, Sternenbasis, Sternenfestung), Orbitalbombardement und Bodeninvasion.
- **Tiefe Wirtschaft & Forschung:**
  - 8 Forschungsfelder mit Stufen-Wahlprinzip (1 aus N, außer bei *Kreativ*).
  - Rohstoffe, Produktionsketten, dynamischer Galaxie-Markt, Wanderhändler und 4-stufige **Dyson-Sphäre** als Megastruktur.
- **Eigenständiges Sci-Fi-Universum & Diplomatie:**
  - 7 spielbare Fraktionen (*Terranische Föderation*, *Ätherianisches Konklave*, *Torvak-Klan*, *Virex-Brut*, *Xylar-Schwarm*, *Umbran-Syndikat*, *Nyxari-Jägerbund*) + Custom-Race-Editor mit Trait-Budget.
  - Anführer (Gouverneure & Admiräle), Spionage, Galaktischer Rat und Event-System mit Entscheidungen.
- **Onboarding, Speichern & Zweisprachigkeit:**
  - Einsteiger-Checkliste & durchsuchbarer **Galaktischer Codex (Enzyklopädie)**.
  - Automatisches Speichern im Browser (`localStorage`) + JSON-Export/Import.
  - Vollständig zweisprachig (**Deutsch & Englisch**), Desktop- & Mobile-optimiert.

---

## Architektur

Das Projekt folgt einer strikten Trennung zwischen Spiel-Logik und Darstellung:

| Crate / Ordner | Verantwortung |
| :--- | :--- |
| `crates/moo-core` | 100 % headless Spiellogik (keine GUI-/WASM-Abhängigkeiten), deterministischer `StdRng`, reines Command-Pattern (`GameCommand` -> `GameEvent`), umfassende Unit-Tests. |
| `crates/moo-ui` | `eframe`/`egui`-Frontend (Desktop & WASM), liest nur den State aus `moo-core`, sendet `GameCommand`s, rendert `NEAREST`-Pixelart & WebAudio-SFX. |
| `assets/data/` | Data-Driven Spielinhalte (`.ron` & `.json` für Techs, Gebäude, Waffen, Systeme, Rümpfe, Events, Völker, Anführer, Güter, Megastrukturen). |
| `assets/sprites/` | Eingebettete Pixelart-Assets (Biom-Panoramen, Gebäude, Schiffe, Planeten, Megastrukturen), deterministisch generierbar via `tools/gen_sprites.py`. |
| `assets/i18n/` | Deutsche (`de.json`) und englische (`en.json`) Übersetzungen mit automatischer Key-Paritätsprüfung. |

Weitere Details findest du in [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) und [`docs/ROADMAP.md`](docs/ROADMAP.md).

---

## Lokal starten & testen

### Voraussetzungen
- Rust Toolchain (`rustup`) inkl. WASM-Target:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```
- Optional für lokalen Browser-Dev-Server: [`trunk`](https://trunkrs.dev/) (`cargo install trunk`)

### Befehle
```bash
# Desktop-Version starten
cargo run -p moo-ui

# Im Browser lokal starten (mit Trunk)
trunk serve

# Tests, WASM-Check & Clippy (Definition of Done)
cargo test --workspace
cargo check --target wasm32-unknown-unknown
cargo clippy --workspace --all-targets -- -D warnings
```

---

## Automatisches Deployment
Jeder Push auf `main` baut das Projekt über `.github/workflows/deploy.yml` automatisch als WASM-Release-Bundle (`trunk build --release --public-url "./"`) und veröffentlicht es auf **GitHub Pages**.
