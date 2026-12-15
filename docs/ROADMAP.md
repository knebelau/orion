# Roadmap – Orion

Alle Meilensteine sind kleinteilig, sequenziell aufbauend und einzeln testbar. Jeder Meilenstein endet mit einem lauffähigen WASM-Build und grünen Pflicht-Checks (`cargo test`, `cargo check --target wasm32-unknown-unknown`, `cargo clippy`).

---

## [x] M1: Workspace-Grundgerüst, leeres egui-WASM-Fenster & GitHub Pages
**Status:** Erledigt
**Ziel:** End-to-End-Pipeline von lokalem Code bis zur laufenden Web-App auf GitHub Pages.

- **Core (`moo-core`):**
  - Workspace-Root `Cargo.toml` sowie `crates/moo-core` und `crates/moo-ui` anlegen.
  - Minimales Skelett für `GameEngine`, `GameState` (z. B. `turn: u32`), `GameCommand::NoOp`, `GameError` und `GameEvent`.
- **UI (`moo-ui`):**
  - `eframe::App`-Implementierung (`OrionApp`) mit leerem Hauptfenster, Titelzeile ("Orion 4X") und Anzeige der aktuellen Runde aus `moo-core`.
  - Native + WASM-Entrypoint (`wasm32`-Bootstrap mit `eframe::WebRunner`).
- **Build & Deployment:**
  - `index.html` und `Trunk.toml` (`public_url = "./"`).
  - `.github/workflows/deploy.yml` mit `trunk build --release --public-url "./"` und `actions/deploy-pages`.
- **Tests & Akzeptanz:**
  - Unit-Test in `moo-core` für Initialzustand und `execute()`.
  - `trunk build --release` erzeugt lauffähiges `dist/`-Bundle; GitHub Actions Workflow ist valide.

---

## [x] M2: Deterministischer Galaxie-Generator & Interaktive Sternenkarte
**Status:** Erledigt
**Ziel:** Generierbare, erkundbare 2D-Sternenkarte im Browser.

- **Core (`moo-core`):**
  - Datenmodelle: `Galaxy`, `StarSystem` (ID, Name, Koordinaten, Sternentyp), `Planet` (Größe, Biom, Mineralienreichtum).
  - Deterministischer Generator mit `rand::rngs::StdRng` (Mindestabstand zwischen Sternen, garantierte Heimatwelt-Qualität).
  - `GameCommand::NewGame { seed: u64, system_count: usize }`.
- **UI (`moo-ui`):**
  - Interaktive 2D-Sternenkarte (`egui::Painter`) mit Zoom (Mausrad) und Pan (Drag).
  - Klick auf Sternensystem selektiert es und zeigt Planeten-Details im rechten Seitenpanel.
  - Eingabefeld für Seed + Button "Neue Galaxie".
- **Tests & Akzeptanz:**
  - Determinismus-Test: Identischer Seed liefert exakt identische `Galaxy`.
  - Validierungstest: Keine überlappenden Sterne, erwartete Systemanzahl.

---

## [x] M3: Kolonien, Ressourcen & Rundenende-Loop
**Status:** Erledigt
**Ziel:** Erster spielbarer Rundenzyklus mit Heimatkolonie und Wirtschafts-Simulation.

- **Core (`moo-core`):**
  - `Empire` (Credits, Forschungspunkte), `Colony` (Bevölkerung, Fokus-Zuweisung auf Nahrung / Produktion / Forschung).
  - Beim Spielstart wird eine Heimatkolonie auf einem geeigneten Startplaneten angelegt.
  - `GameCommand::SetColonyFocus { colony_id, ... }` und `GameCommand::EndTurn`.
  - Rundenberechnung: Nahrungsüberschuss → Bevölkerungswachstum, Produktion, Credits, Forschung.
- **UI (`moo-ui`):**
  - Top-Bar: Rundennummer, Credits (+Einkommen/Runde), Forschung (+Punkte/Runde), Button "Runde beenden".
  - Kolonie-Detailpanel für eigene Planeten mit Fokus-Reglern/Buttons.
- **Tests & Akzeptanz:**
  - Unit-Tests für Rundenwechsel, Bevölkerungswachstum, Ressourcen-Akkumulation und ungültige Fokus-Zuweisungen.

---

## [x] M4: Data-Driven Engine (`assets/data/`) & Kolonie-Bauqueue
**Status:** Erledigt
**Ziel:** Spielinhalte aus externen `.ron`-Dateien laden und Gebäude auf Kolonien errichten.

- **Core (`moo-core`):**
  - `GameDatabase` lädt eingebettete Daten (`include_str!`) aus `assets/data/buildings.ron` (und Basis-Dateien für Techs/Rümpfe/Waffen) inkl. Referenz-Validierung.
  - Bauqueue pro Kolonie (`GameCommand::QueueBuilding`, `GameCommand::CancelBuildItem`).
  - Fertige Gebäude liefern Boni (z. B. +Produktion, +Forschung, +Nahrung) und kosten Unterhalt.
- **UI (`moo-ui`):**
  - Bauqueue-Bereich im Kolonie-Panel: verfügbare Gebäude, Produktionskosten, Restrunden, bereits gebaute Strukturen.
- **Tests & Akzeptanz:**
  - Unit-Tests für das Parsen und Validieren aller `assets/data/*.ron`-Dateien.
  - Tests für Baufortschritt, Gebäude-Fertigstellung und Produktionsboni.

---

## [x] M5: Flotten, Bewegung, Erkundung & Kolonisierung
**Status:** Erledigt
**Ziel:** Schiffe über die Sternenkarte bewegen, unbekannte Systeme aufdecken und neue Planeten kolonisieren.

- **Core (`moo-core`):**
  - `ShipDesign`, `Ship`, `Fleet`, Bewegungsgeschwindigkeit, Reiseberechnung über mehrere Runden.
  - Startflotte (z. B. 1 Scout + 1 Kolonieschiff) im Heimatsystem.
  - Fog of War / Sichtbarkeitsstatus pro System (`Unexplored`, `Explored`).
  - `GameCommand::MoveFleet { fleet_id, target_system }` und `GameCommand::ColonizePlanet { fleet_id, planet_id }`.
- **UI (`moo-ui`):**
  - Flotten-Icons neben Sternen, Flugrouten-Linien mit verbleibender Reisezeit.
  - Selektion einer Flotte → Rechtsklick/Ziel-Button auf Zielsystem zum Bewegen.
  - Button "Kolonisieren", wenn ein Kolonieschiff im System mit unbewohntem Planeten steht.
- **Tests & Akzeptanz:**
  - Tests für Multi-Turn-Flug, System-Aufdeckung bei Ankunft, Kolonisierung (verbraucht Kolonieschiff) und Fehlerfälle.

---

## [x] M6: Forschung & Technologiebaum
**Status:** Erledigt
**Ziel:** Datengetriebener Tech-Tree mit echten Freischaltungen.

- **Core (`moo-core`):**
  - Tech-Definitionen in `assets/data/techs.ron` (Kategorien, Forschungskosten, Voraussetzungen, freigeschaltete Gebäude/Schiffskomponenten).
  - `GameCommand::SelectResearch { tech_id }`.
  - Forschungspunkte fließen am Rundenende in die aktive Technologie; bei Abschluss Freischaltung + `GameEvent::TechResearched`.
- **UI (`moo-ui`):**
  - Forschungs-Modal/Tab: Übersicht erforschter, verfügbarer und gesperrter Technologien inkl. Fortschrittsbalken.
- **Tests & Akzeptanz:**
  - Tests für Abhängigkeitsprüfung (gesperrte Tech nicht wählbar), Tech-Abschluss und Freischaltung neuer Gebäude.

---

## [x] M7: Erweiterbares `EventSystem` (Erkundungs- & Zufalls-Events)
**Status:** Erledigt
**Ziel:** Datengetriebenes Event-System (`Trigger → Condition → Choice → Effect`) mit ersten spielbaren Events.

- **Core (`moo-core`):**
  - Implementierung von `EventTrigger`, `EventCondition`, `EventChoice`, `EventEffect` und `ActiveEvent`.
  - Erste 5–8 Events in `assets/data/events.ron` (z. B. Erkundungs-Anomalien, antike Ruinen, Ressourcenfunde, kleine Event-Kette via `FlagSet`/`TriggerFollowUp`).
  - `GameCommand::ResolveEvent { active_id, choice_index }`; offene Pflicht-Events blockieren `EndTurn`.
- **UI (`moo-ui`):**
  - Event-Popup-Modal mit Beschreibung, Auswahl-Buttons und Effekt-Hinweisen.
  - Kompaktes Ereignis-Log (letzte Meldungen/Runden-Highlights).
- **Tests & Akzeptanz:**
  - Tests für Trigger-Auslösung, Bedingungsfilter, deterministische Auswahl und Effekt-Anwendung.

---

## [x] M8: Schiffsdesigner, Schiffsbau & Raumkampf (MVP)
**Status:** Erledigt
**Ziel:** Eigene Schiffe entwerfen, in Kolonien bauen und taktische/rundenbasierte Gefechte austragen.

- **Core (`moo-core`):**
  - Schiffs-Rümpfe und Waffen aus `assets/data/hulls.ron` und `assets/data/weapons.ron`.
  - `GameCommand::SaveShipDesign` (Validierung von Platz/Energie/Tech-Freischaltung), Schiffsbau in Kolonie-Bauqueue.
  - Deterministischer Raumkampf-Resolver bei feindlichem Aufeinandertreffen (z. B. neutrale Wächter/Piraten in reichen Systemen).
- **UI (`moo-ui`):**
  - Schiffsdesigner-Fenster (Rumpf wählen, Waffen/Module bestücken, Werte-Vorschau).
  - Kampfbericht-Modal (Rundenverlauf, Verluste, Ergebnis).
- **Tests & Akzeptanz:**
  - Tests für Design-Validierung, Schiffsbau-Abschluss und deterministische Kampfauswertung.

---

## [x] M9: KI-Gegner, Siegbedingungen & Save/Load
**Status:** Erledigt
**Ziel:** Vollständige Spielpartie gegen mindestens eine KI-Fraktion inkl. Speichern & Laden.

- **Core (`moo-core`):**
  - KI-Modul in `moo-core`, das pro Runde gültige `GameCommand`s generiert (Erkundung, Kolonisierung, Bau, Forschung, Flottenbewegung).
  - Sieg-/Niederlage-Bedingungen (z. B. Eroberung oder Technologie-Sieg).
  - Vollständige `serde`-Serialisierung von `GameState` (Save/Load als String).
- **UI (`moo-ui`):**
  - Speichern/Laden (Browser `localStorage` + JSON/RON Copy/Paste-Export).
  - Sieg-/Niederlage-Bildschirm und Übersicht der bekannten Fraktionen.
- **Tests & Akzeptanz:**
  - Mehrere KI-Runden laufen deterministisch und ohne Fehler durch.
  - Save/Load-Roundtrip-Test: Serialisierter und deserialisierter `GameState` ist identisch.

---

## M10+: Erweiterungen (Post-MVP)
Nach Abschluss des MVP als einzelne Folge-Meilensteine planbar:
- [x] **Pixelart-Sprites & visuelles Polish:** Eingebettete PNG-Sprites (`assets/sprites/` via `include_bytes!`) für Planeten, Schiffe und Events.
- [x] **Diplomatie & Handel:** Verträge, Nichtangriffspakte, Tech-Tausch.
- **Erweiterte Galaxie-Topologie:** Größere Galaxien, Hyperlanes/Wurmlöcher, Nebel.
- **Tiefere Event-Ketten:** Mehrstufige *Stellaris*-artige Story-Arcs und Anomalie-Forschung.

---

## [x] M11: Mehrsprachigkeit (i18n – Deutsch & Englisch)
**Status:** Erledigt
**Ziel:** Alle UI-Texte sind ausgelagert und zur Laufzeit zwischen DE und EN umschaltbar.

- **Data:** Übersetzungsdateien (`assets/i18n/de.json`, `assets/i18n/en.json`), eingebettet via `include_str!`.
- **UI (`moo-ui`):**
  - Kleines `I18n`-Modul mit Lookup-Funktion (`t("key")`) und Fallback auf Englisch, falls ein Key fehlt.
  - Sprach-Umschalter (DE / EN) in der oberen Leiste (persistiert im `eframe` Storage / `localStorage`).
  - Bestehende UI-Texte auf i18n-Keys umstellen.
- **Akzeptanzkriterium:** Umschalten zwischen DE und EN ändert sofort alle sichtbaren Texte ohne Neustart.

---

## [x] M12: Neues Spiel & Einstellungen (New Game Setup)
**Status:** Erledigt
**Ziel:** Spielstart über ein Konfigurationsmenü statt direkt in eine feste Standard-Galaxie.

- **Core (`moo-core`):**
  - `GameConfig`-Struct (Galaxie-Größe: Klein/Mittel/Groß/Riesig, Anzahl Spieler/KI, Schwierigkeitsgrad, optionaler Seed).
  - `GameState::new(config: GameConfig)` generiert Galaxie und Start-Kolonien entsprechend der Konfiguration.
  - Unit-Tests für verschiedene `GameConfig`-Kombinationen.
- **UI (`moo-ui`):**
  - Einfache Screen-Navigation (`MainMenu` / `NewGameSetup` / `InGame`).
  - „Neues Spiel“-Maske mit Auswahlfeldern für Größe, Spieleranzahl, Schwierigkeit, Seed (oder „Zufällig“) und „Start“-Button.
  - „Neues Spiel“-Button in der oberen Leiste, um jederzeit neu starten zu können.

---

## [x] M13: Dedizierter Planeten-Screen & Gebäude-Ansicht
**Status:** Erledigt
**Ziel:** Dedizierte Vollbild-/Modal-Kolonie-Ansicht auf Basis der bestehenden `.ron`-Gebäudedaten aus M4.

- **Data (`assets/data/buildings.ron`):**
  - Bestehende Gebäude-Definitionen bei Bedarf um i18n-Keys (Name/Beschreibung) und weitere Gebäude/Effekte erweitern.
- **Core (`moo-core`):**
  - Bestehende `GameDatabase`-Registry, `BuildQueue` sowie `GameCommand::QueueBuilding` und `GameCommand::CancelBuildItem` aus M4 weiterverwenden (bei Bedarf um fehlende Detail-Helfer/Vorschauwerte für die Planetenansicht ergänzen + Unit-Tests).
- **UI (`moo-ui`):**
  - Klick auf eigene Kolonie öffnet einen eigenen Planeten-Screen (Vollbild-Panel oder Modal über der Galaxie).
  - Übersichtliche Darstellung von Planetenwerten, Bevölkerung/Fokus-Verteilung, gebauten Gebäuden, Bauwarteschlange (inkl. Abbrechen) und Liste verfügbarer Gebäude mit Kosten, Unterhalt und Effekten.

---

## [x] M14: Mobile- & Touch-UI (Responsive `egui`)
**Status:** Erledigt
**Ziel:** Spiel ist auf Smartphone und Tablet (Hoch- & Querformat) sauber bedienbar.

- **UI (`moo-ui`):**
  - Breakpoint-Erkennung über `ctx.screen_rect().width()` (z. B. `< 700.0` = Mobile-Layout).
  - Touch-freundliche Button-Größen (mind. 40–44 px Höhe) und skalierte Schriftgrößen im Mobile-Modus.
  - Seitenleisten (Planeten-/Flotten-Infos) werden auf kleinen Screens als Bottom-Sheet oder einklappbare Tabs statt fester Side-Panels dargestellt.
  - Sternenkarte: Touch-Drag zum Verschieben (Pan) und Pinch-to-Zoom (oder +/- Zoom-Buttons für Touch).
- **Akzeptanzkriterium:** Alle Screens (New Game, Sternenkarte, Planeten-Screen) sind im Browser-DevTools-Mobile-Modus (z. B. iPhone-Viewport) ohne abgeschnittene Buttons bedienbar.

---

## [x] M15: Völker, Spezies-Traits & Custom Race Designer
**Status:** Erledigt
**Ziel:** Spielbare Völker mit eigenen Boni sowie ein MoO2-inspirierter Custom Race Designer im Spielstart-Menü.

- **Data (`assets/data/`):**
  - `races.ron` (6–8 vorgefertigte Völker-Archetypen mit Namen, Beschreibung und Trait-Kombination).
  - `traits.ron` (positive/negative Traits mit Punktkosten, z. B. *Creative*, *Subterranean*, *Repulsive*, Boni auf Forschung/Produktion/Wachstum/Kampf).
- **Core (`moo-core`):**
  - Spezies-Modifikatoren wirken auf Bevölkerungswachstum, Produktion, Forschung, Credits, Spionage und Raumkampf.
  - `GameConfig` (aus M12) nimmt Spieler-Volk (vorgefertigt oder Custom) sowie KI-Völker auf; Validierung des Trait-Punktebudgets + Unit-Tests.
- **UI (`moo-ui`):**
  - Volksauswahl und Custom-Race-Editor im „Neues Spiel“-Screen (M12) inkl. Live-Anzeige verbleibender Trait-Punkte.

---

## [x] M16: Tiefe Kolonie-Ökonomie (Steuern, Moral, Verschmutzung, Frachter & Buyout)
**Status:** Erledigt
**Ziel:** Strategische Wirtschaftssteuerung im Stil von MoO2 über einzelne Kolonien hinaus.

- **Core (`moo-core`):**
  - Globaler Steuersatz (0–50 %: mehr Credits vs. sinkende Moral) via `GameCommand::SetTaxRate`.
  - Umweltverschmutzung durch Industrie-Output und automatische/manuelle Säuberung; Moral-Einfluss auf Erträge.
  - **Buyout:** Laufendes Bauprojekt gegen Credits sofort abschließen (`GameCommand::BuyoutBuildItem`), plus Endlos-Bauziele (*Housing* / *Trade Goods*).
  - **Frachter-Netzwerk:** Frachter-Pool verteilt Nahrungsüberschüsse automatisch an Mangel-Kolonien und erlaubt Kolonisten-Transfers zwischen eigenen Planeten.
  - Unit-Tests für Steuern, Moral, Verschmutzung, Buyout und Frachter-Versorgung.
- **UI (`moo-ui`):**
  - Steuerregler & Frachter-Status in der Top-Bar sowie Buyout-, Moral- und Verschmutzungsanzeige im Planeten-Screen (M13).

---

## [x] M17: Imperiums-Management-Screens (Colonies, Fleets & Planets)
**Status:** Erledigt
**Ziel:** MoO2-typische Übersichts-Screens für größere Galaxien mit vielen Kolonien und Flotten.

- **Core (`moo-core`):**
  - Flotten-Commands: `SplitFleet`, `MergeFleets`, `ScrapShip`.
  - Treibstoff-Reichweite (`fuel_range`) ab eigenen Kolonien/Außenposten begrenzt erreichbare Systeme.
  - Unit-Tests für Flotten-Aufteilung/-Zusammenführung, Verschrotten und Reichweitenprüfung.
- **UI (`moo-ui`):**
  - **Colonies-Screen:** Sortierbare Tabelle aller eigenen Kolonien (Bevölkerung, Erträge, aktuelles Bauprojekt, Schnellwechsel).
  - **Fleets-Screen:** Übersicht aller Flotten mit Split/Merge/Scrap sowie Reichweiten-Kreisen auf der Sternenkarte.
  - **Planets-Screen:** Durchsuch-/filterbare Liste aller erkundeten Planeten (z. B. kolonisierbar, reich, unbesiedelt).

---

## [x] M18: Erweiterter Tech-Tree (MoO2-Wahlprinzip) & Schiffs-Subsysteme
**Status:** Erledigt
**Ziel:** Klassisches MoO2-Forschungsdilemma (Auswahl pro Tech-Stufe) und tiefere Schiffskonfiguration.

- **Data (`assets/data/`):**
  - Ausbau von `techs.ron` auf 8 Forschungsfelder mit Tier-Gruppen („1 aus 3“-Wahl pro Stufe, außer bei *Creative*).
  - Neue `systems.ron` für Schilde, Panzerung, Zielcomputer, Antriebe, Treibstoffzellen und Spezialmodule.
- **Core (`moo-core`):**
  - Wahl einer Tech sperrt Alternativen derselben Stufe für reguläre Forschung (weiterhin über Tech-Tausch oder Spionage erlangbar).
  - Schiffsdesigner & Kampf-Resolver berücksichtigen Schilde, Panzerung, Trefferchance, Initiative und **Refit** bestehender Schiffe.
  - Unit-Tests für Tier-Exklusivität, *Creative*-Ausnahme und Subsystem-Effekte im Kampf.
- **UI (`moo-ui`):**
  - Überarbeiteter Tech-Screen nach Feldern/Stufen + erweiterter Schiffsdesigner inkl. Subsystem-Slots und Refit-Option.

---

## [x] M19: Taktischer 2D-Raumkampf, Sternenbasen & Planeten-Invasion
**Status:** Erledigt
**Ziel:** Optionaler rundenbasierter Taktikkampf im Weltraum sowie Eroberung befestigter Kolonien.

- **Core (`moo-core`):**
  - Rundenbasierte 2D-Kampfarena (Bewegung, Waffenreichweite, Schilde/Panzerung, Rückzug) als Alternative zum Auto-Resolver, gesteuert über `GameCommand`s.
  - Orbitale Verteidigung (**Sternenbasis**, **Raketenbasis**), **Orbital-Bombardement** und **Truppentransporter / Bodenkampf** zur Kolonie-Eroberung.
  - Deterministische Unit-Tests für Taktik-Züge, Rückzug, Bombardement und Bodeninvasion.
- **UI (`moo-ui`):**
  - Interaktives Kampf-Canvas mit Schiffs-Sprites, Laser-/Raketen-Linien, HP-/Schildbalken, Zug-Steuerung und Auto-Resolve-Button.
  - Invasions-/Bombardement-Dialog bei feindlichen Kolonien im Orbit.

---

## [x] M20: Anführer (Leaders), Spionage & Galaktischer Rat
**Status:** Erledigt
**Ziel:** Klassische MoO2-Strategie-Ebenen für Personal, verdeckte Operationen und Diplomatiesieg.

- **Data (`assets/data/`):**
  - `leaders.ron` (Kolonie-Verwalter & Flotten-Kommandanten mit Traits, Anheuerkosten und Unterhalt).
- **Core (`moo-core`):**
  - Leader-Pool, Anheuern/Entlassen, Zuweisung zu Kolonie oder Flotte, XP & Level-Up.
  - **Spionage:** Spione rekrutieren und Gegnern zuweisen (Spionageabwehr, Tech-Diebstahl, Sabotage).
  - **Galaktischer Rat:** Periodische Abstimmung zum Galaktischen Imperator (Diplomatiesieg auf Basis von Bevölkerung & Beziehungen).
  - Unit-Tests für Leader-Boni, deterministische Spionage-Ergebnisse und Ratswahl.
- **UI (`moo-ui`):**
  - Leaders-Fenster, Spionage-Bereich in der Diplomatie und Abstimmungs-Modal für den Galaktischen Rat.

---

## [x] M21: Content-i18n, Endgame (Orion-System) & Audio/Visual Polish
**Status:** Erledigt
**Ziel:** Vollständige Mehrsprachigkeit inkl. Spielinhalte, ikonisches Endgame-Ziel und atmosphärischer Feinschliff.

- **Data & i18n:**
  - Übersetzungs-Keys für alle Inhalte in `assets/data/*.ron` (Techs, Gebäude, Events, Rümpfe, Waffen, Völker) in `assets/i18n/de.json` und `en.json`.
- **Core (`moo-core`):**
  - Besonderes **Orion-System** (bewacht vom Guardian, belohnt mit Spitzen-Tech) sowie Nebel und Wurmlöcher auf der Sternenkarte.
- **UI (`moo-ui`):**
  - WebAudio-Soundeffekte (Klicks, Laser, Rundenende, stummschaltbar), Tastenkürzel (z. B. `Space`/`Enter` für Rundenende), Parallax-Sternenhintergrund und Minimap.

---

## [x] M22: Zentrales UI-Theme & Kontrast-Korrektur (`egui` Dark Theme)
**Status:** Erledigt
**Ziel:** Einheitliches, gut lesbares Sci-Fi-Dark-Theme für alle Screens ohne Kontrastfehler (WCAG-taugliche Lesbarkeit).

- **UI (`moo-ui`):**
  - Eigenes `theme.rs`-Modul anlegen, das einmalig beim App-Start `egui::Visuals::dark()` als Basis setzt und eine feste Farbpalette definiert (keine hartcodierten `Color32::BLACK`- oder `Visuals::light()`-Mischungen mehr in einzelnen Views).
  - **Konkrete Korrekturen:**
    - Alle Abschnitt-Überschriften und Labels (z. B. *Galaxie-Größe*, *Spieleranzahl*, *Schwierigkeitsgrad*, *Galaxie-Seed*, *Volk & Spezies-Traits*) auf helles Grau/Weiß (`#E2E8F0`) statt Schwarz umstellen.
    - Inaktive Auswahl-Buttons und Checkbox-Labels (*Zufällig*, inaktive Völker/Optionen) deutlich aufhellen (z. B. `#94A3B8` auf dunklem Button-Hintergrund `#1E293B` mit sichtbarem Rahmen).
    - Aktive/Primäre Buttons (*Spiel starten*) mit dunklem oder sattem Akzent-Hintergrund und kontrastreicher Schrift versehen (keine hellgrüne Schrift auf weißem Button).
    - Sekundäre Buttons (*Zurück*) an das Dark-Theme anpassen statt heller Standard-Buttons.
    - Alle bestehenden Screens (MainMenu, NewGame, Galaxiekarte, Planeten-Screen) auf die zentralen Theme-Konstanten umstellen.
- **Akzeptanzkriterium:** Kein dunkler Text auf dunklem Grund und kein heller Text auf hellem Grund auf allen Screens (Desktop & Mobile).

---

## [x] M23: Auto-Save & Spiel fortsetzen (`localStorage` Persistence)
**Status:** Erledigt
**Ziel:** Der aktuelle Spielstand überlebt einen Browser-Reload und lässt sich nahtlos fortsetzen.

- **Core (`moo-core`):**
  - `Serialize` und `Deserialize` (`serde`) für `GameState` und alle enthaltenen Sub-Structs implementieren (RNG-Zustand bzw. Seed + Turn-Counter deterministisch mitspeichern).
  - `SaveFile`-Wrapper mit `save_version: u32` und `state: GameState` anlegen.
  - Hilfsfunktionen `to_json(&self) -> Result<String, ...>` und `from_json(raw: &str) -> Result<GameState, ...>` (prüft `save_version` und liefert bei Abweichung einen sauberen Fehler statt Panic).
  - Unit-Tests: Roundtrip-Serialisierung (Speichern → Laden → identischer Zustand) sowie Fehlerbehandlung bei veralteter `save_version` oder kaputtem JSON.
- **UI (`moo-ui`):**
  - Feature `persistence` bei `eframe` in der `Cargo.toml` aktivieren.
  - Spielstand automatisch im `eframe::Storage` (`localStorage`) sichern – mindestens nach jedem `EndTurn` und in `eframe::App::save()`.
  - Beim App-Start prüfen, ob ein valider Spielstand existiert:
    - Falls ja: Direkt fortsetzen **oder** im Hauptmenü prominent den Button **„Spiel fortsetzen“** (inkl. i18n-Key für DE/EN) anzeigen.
    - Falls veraltet/defekt: Still verwerfen und sauber im Hauptmenü starten (kein Absturz).
- **Akzeptanzkriterium:** Spiel starten, 3 Runden spielen, Seite im Browser neu laden → exakt gleicher Spielstand (Runde, Kolonien, Flotten) ist wieder da.

---

## [x] M24: Spielstand-Export & -Import (JSON-Datei)
**Status:** Erledigt
**Ziel:** Spielstände lassen sich lokal als `.json`-Datei sichern und auf anderen Geräten (z. B. Desktop ↔ Mobile) wieder laden.

- **UI (`moo-ui`):**
  - Buttons **„Spielstand exportieren“** und **„Spielstand importieren“** im Menü/Topbar (mit DE/EN i18n-Keys).
  - Export löst im Browser (WASM) einen Datei-Download (`orion4x-save-turn-X.json`) aus.
  - Import öffnet den Browser-Dateidialog, validiert das JSON über `moo-core` und lädt den Spielstand (bei ungültiger Datei erscheint eine verständliche Fehlermeldung im UI).
- **Akzeptanzkriterium:** Exportierte Datei lässt sich nach einem „Neues Spiel“ fehlerfrei wieder importieren und stellt den alten Stand komplett her.

---

## [x] M25: Automatisierter Browser-Playtest & Bug-Hunt (Desktop & Mobile)
**Status:** Erledigt
**Ziel:** Die KI startet das Spiel selbst im Browser, spielt eine Testpartie durch und behebt gefundene Bugs.

- **Setup & Durchführung:**
  - Lokalen Server starten (`trunk serve`).
  - Spiel per Browser-Automation (z. B. Playwright oder integriertes Browser-Tool) in zwei Viewports öffnen: **Desktop (`1440x900`)** und **Mobile (`390x844`)**.
- **Test-Szenario (End-to-End):**
  1. Sprache umschalten (DE ↔ EN) und prüfen, ob keine rohen i18n-Keys sichtbar sind.
  2. Neues Spiel mit eigenen Einstellungen starten.
  3. Kolonie öffnen, Gebäude in die Bauschleife legen, 5–10 Runden weiterklicken.
  4. Flotte auswählen und zu einem Nachbarstern schicken.
  5. Browser-Konsole auf WASM-Panics, JavaScript-Fehler oder Layout-Überlappungen prüfen.
- **Ergebnis:** Gefundene Bugs direkt fixen, Regressionstests in `moo-core` ergänzen und kurzen Testbericht in `docs/QA_REPORT.md` ablegen.

---

## [x] M26: MoO2-Forschungsbaum & Vollständige Content-Datenbank (Data-Driven)
**Status:** Erledigt
**Ziel:** Alle klassischen MoO2-Inhalte als strukturierte Daten-Dateien ausbauen und den vollständigen MoO2-Forschungsbaum spielbar machen.

- **Data (`assets/data/`):**
  - `technologies.json` / Ausbau `techs`: Alle 8 MoO2-Forschungsfelder (Construction, Power, Chemistry, Sociology, Computers, Biology, Physics, Force Fields) inkl. Tech-Level, Forschungskosten und gegenseitigem Ausschluss (1 aus 3 wählbar, außer bei „Creative“).
  - `buildings.json` / Ausbau `buildings`: Vollständige Liste aller MoO2-Koloniegebäude (von Automated Factory & Hydroponic Farm bis Star Fortress & Artemis System Net) mit Tech-Voraussetzung, Kosten, Unterhalt und Effekten.
  - `weapons.json` / Ausbau `weapons`: Vollständige Liste aller MoO2-Waffen (Strahlenwaffen wie Laser/Plasma/Stellar Converter, Raketen, Torpedos, Bomben) inkl. Schaden, Platzbedarf (Space) und Modifikatoren.
  - `ship_systems.json` / Ausbau `systems`: Vollständige Liste aller Schiffssysteme & Specials (Antriebe, Schilde, Panzerung, Zielcomputer, Battle Pods, Cloaking Device, Damper Field etc.).
- **Core (`moo-core`):**
  - Forschungs-State pro Spieler (`current_tech`, `research_points`, `unlocked_techs`).
  - `GameCommand::SelectResearch { tech_id }`.
  - Gebäude, Waffen und Systeme werden erst verfügbar, wenn die zugehörige Tech erforscht ist.
  - Unit-Tests für Deserialisierung (alle Referenzen/IDs müssen valide sein) und Forschungs-Fortschritt.
- **UI (`moo-ui`):**
  - Forschungs-Screen (8 Felder, Fortschrittsbalken, Auswahl der nächsten Tech).

---

## [x] M27: Erweiterter Schiffsdesigner (Großkampfschiffe bis Doom Star)
**Status:** Erledigt
**Ziel:** Eigene Schiffsklassen aus allen MoO2-Rümpfen, Waffen und Systemen zusammenbauen.

- **Core (`moo-core`):**
  - Schiffsrümpfe (Frigate, Destroyer, Cruiser, Battleship, Titan, Doom Star) mit festem Platzlimit (`max_space`).
  - `ShipDesign`-Struct + Validierung (gewählte Waffen + Systeme dürfen `max_space` nicht überschreiten und müssen erforscht sein).
  - `GameCommand::SaveShipDesign` und `QueueShip { colony_id, design_id }`.
  - Unit-Tests für Platzberechnung, Kostenberechnung und Validierung.
- **UI (`moo-ui`):**
  - Schiffsdesigner-Screen: Rumpf wählen, Waffen/Systeme per Klick hinzufügen/entfernen, Live-Anzeige von freiem Platz, Baukosten und Kampfwert.

---

## [x] M28: Handel, Produktionsketten & Zufallshändler (Anno-inspiriert)
**Status:** Erledigt
**Ziel:** Tiefe Wirtschaft mit weiterverarbeiteten Gütern, Galaxie-Markt und wandernden Händlern.

- **Data (`assets/data/goods.json` & Erweiterung `buildings`):**
  - Rohstoffe (z. B. Erz, Kristalle, Helium-3, Bio-Masse) und weiterverarbeitete Güter (z. B. Legierungen, Mikrochips, Luxusgüter, Antimaterie).
  - Produktionsgebäude mit klaren Input → Output-Ketten (z. B. `2 Erz + 1 Energie -> 1 Legierung`).
- **Core (`moo-core`):**
  - Lagerbestand pro Reich/Kolonie und automatische Verarbeitung pro Runde (inkl. Engpass-Logik, wenn Inputs fehlen).
  - Markt-System mit dynamischen Kauf-/Verkaufspreisen (`GameCommand::TradeGood { good_id, amount, is_buy }`).
  - Zufällige Wanderhändler über das bestehende `EventSystem` (tauchen für X Runden in einem System auf, bieten seltene Güter, Rabatte oder Spezial-Techs).
  - Unit-Tests für Produktionsketten, Lagerlimits, Preisberechnung und Händler-Events.
- **UI (`moo-ui`):**
  - Handels- & Lager-Screen (Übersicht aller Güter, Netto-Produktion pro Runde, Kaufen/Verkaufen-Buttons).
  - Event-Popup bei Ankunft eines Zufallshändlers.

---

## [x] M29: Megastrukturen (Stellaris-inspiriert – Dyson-Sphäre)
**Status:** Erledigt
**Ziel:** Mehrstufige galaktische Großprojekte im Sternensystem, beginnend mit der Dyson-Sphäre.

- **Data (`assets/data/megastructures.json`):**
  - Definition der **Dyson-Sphäre** in 4 Baustufen (Site/Fundament → Rahmen → Teil-Sphäre → Vollständige Dyson-Sphäre) mit jeweils eigenen Ressourcen-/Produktionskosten, Bauzeit und Effekten (z. B. massiver Energie-/Credits-Output für das gesamte Reich).
- **Core (`moo-core`):**
  - Megastruktur-State am Sternensystem (`Option<MegastructureInstance>`).
  - `GameCommand::StartMegastructure { system_id, structure_id }` und `UpgradeMegastructure { system_id }`.
  - Voraussetzungen prüfen (Tech erforscht, eigenes System, keine andere Megastruktur am Stern).
  - Unit-Tests für Stufen-Fortschritt, Ressourcenabzug und globale Boni.
- **UI (`moo-ui`):**
  - Bau- und Upgrade-Option in der Systemansicht; visuelles Symbol/Ring um den Stern auf der Galaxiekarte je nach Baustufe.

---

## [x] M30: Pixelart-Grafik-Pipeline (Schiffe, Gebäude, Planetenoberflächen & Dyson-Sphäre)
**Status:** Erledigt
**Ziel:** Platzhalter-Formen durch gestochen scharfe Pixelart-Sprites ersetzen, ohne `moo-core` anzufassen.

- **Assets (`assets/sprites/`):**
  - PNG-Spritesheets oder Einzel-PNGs für: Schiffsrümpfe, Koloniegebäude, Planeten-Biome/Oberflächen und die Dyson-Sphäre (eingebettet via `include_bytes!`).
- **UI (`moo-ui`):**
  - `AssetManager` zum einmaligen Laden der PNGs in `egui::TextureHandle` (z. B. via `image`-Crate).
  - **Wichtig:** Immer `egui::TextureOptions::NEAREST` verwenden, damit Pixelart beim Skalieren scharf bleibt und nicht verschwimmt.
  - Fallback auf die bisherigen geometrischen Formen, falls ein Sprite fehlt.
  - Planeten-Screen zeigt die Planetenoberfläche als Pixelart-Hintergrund mit den gebauten Gebäuden.
- **Akzeptanzkriterium:** Alle Sprites rendern scharf in WASM/GitHub Pages ohne spürbare Ladeverzögerung.

---

## [x] M31: System-Ansicht (Stern & Umlaufbahnen wie in MoO2)
**Status:** Erledigt
**Ziel:** Klick auf ein Sternensystem öffnet eine visuelle System-Ansicht mit dem zentralen Stern und allen Planeten auf ihren Umlaufbahnen.

- **Navigation (`moo-ui`):**
  - Neue Ansicht `View::System(SystemId)` zwischen Galaxiekarte und Planeten-Screen (inkl. „Zurück zur Galaxie“-Button / ESC-Taste).
- **Darstellung (`egui::Painter` in `moo-ui`):**
  - Zentraler Stern (links oder mittig) in der jeweiligen Spektralklassen-Farbe mit leichtem Glow-Effekt.
  - Sichtbare Umlaufbahnen (Orbits) mit allen Planeten des Systems, skaliert nach Planetengröße und eingefärbt nach Biom (Terran, Wüste, Eis, Gasriese, Toxisch etc.).
  - Visuelle Indikatoren pro Planet: Kolonie-Status (Besitzer-Flagge/Farbring), Bevölkerung, ggf. Asteroidengürtel oder Raumstation im Orbit.
  - Hover zeigt kompakten Tooltip (Biom, Größe, Reichtum, Gravitation); Klick auf einen kolonisierten Planeten öffnet die **Planeten-Oberfläche (M32)**, Klick auf einen unbesiedelten Planeten zeigt Kolonisierungs-Optionen (falls Kolonieschiff im System).
- **Mobile-Support:** Auf schmalen Bildschirmen vertikale oder horizontal scrollbare Planeten-Reihe mit Touch-freundlichen Klickflächen.

---

## [x] M32: Planeten-Oberfläche & Gebäude-Panorama (MoO2 / Civ-3-Ansicht)
**Status:** Erledigt
**Ziel:** Statt einer reinen Textliste zeigt der Planeten-Screen eine visuelle Landschaft mit allen gebauten Gebäuden auf der Oberfläche.

- **Data / Layout (`moo-ui`):**
  - Jedes Gebäude aus `buildings.ron` bekommt eine feste oder deterministische Position/Slot-Kategorie auf der Oberfläche (z. B. *Orbit* für Raumhafen/Schilde, *Horizont/Berge* für Minen/Kraftwerke, *Ebene/Stadt* für Fabriken, Farmen, Labore).
- **Darstellung (`egui::Painter` in `moo-ui`):**
  - Obere Bildschirmhälfte: Panorama-Canvas mit Himmel/Sternen, Horizont und Biom-typischer Landschaft (z. B. grüne Hügel bei Terran, Dünen bei Wüste, Krater bei Ödland).
  - Jedes auf der Kolonie gebaute Gebäude wird als erkennbares, stilisiertes Gebäude-Sprite/-Icon auf seinem Slot in der Landschaft gezeichnet (inkl. Orbit-Gebäuden im oberen Himmel).
  - Hover über ein Gebäude in der Landschaft zeigt Name, Unterhalt und Effekt als Tooltip; Klick ermöglicht Details oder Abriss (`GameCommand::DemolishBuilding`).
  - Untere Bildschirmhälfte: Kompakte Steuerung für Bevölkerung/Arbeiter-Zuweisung (Nahrung / Produktion / Forschung), aktuelle Bauwarteschlange und „Neues Gebäude bauen“-Auswahl.
- **Kapselung:** Zeichenfunktion pro Slot so kapseln (`draw_building_slot`), dass Pixelart-Sprites aus `SpriteAtlas` direkt gerendert werden.
- **Akzeptanzkriterium:** Baut man eine Fabrik oder Farm, erscheint sie nach Fertigstellung sofort sichtbar in der Planeten-Landschaft.

---

## [x] M33: Pixelart für Planetenoberflächen & alle Gebäude
**Status:** Erledigt
**Ziel:** Jedes Planeten-Biom erhält ein eigenes Pixelart-Panorama und jedes Gebäude aus `buildings.ron` ein eigenes transparentes Pixelart-Sprite – gestochen scharf gerendert in `egui`.

- **Pixelart-Spezifikation & Assets (`assets/sprites/`):**
  - Einheitliche Retro-Sci-Fi-Farbpalette und konsistente Pixel-Größe (keine gemischten Auflösungen).
  - **Planeten-Panoramen (`assets/sprites/biomes/<biome>.png`):**
    - Feste Basis-Auflösung: `320x120` px (Seitenverhältnis ca. 8:3, enthält Himmel/Sterne, Horizont und Gelände).
    - Je ein eigenes Panorama pro Biom (`terran.png`, `desert.png`, `arid.png`, `tundra.png`, `swamp.png`, `barren.png`, `toxic.png`, `radiated.png`, `ocean.png`, `gaia.png`).
  - **Gebäude-Sprites (`assets/sprites/buildings/<building_id>.png`):**
    - Feste Basis-Auflösung: `32x32` px, PNG mit transparentem Hintergrund.
    - Dateiname entspricht exakt der `id` aus `assets/data/buildings.ron` (1:1-Zuordnung für jedes einzelne Gebäude).
  - Deterministisches Generator-Skript (`tools/gen_sprites.py`), damit alle Sprites reproduzierbar im Repo liegen und später einzeln durch handgezeichnete PNGs ersetzt werden können.
- **UI-Pipeline (`crates/moo-ui/src/sprites.rs`):**
  - `SpriteAtlas` lädt alle PNGs beim Start via `include_bytes!` (WASM-sicher, kein `std::fs`) mit der `image`-Crate und cached sie als `egui::TextureHandle` mit `egui::TextureOptions::NEAREST`.
  - Ganzzahlige Skalierung (Integer Scaling, z. B. 1x / 2x) für Gebäude-Sprites, damit keine verzerrten Pixel entstehen.
- **Integration in die Planeten-Ansicht (M32):**
  - Prozeduralen Landschafts-Hintergrund durch das passende `320x120` Biom-Panorama ersetzen.
  - `draw_building_slot` rendert für jedes gebaute Gebäude das zugehörige 1:1-Pixelart-Sprite an seinem Slot (Orbit, Horizont, Ebene) inkl. Bodenschatten und Hover-Highlight.
  - Auch in der Bauliste und Bauwarteschlange wird links neben dem Namen das `32x32`-Sprite als Icon angezeigt.
- **Tests & Akzeptanzkriterium:**
  - Automatisierter Test prüft: Für **jede** `building_id` in `assets/data/buildings.ron` und **jedes** Biom existiert eine valide, ladbare PNG-Datei im `SpriteAtlas` (100 % Abdeckung).
  - `cargo test --workspace`, `cargo check --target wasm32-unknown-unknown` und `cargo clippy --workspace --all-targets -- -D warnings` laufen fehlerfrei durch.

---

## [x] M34: IP-Bereinigung & Eigenständige Fraktionen
**Status:** Erledigt
**Ziel:** Alle geschützten Fraktions- und Eigennamen aus *Master of Orion* durch ein eigenes, rechtssicheres Sci-Fi-Universum ersetzen, ohne Spielmechaniken zu verändern. Der Spieltitel **Orion 4X** bleibt bestehen.

- **Völker & Spezies (`assets/data/`, `assets/i18n/`):**
  - Alle geschützten MoO2-Völkernamen (*Psilon*, *Bulrathi*, *Sakkra*, *Klackon*, *Darlok*, *Mrrshan* etc.) durch eigene, originelle Fraktionsnamen und eigene Kurzbeschreibungen (DE & EN) ersetzen.
  - Die dazugehörigen Spielwerte, Archetypen und Traits bleiben unverändert.
- **Bestehende Inhalte prüfen:**
  - Alle bisherigen Gebäude-, Tech-, Waffen-, Leader-, System- und Event-Texte auf geschützte Eigennamen prüfen und auf generische Sci-Fi-Begriffe oder eigene Namen umstellen.
- **Tests & Akzeptanzkriterium:**
  - Automatisierter Test in `moo-core` (oder `moo-ui`), der alle Daten- (`.ron`/`.json`) und i18n-Dateien gegen eine Sperrliste geschützter Begriffe (*Psilon*, *Bulrathi*, *Sakkra*, *Klackon*, *Darlok*, *Mrrshan*, *Alkari*, *Meklar*, *Silicoid*, *Trilarian*, *Gnolam*, *Elerian*, *Antaran*) prüft und bei Treffern fehlschlägt.
  - `cargo test --workspace`, `cargo check --target wasm32-unknown-unknown` und `cargo clippy --workspace --all-targets -- -D warnings` sind grün.

---

## [x] M35: Flotten-Inspektor & Schiffsansicht
**Status:** Erledigt
**Ziel:** Klick auf eine Flotte auf der Galaxiekarte, im System-Panel oder in der System-Ansicht öffnet eine dedizierte Flottenansicht mit allen einzelnen Schiffen, Sprites, Kampfwerten, Bewaffnung und Flottenbefehlen.

- **Interaktion (`moo-ui`):**
  - Klick auf ein Flotten-Sprite neben einem Stern auf der Galaxiekarte (`starmap.rs`) öffnet direkt den Flotten-Inspektor.
  - Auch im rechten System-Panel (`system_panel.rs`) und in der System-Ansicht (`system_view.rs`) öffnet ein Klick auf eine Flotte den Flotten-Inspektor.
- **Darstellung (`crates/moo-ui/src/views/fleet_view.rs`):**
  - Zeigt Flottenname, Status (Orbit / Transit), Gesamtwerte und eine scrollbare Liste aller Schiffe mit Pixelart-Sprite (`48×48` NEAREST), Rumpfklasse, HP-Balken, Angriff/Schild/Panzerung/Geschwindigkeit sowie verbauten Waffen & Subsystemen.
  - Direkte Aktionen: **Flotte bewegen** (wechselt in den Zielwahl-Modus auf der Galaxiekarte), **Schiff abspalten** (`GameCommand::SplitFleet`) und **Schiff verschrotten** (`GameCommand::ScrapShip`).
- **i18n & Pflicht-Checks:**
  - Vollständige DE/EN-Übersetzung ohne fehlende Glyphen; `cargo test --workspace`, `cargo check --target wasm32-unknown-unknown` und `cargo clippy --workspace --all-targets -- -D warnings` sind grün.

---

## [x] M36: Civ-3-inspirierte Detail-Pixelart für Planeten-Panoramen & Gebäude
**Status:** Erledigt
**Ziel:** Planeten-Oberflächen und alle 16 Gebäude erhalten deutlich detailreichere Retro-Pixelart im Stil der *Civilization 3*-Stadtansicht.

- **Detail-Panoramen (`assets/sprites/biomes/*.png`, `320×120` px via `tools/gen_sprites.py`):**
  - Mehrschichtiger Dither-Himmel mit funkelnden Sternen, beringtem Mond/Planet, Wolken und Horizont-Glow.
  - Schattierte Gebirgszüge (mit Schneegipfeln bei Terran/Gaia/Tundra, Mesas bei Wüste/Arid), Biom-Wahrzeichen (Flüsse mit Lichtreflexen, Baumgruppen, Oasen, Atoll-Riff, Krater & Säure-/Energiebecken).
  - *Civ-3*-Kolonie-Terrasse mit beleuchteter Prachtstraße und zentralem Landeplatz im Vordergrund.
- **2.5D-Gebäude-Sprites (`assets/sprites/buildings/*.png`, `32×32` px):**
  - Alle 16 Gebäude aus `buildings.ron` mit dunkler 1px-Pixel-Outline, sonnenbeschienener Front, schattierter Seitenfassade, leuchtenden Fenstern, Glaskuppeln, Rauchfahnen, Reaktorkernen und detaillierten Orbit-Trägern.
- **Dynamische Stadt-Skyline (`crates/moo-ui/src/views/planet_screen.rs`):**
  - Prozedurale Habitat-Türme mit leuchtenden Fenstern wachsen dynamisch mit der Kolonie-Bevölkerung (`colony.population`) im Hintergrund des Panoramas, ergänzt um eine *Civ-3*-Namensplakette.

---

## [x] M37: Einheitlicher Schließen-Button (`×`) für alle Fenster
**Status:** Erledigt
**Ziel:** Alle schließbaren Vollbild-Ansichten und Modals erhalten neben Buttons wie „Zurück zur Galaxie“ und `ESC` ein natives `×` in der Titelleiste rechts oben.

- **UI (`moo-ui`):**
  - `.open(&mut window_open)` in `system_view.rs` (System-Ansicht), `planet_screen.rs` (Planeten-Screen), `fleet_view.rs` (Flotten-Inspektor) und `combat_report.rs` (Kampfbericht) ergänzt.
  - Pflicht-Modals (Game Over, Galaktischer Rat, Taktikkampf, Pflicht-Events) bleiben bewusst nicht wegklickbar, bis eine Entscheidung getroffen wurde.

---

## [x] M38: Atmosphärische 16-Bit-Planetenoberfläche & Kolonie-Skyline
**Status:** Erledigt
**Ziel:** Noch hochwertigere, organische 16-Bit-Pixelart für alle 10 Biom-Panoramen und eine lebendige Sci-Fi-Arkologie-Skyline im Planeten-Screen.

- **Organische 16-Bit-Panoramen (`tools/gen_sprites.py`, `assets/sprites/biomes/*.png`):**
  - Facettierte Alpengipfel mit klarer Licht-/Schattenkante (ohne Streifenartefakte), mehrschichtige Kumuluswolken, Sonnen-/Horizont-Bloom und Polarlicht-/Nebelbänder (Gaia, Tundra, Radiated).
  - Geschwungene *Civ-3*-Promenade mit gewölbter Flussbrücke, zentralem ovalem Platz mit leuchtendem Holo-Brunnen, Wildblumen und dichteren Baumgruppen.
- **Arkologie-Skyline (`crates/moo-ui/src/views/planet_screen.rs`):**
  - Prozedurale Sci-Fi-Türme mit Kuppeln, Leuchtspitzen, Skybridges und warmen/cyanfarbenen Fensterlichtern wachsen dynamisch mit der Koloniebevölkerung.

---

## [ ] M39 (Optional): Animiertes Leben auf Planeten & Galaxiekarte (Juice & Atmosphäre)
**Status:** Offen (Optional)
**Ziel:** Subtile, performante Echtzeit-Animationen machen Planeten-Panoramen und Galaxiekarte lebendig (WASM-sicher über `egui`-Frame-Zeit, kein `std::time::Instant`).

- **Planeten-Panorama (`moo-ui`):**
  - Sanft ziehende Wolken, blinkende Positionslichter an Arkologie-Türmen, kleine animierte Shuttles im Himmel und pulsierende Energiekerne/Schildkuppeln.
- **Galaxiekarte (`moo-ui`):**
  - Pulsierende Nebel/Wurmlöcher, sanft bewegte Flotten-Icons im Transit und dezente Selektions-Animation.

---

## [x] M40: Interaktives Tutorial & Enzyklopädie (Onboarding)
**Status:** Erledigt
**Ziel:** Neuen Spielern einen reibungslosen Einstieg bieten und alle Spielinhalte direkt im Spiel nachschlagbar machen.

- **Einsteiger-Checkliste (`moo-ui`):**
  - Wegklickbare Schritt-für-Schritt-Hilfe in den ersten Runden (*1. Forschung wählen -> 2. Gebäude bauen -> 3. Aufklärer zu einem Nachbarstern schicken -> 4. Planeten kolonisieren*).
- **Codex / Enzyklopädie (`moo-ui`):**
  - Durchsuchbares Nachschlagewerk für alle Technologien, Gebäude, Waffen, Subsysteme, Güter und Biome direkt aus `GameDatabase` (DE & EN).

---

## [x] M41: Kolonie-Auto-Verwalter & Flotten-Sammelpunkte (Late-Game-Komfort)
**Status:** Erledigt
**Ziel:** Mikromanagement bei großen Imperien (10+ Kolonien) drastisch reduzieren.

- **Kolonie-Gouverneur (`moo-core` & `moo-ui`):**
  - Pro Kolonie umschaltbare Auto-Bau-Priorität (`Manual`, `Balanced`, `Research`, `Industry`, `Growth`) per `GameCommand::SetColonyAutoBuild`.
  - Deterministische Bauschleifen-Auswahl in `moo-core` inkl. Unit-Tests.
- **Flotten-Sammelpunkt (`moo-core` & `moo-ui`):**
  - `GameCommand::SetRallyPoint { colony_id, target_system }`: Neu gebaute Schiffe fliegen automatisch zum Sammelpunkt und schließen sich dortigen eigenen Flotten an.

---

## [x] M42: Erweiterte Diplomatie, Allianzen & Galaktische Krise (Endgame)
**Status:** Erledigt
**Ziel:** Tiefere Diplomatie und ein spannendes Endgame-Ereignis mit eigener Sci-Fi-IP.

- **Allianzen & Verteidigungspakte (`moo-core` & `moo-ui`):**
  - Neue Vertragsstufen inkl. geteilter Sicht (Fog-of-War-Sharing) und gegenseitiger Kriegserklärung bei Angriffen.
- **Endgame-Krise – *Leeren-Nomaden* (`moo-core` & `moo-ui`):**
  - Ab Runde 60+ spawnt eine eigenständige außer-galaktische Invasionsflotte (*Void Harvesters* / *Leeren-Nomaden*) am Galaxierand mit eigenem Event, Bedrohungsanzeige und Belohnung bei Vernichtung.

---

## [x] M43: Planeten-Terraforming & Klima-Umbau
**Status:** Erledigt
**Ziel:** Unwirtliche Planeten schrittweise in blühende Welten verwandeln – live sichtbar im Planeten-Panorama.

- **Core (`moo-core`):**
  - Neues Kolonie-Projekt `BuildTarget::Terraform` (freigeschaltet durch neue Tech *Planetary Terraforming* / *Gaia Transformation*).
  - Stufenweise Biom-Verbesserung (z. B. *Barren -> Desert -> Terran -> Gaia*), Erhöhung der Maximalbevölkerung und Unit-Tests.
- **UI (`moo-ui`):**
  - Nach Abschluss wechselt das Biom-Panorama im Planeten-Screen sofort auf das neue Pixelart-Biom; Fortschritt in der Bauschleife sichtbar.

---

## [x] M44: 2D-Taktikkampf-Effekte & WebAudio-Ambient-Soundtrack
**Status:** Erledigt
**Ziel:** Taktische Raumschlachten visuell aufwerten und eine optionale Sci-Fi-Klangkulisse per WebAudio erzeugen.

- **2D-Taktikkampf (`moo-ui`):**
  - Echte Pixelart-Schiffssprites auf dem Taktik-Raster, animierte Laser-/Plasma-/Raketen-Projektile, Schild-Aufleuchten und kleine Pixel-Explosionen.
- **WebAudio-Ambient-Synth (`crates/moo-ui/src/audio.rs`):**
  - Dezente, abschaltbare prozedurale Weltraum-Atmosphäre per WebAudio API (keine externen Audio-Dateien nötig).

---

## [x] M45: Visueller Forschungsbaum (Interaktiver Tech-Graph)
**Status:** Erledigt
**Ziel:** Den bestehenden Forschungs-Screen um eine echte, grafische Baum-Ansicht mit Knoten, Stufen-Spalten und Verbindungslinien (Voraussetzungen -> Folge-Techs) erweitern.

- **Darstellung (`crates/moo-ui/src/views/tech.rs`):**
  - Umschaltbar zwischen kompakter Listen-/Felder-Ansicht und **Forschungsbaum-Ansicht** (`egui::Painter` in horizontal/vertikal scrollbarem Canvas).
  - Technologien nach Forschungsfeld (farbcodiert) und Tech-Stufe (Spalten Tier 1 -> Tier 5) angeordnet.
  - Sichtbare Verbindungslinien zwischen Voraussetzungen und Folge-Techs (hervorgehoben bei Hover/Auswahl).
  - Status-Badges pro Knoten: *Erforscht* (Grün), *Aktiv* (Cyan + Fortschrittsbalken), *Verfügbar* (Klick startet Forschung), *Gesperrt* (Gedimmt) und *Übersprungen* (bei 1-aus-N-Stufenwahl).
  - Hover-/Detail-Tooltip zeigt alle freigeschalteten Gebäude, Waffen, Rümpfe und Subsysteme inkl. Pixelart-Icons.
- **Mobile-Support:** Horizontal scrollbarer Baum oder automatischer Wechsel in die kompakte Felder-Ansicht.

---

## [x] M46: Mega-Galaxien (3 zusätzliche Größenstufen)
**Status:** Erledigt
**Ziel:** Drei noch größere Galaxie-Stufen oberhalb von *Riesig (60 Systeme)* für epische Langzeit-Partien.

- **Core (`crates/moo-core/src/config.rs` & `galaxy.rs`):**
  - `GalaxySize` um 3 neue Stufen erweitern:
    - `Massive` / **Massiv** (`90` Systeme)
    - `Colossal` / **Kolossal** (`130` Systeme)
    - `Galactic` / **Galaktisch** (`180` Systeme)
  - `MAX_SYSTEM_COUNT` und prozedurale Galaxie-Abmessungen (`width × height`) proportional skalieren, damit Mindestabstände zwischen Sternen ohne Überlappungen gewahrt bleiben.
  - Deterministische Namensgenerierung für >60 Systeme (z. B. griechische/römische Suffixe oder Sektor-Nummern) ohne doppelte Systemnamen.
  - Unit-Tests für alle 7 Galaxie-Größen (Systemanzahl, Mindestabstände, eindeutige Namen).
- **UI & i18n (`moo-ui`, `assets/i18n/`):**
  - Alle 3 neuen Größen im „Neues Spiel“-Setup wählbar (DE & EN).
  - Kamera-Mindestzoom (`MIN_ZOOM`) und Minimap sauber auf Mega-Galaxien abstimmen.

---

## [x] M47: Hochauflösende Planeten- & Stadtansicht (Art-Pass v2 / Civ-3-Qualität)
**Status:** Erledigt
**Ziel:** Die Planetenoberfläche und alle Gebäude visuell auf ein deutlich höheres, echtes 16-Bit-/Civ-3-Niveau heben (weg von einfachen geometrischen Formen hin zu detailreicher, malerischer Pixelart).

- **Hochauflösende Biom-Panoramen (`assets/sprites/biomes/*.png`, `640×240` px):**
  - Deutlich feinere, organische Landschaften pro Biom (realistischere Gebirgsketten, Wolkenformationen, Wasserreflexionen, Vegetation, Ruinen/Geologie, atmosphärische Perspektive und Tiefennebel).
  - Optionale Erzeugung per Bildgenerator (`image-generator`) mit anschließender Retro-Pixelart-Quantisierung auf eine einheitliche Sci-Fi-Palette, damit alle 10 Biome wie echte handgemalte 16-Bit-Hintergründe wirken.
- **Detailreiche isometrische Gebäude-Sprites (`assets/sprites/buildings/*.png`, `48×48` oder `64×64` px):**
  - Echte isometrische Architektur-Details (Dachterrassen, Rohrleitungen, Kuppeln, Antennen, Landebuchten, Beleuchtung & Bodenschatten) für alle 16 Gebäude.
- **Lebendige Kolonie-Komposition (`crates/moo-ui/src/views/planet_screen.rs`):**
  - Organische isometrische Bau-Parzellen entlang von Terrassen/Straßen statt linearer Reihen, echte Vorder-/Mittel-/Hintergrund-Tiefenstaffelung (inkl. Verdeckung), größere Panorama-Fläche im Planeten-Screen und fließendere Integration von Stadt-Skyline und Gebäuden.

---

## [x] M48: Pixelart-Porträts für alle Völker & Fraktionen (via Nano Banana)
**Status:** Erledigt
**Ziel:** Jede der 7 spielbaren Fraktionen aus `assets/data/races.ron` erhält ein eigenes, ausdrucksstarkes Retro-Sci-Fi-Pixelart-Porträt (erzeugt via Nano Banana / `image-generator` + Pixelart-Downscaling/Quantisierung).

- **Porträt-Assets (`assets/sprites/races/<race_id>.png`):**
  - Feste Basis-Auflösung: `96×96` px (oder `64×64` px), einheitlicher 16-Bit-Sci-Fi-Stil mit atmosphärischem Hintergrund (Kommandobrücke, Kristallhalle, Schatten-Kammer etc.).
  - 1:1-Abdeckung aller 7 Fraktionen: `terrans`, `aetherians`, `torvaks`, `virex`, `xylar`, `umbrans`, `nyxari` (streng IP-konform nach `AGENTS.md`).
- **UI-Integration (`crates/moo-ui/src/sprites.rs` & Views):**
  - Einbettung via `include_bytes!` mit `TextureOptions::NEAREST` im `SpriteAtlas` (`sprites.race_portrait(&race_id)`).
  - Anzeige im **„Neues Spiel“-Setup** (Fraktionswahl), im **Diplomatie-Screen** (Gesprächspartner-Porträt pro Reich), im **Galaktischen Rat** und in der **Imperiums-Übersicht**.
- **Tests:**
  - Automatisierter Test im `SpriteAtlas` prüft 100 % Abdeckung und Maße für jede Fraktion aus `assets/data/races.ron`.

---

## [x] M49: Strikter Fog of War (Verborgene Systemnamen & Gegner)
**Status:** Erledigt
**Ziel:** Unerforschte Sternensysteme verraten vor ihrer Entdeckung weder ihren Namen noch feindliche Flotten, Piraten, Wächter oder den Orion-Status.

- **Galaxiekarte (`crates/moo-ui/src/views/starmap.rs`):**
  - Unerforschte Sterne zeigen keinen Systemnamen mehr an (statt `Rigel ?` nur noch `???` bzw. kein Name bis zur Erkundung).
  - Feindliche Flotten, Piraten, Monster/Wächter und das `★ ORION`-Label/Aura bleiben im Fog of War vollständig unsichtbar, bis das System durch eigene Aufklärung oder eine Allianz entdeckt wurde.
  - Auch auf der Minimap werden unerforschte Systeme neutral/gedimmt dargestellt (kein vorzeitiges Verraten von Orion).
- **System-Panel & Tooltips (`crates/moo-ui/src/views/system_panel.rs`):**
  - Bei Klick auf ein unerforschtes System werden Titel als *„Unbekanntes System“* (`system.unknown_name`) angezeigt und keine orbitierenden feindlichen Flotten aufgelistet.
- **i18n & Tests:**
  - DE/EN-Texte für unbekannte Systeme ergänzen; alle Pflicht-Checks grün.

---

## [x] M50: Organische Galaxie-Nebel (Prozedurale Wolken-Texturen)
**Status:** Erledigt
**Ziel:** Die bisherigen runden Nebel-Kreise auf der Sternenkarte durch weiche, organisch geformte Gaswolken ersetzen, ohne die Lesbarkeit von Sternen und Routen zu beeinträchtigen.

- **UI (`crates/moo-ui` – kein Umbau in `moo-core`):**
  - Neues Modul `nebula.rs` (oder Erweiterung im Map-Renderer), das pro Nebel (oder für 3–4 wiederverwendbare Varianten) deterministisch anhand der Nebel-ID / des Galaxie-Seeds eine `egui::ColorImage`-Textur generiert (`128x128` oder `192x192` px).
  - **Prozedurale Wolken-Erzeugung:**
    - Mehrstufiges 2D-Noise (3–4 Oktaven Value-/fBm-Noise) für wolkige, ausgefranste Strukturen.
    - Weicher radialer Falloff (inkl. Domain-Warping), damit **keine** harten Kreis- oder Quadratkanten entstehen.
    - Mehrfarbiger Farbverlauf (dunklerer, transparenter Rand in Violett/Blau, hellerer Kern in Cyan/Magenta oder Bernstein) mit niedriger Gesamt-Deckkraft (Alpha ca. 15–40 %), damit Sterne, Namen und Flottenlinien gut lesbar bleiben.
  - **Performance & Caching:**
    - Texturen nur **einmal** beim Laden erzeugen und als `egui::TextureHandle` (mit `TextureOptions::LINEAR` für weiche Übergänge) cachen – niemals pro Frame neu berechnen.
    - Nebel auf der Sternenkarte mit individueller Skalierung zeichnen (immer *hinter* den Sternen, Wurmlöchern und Flotten).
- **Akzeptanzkriterium:** Nebel wirken auf Desktop und Mobile wie unregelmäßige, durchscheinende Gaswolken ohne sichtbare Kreisränder; Zoomen und Pannen bleibt flüssig (`cargo test`, `wasm32`, `clippy` grün).

---

## [x] M51: Hochdetaillierte Pixelart für alle 16 Gebäude (Art-Pass v3)
**Status:** Erledigt
**Ziel:** Alle 16 Koloniegebäude aus `assets/data/buildings.ron` erhalten hochwertige, isometrische 16-Bit-Pixelart-Sprites (`48×48` oder `64×64` px, transparentes PNG, via Nano Banana / hochwertiger Pixelart-Pipeline) analog zur Qualität der neuen Planeten-Panoramen und Fraktions-Porträts.

- **Assets (`assets/sprites/buildings/<building_id>.png`):**
  - Einheitlicher isometrischer 16-Bit-Stil mit sauber freigestelltem transparentem Hintergrund und stimmiger Beleuchtung für alle 16 Gebäude.
  - 100-%-Abdeckungstest im `SpriteAtlas` aktualisiert auf die neue Auflösung.

---

## [x] M52: Pixelart-Startscreen (Galaxie-Hintergrund & Planet vor „Orion 4X“)
**Status:** Erledigt
**Ziel:** Den schlichten dunklen Hauptmenü-Hintergrund durch eine atmosphärische Pixelart-Galaxie und einen detailreichen Pixelart-Planeten hinter/über dem Titel **Orion 4X** aufwerten.

- **Assets & UI (`crates/moo-ui/src/views/menu.rs`, `sprites.rs`):**
  - Hochauflösender Pixelart-Galaxie-Hintergrund (vollflächig im Hauptmenü, `NEAREST`-scharf) und ein imposanter Pixelart-Planet als Blickfang direkt beim Titel **Orion 4X**.
  - Halbtransparente, kontrastreiche Menü-Karte (WCAG AA) darüber, responsiv für Desktop & Mobile.

---

## [x] M53: Großzügige Planeten-Baufläche & Panorama-Sichtbarkeit
**Status:** Erledigt
**Ziel:** Im Planeten-Screen deutlich mehr visuellen Raum im Vordergrund der Planetenoberfläche schaffen, sodass alle gebauten Gebäude klar erkennbar, ohne Überlappung und prominent in der Landschaft stehen.

- **UI (`crates/moo-ui/src/views/planet_screen.rs`):**
  - Größere, klar strukturierte Bau-Terrassen im Vordergrund der Planetenoberfläche (mehrere versetzte Bauslot-Reihen mit sauberem Abstand & Beschriftung bei Hover/Auswahl).
  - Jedes gebaute Gebäude aus der Kolonie-Liste ist sofort prominent und unverdeckt in der Planeten-Landschaft sichtbar (inkl. sinnvoller Skalierung bei vielen Gebäuden).

---

## [x] M54: 3-stufiger Fog of War & schrittweise Galaxie-Erkundung
**Status:** Erledigt
**Ziel:** Aufbauend auf M49 ist zu Spielbeginn nicht mehr die gesamte Galaxie sichtbar, sondern nur das eigene Heimatsystem und die direkt angrenzenden Systeme. Der Rest der Galaxie bleibt vollständig verborgen und muss nach und nach mit Flotten aufgedeckt werden.

- **Core (`crates/moo-core`):**
  - Sichtbarkeits-Status pro Spieler und Sternensystem einführen (`ExplorationState`: `Unknown`, `Detected`, `Explored`) – sauber mit `serde` serialisierbar für Auto-Save/Export (inkl. abwärtskompatiblem Default für bestehende Spielstände).
    - `Unknown`: Komplett verborgen (wird nicht angezeigt).
    - `Detected`: Position und Stern sind sichtbar (als mögliches Flugziel), aber Planeten, Ressourcen und fremde Flotten bleiben unbekannt.
    - `Explored`: System wurde besucht; Planeten und Daten sind dauerhaft bekannt.
  - **Startzustand (`GameState::new`):**
    - Heimatsystem startet als `Explored`.
    - Alle direkt angrenzenden Systeme (über Hyperraum-Verbindungen bzw. innerhalb des Start-Sensorradius) starten als `Detected`.
    - Alle übrigen Systeme starten als `Unknown`.
  - **Aufdeck-Logik:**
    - Erreicht eine eigene Flotte ein System, wechselt es auf `Explored` und alle direkten Nachbarsysteme dieses Sterns wechseln von `Unknown` auf `Detected`.
    - Fremde Flotten werden nur angezeigt, wenn sie sich in aktiver Sensorreichweite einer eigenen Kolonie oder Flotte befinden.
    - *(Vorbereitung für Erkundungs-Events)*: Beim erstmaligen Wechsel auf `Explored` einen Hook/Trigger für das `EventSystem` feuern.
  - **Unit-Tests:** Start-Sichtbarkeit prüfen, Aufdecken bei Flottenankunft testen, sicherstellen dass Spieler A nicht die Erkundung von Spieler B sieht, sowie Save/Load-Roundtrip.

- **UI (`crates/moo-ui`):**
  - Galaxiekarte (und Minimap) rendern ausschließlich anhand des Sichtbarkeits-Status des aktiven Spielers:
    - `Unknown`-Systeme und deren Verbindungen werden nicht gezeichnet (dunkler Weltraum / Fog of War).
    - `Detected`-Systeme erscheinen abgedunkelt/mit `?`-Markierung („Unerforscht“); sie können als Ziel für Flotten gewählt werden, aber die System-Ansicht zeigt noch keine Planeten.
    - `Explored`-Systeme werden voll dargestellt und öffnen wie gewohnt die System-Ansicht.
  - Fehlende UI-Texte („Unerforscht“ / „Unexplored“, „Flotte zur Erkundung senden“) in `assets/i18n/de.json` und `assets/i18n/en.json` ergänzen.
- **Akzeptanzkriterium:** Bei einem neuen Spiel sieht man nur das Heimatsystem und die direkten Nachbarn. Fliegt ein Schiff zu einem Nachbarstern, werden dessen Planeten und der nächste Ring an Nachbarsystemen aufgedeckt – und der Erkundungsstand überlebt einen Browser-Reload.

---

## [x] M55: Automatisches Erkunden (Auto-Explore) & Flotten-Komfort
**Status:** Erledigt
**Ziel:** Aufklärer-Flotten können per Ein-Klick-Schalter selbstständig unerforschte `Detected`-Systeme in Reichweite anfliegen und bekannten Gefahren ausweichen – ideal für große Galaxien und den 3-stufigen Fog of War (M54).

- **Core (`crates/moo-core`):**
  - `GameCommand::ToggleAutoExplore { fleet_id }` sowie serialisierbare Menge `auto_explore_fleets: BTreeSet<FleetId>` (`#[serde(default)]`) im `GameState`.
  - Beim Rundenende wählen freie Auto-Explore-Flotten deterministisch das nächstgelegene `Detected`-System in Treibstoffreichweite ohne bekannte feindliche Wächter und setzen Kurs dorthin; sind keine Ziele mehr erreichbar, schaltet sich der Modus sauber ab.
  - Unit-Tests für automatische Zielwahl, Gefahren-Vermeidung, Abschaltung bei vollständiger Erkundung und Save/Load-Roundtrip.
- **UI (`crates/moo-ui`):**
  - „Auto-Erkunden“-Button im Flotten-Inspektor, System-Panel und Flotten-Screen inkl. Status-Badge auf der Sternenkarte + DE/EN-Übersetzungen.

---

## [x] M56: Hochdetaillierte `64×64` Raumschiff- & Planeten-Sprites (Art-Pass v4)
**Status:** Erledigt
**Ziel:** Alle 10 Schiffsklassen (`scout` bis `doom_star`) und alle 10 Planeten-Kugeln (`gaia` bis `radiated`) analog zu den neuen `64×64`-Gebäuden (M51) auf scharfe `64×64`-16-Bit-Pixelart-Sprites aufwerten.

- **Assets & UI (`assets/sprites/ships/*.png`, `assets/sprites/planets/*.png`, `crates/moo-ui/src/sprites.rs`):**
  - Einheitliche `64×64` transparente RGBA-Pixelart mit Triebwerksglühen, Bewaffnung, Wolken, Atmosphären-Glow und dunkler 1px-Silhouette.
  - 100-%-Abdeckungstest im `SpriteAtlas` aktualisiert auf `(64, 64)`.

---

## [x] M57: Einzigartige Planeten-Besonderheiten (Planetary Specials)
**Status:** Erledigt
**Ziel:** Ausgewählte Planeten erhalten bei der Galaxie-Generierung einzigartige Merkmale, die jeden Planeten individuell machen und gezielte Erkundung sowie Kolonisierung belohnen.

- **Core (`crates/moo-core`):**
  - `PlanetSpecial`-Enum (`AncientArtifacts`, `PreciousCore`, `LushBiosphere`, `GravityAnomaly`, `OrbitalDebris`) als `#[serde(default)]` auf `Planet`, deterministisch beim Generieren verteilt.
  - Wirtschaftliche und wissenschaftliche Boni wirken direkt in der Kolonie-Ertragsberechnung (`colony.rs`) + Unit-Tests.
- **UI (`crates/moo-ui`):**
  - Farbcodierte Spezial-Badges & Tooltips in der System-Ansicht, im System-Panel und im Planeten-Screen + DE/EN-Texte.

---

## [x] M58: Erweiterte Erkundungs-Anomalien & Story-Ketten (Events v2)
**Status:** Erledigt
**Ziel:** Den `OnSystemExplored`-Trigger aus M54 mit 12–15 neuen, handgeschriebenen, mehrstufigen Sci-Fi-Erkundungsketten in `assets/data/events.ron` füllen.

- **Data & Core (`assets/data/events.ron`, `crates/moo-core/src/events.rs`):**
  - Abwechslungsreiche Anomalie-Ketten (z. B. verlassenes Generationenschiff, singender Kristallmond, antiker KI-Tresor, verschollene Forschungsstation) mit echten Risiko-/Belohnungs-Entscheidungen, Flag-Bedingungen und Folge-Events.
  - Bestehende Daten- & IP-Validierungstests stellen Referenzintegrität und 100 % i18n-Abdeckung sicher.

---

## [x] M59: Imperiums-Chronik & Verlaufsgraphen (History & Endgame-Statistik)
**Status:** Erledigt
**Ziel:** Rundenweise Verlaufsdaten aller bekannten Reiche aufzeichnen und als übersichtliche Liniendiagramme während des Spiels sowie bei Sieg/Niederlage darstellen.

- **Core (`crates/moo-core`):**
  - `TurnSnapshot` (Runde, Bevölkerung, Kolonien, Forschung/Runde, Credits/Runde, Flottenstärke pro Reich) in `GameState.history` (`#[serde(default)]`) beim Rundenwechsel speichern + Unit-Tests.
- **UI (`crates/moo-ui`):**
  - Neuer Statistik-/Chronik-Tab mit `egui`-Painter-Liniendiagrammen (umschaltbare Metriken, Fraktionslegende) sowie Einbindung im Sieg-/Niederlage-Screen.

---

## [x] M60: Hyperraum-Routen & strategische Engpässe (optionaler Galaxie-Modus)
**Status:** Erledigt
**Ziel:** Optionaler Galaxie-Modus mit sichtbaren Hyperraum-Korridoren (Sternennetz mit strategischen Engpässen/Chokepoints) und automatischer Mehr-Sprung-Pfadfindung für Flotten.

- **Core (`crates/moo-core`):**
  - Deterministischer Hyperraum-Graph (`hyperlanes: Vec<(SystemId, SystemId)>`, Minimum Spanning Tree + kontrollierte Querverbindungen) in `Galaxy`, optional umschaltbar im „Neues Spiel“-Setup.
  - Kürzester-Pfad-Routing (`find_hyperlane_path`) für Flotten inkl. schrittweisem Fog-of-War-Aufdecken entlang der Route + Unit-Tests.
- **UI (`crates/moo-ui`):**
  - Darstellung entdeckter Hyperraum-Verbindungen auf Sternenkarte & Minimap sowie Mehr-Sprung-Vorschau bei Flotten-Zielwahl.

---

## [x] M61: Visueller Modul-Slot-Schiffsdesigner (Grafisches Rumpf-Blueprint-Raster)
**Status:** Erledigt
**Ziel:** Raumschiffe lassen sich im Schiffsdesigner grafisch direkt auf einem visuellen Rumpf-Blueprint-Raster ausrüsten – mit klickbaren Modul-Slots (Waffen, Antriebe, Schilde, Panzerung, Spezialsysteme), klaren Modul-Icons und direktem visuellem Feedback auf dem Schiffsrumpf.

- **Core (`crates/moo-core`):**
  - Typisierte Rumpf-Slot-Layouts pro Schiffsklasse (`ShipHullDef` in `assets/data/hulls.ron` erweitert um `slot_grid` / Slot-Positionen & -Typen) sowie saubere Validierung beim Einsetzen/Entfernen von Modulen in einzelne Slots (`GameCommand::SaveShipDesign`).
  - Unit-Tests für Slot-Kapazitäten, Energie-/Raumbudget und deterministische Kampfwert-Berechnung aus den bestückten Slots.
- **UI (`crates/moo-ui`):**
  - Grafische Blueprint-Ansicht des gewählten Schiffsrumpfs mit interaktivem Modul-Raster (farbcodierte Slot-Sockel direkt auf der Schiffssilhouette), Modul-Palette zum Einsetzen/Tauschen per Klick, Pixelart-Modul-Icons und Live-Vorschau von HP, Schild, Angriff, Geschwindigkeit & Baukosten (responsiv für Desktop & Mobile).

---

## [x] M61b: Kolonisierungs-Bestätigungsdialog (Schutz vor Fehlklicks)
**Status:** Erledigt
**Ziel:** Verhindern, dass ein versehentlicher Klick auf einen Planeten (z. B. im Heimatsystem bei vorhandenem Kolonieschiff im Orbit) sofort eine Kolonie gründet und das Kolonieschiff verbraucht.

- **UI (`crates/moo-ui/src/views/system_view.rs`, `system_panel.rs`, `app.rs`, `assets/i18n/{de,en}.json`):**
  - Klick auf einen unbesiedelten Planeten in der System-Ansicht (oder auf „Kolonisieren“) öffnet einen kompakten, klaren Bestätigungsdialog mit Planeten-Vorschau (Name, Biom, Größe, Mineralien, Besonderheit) und Hinweis, dass das Kolonieschiff dabei verbraucht wird.
  - Erst ein expliziter Klick auf **„Kolonisieren bestätigen“** sendet `GameCommand::ColonizePlanet`; **„Abbrechen“** oder `Escape` schließt den Dialog ohne Aktion.

---

## [x] M62: Bevölkerungsstufen & Konsumgüter-Bedürfnisse
**Status:** Erledigt
**Ziel:** Kolonisten steigen über 3 Schichten (*Pioniere -> Spezialisten -> Elite*) auf, verbrauchen passende Konsum- und Luxusgüter (*Bio-Nahrung*, *Medizin*, *Luxus-Kristalle*, *Holomatrizen*) und liefern bei voller Versorgung starke Moral-, Forschungs- und Steuerboni.

---

## [x] M63: Interstellare Handelsrouten & Frachter-Konvois
**Status:** Erledigt
**Ziel:** Eigener Handelsrouten-Manager, mit dem Spieler feste Warenrouten zwischen eigenen Kolonien (z. B. Minenwelt -> Industriewelt -> Kernwelt) inkl. zugewiesener Frachter, sichtbarer Konvois auf der Sternenkarte und automatischer Lagerbalance einrichten.

---

## [x] M64: 3-stufige Produktionsketten & planetare Rohstoffvorkommen
**Status:** Erledigt
**Ziel:** Ausbau von `assets/data/goods.json` auf echte 3-Stufen-Ketten (Rohstoff -> Zwischenprodukt -> High-Tech-/Luxusgut) sowie planetare Vorkommen (*Helium-3*, *Kristalladern*, *Exotische Sporen*, *Reiche Erzadern*) für echte Arbeitsteilung zwischen spezialisierten Kolonien.

---

## [x] M65: Konvoi-Eskorten, Piraten-Überfälle & Lieferverträge
**Status:** Erledigt
**Ziel:** Ungeschützte Handelsrouten können von Piraten oder Kriegsgegnern überfallen werden; eigene Kriegsschiffe lassen sich als Eskorte zuteilen; KI-Reiche bieten zeitlich begrenzte Lieferverträge gegen Credits & diplomatisches Vertrauen.

---

## [x] M66: Automatisches Waren-Kontor & Marktschwellen
**Status:** Erledigt
**Ziel:** Imperiums- und Kolonie-Lagerübersicht mit automatischen Kauf-/Verkaufs-Schwellenwerten („Verkaufe Überschuss über X“, „Kaufe nach unter Y“) für komfortablen galaktischen Handel.

---

## [x] M67: Imperiums-Ethiken, Regierungsformen & Dekrete
**Status:** Erledigt
**Ziel:** Wählbare politische Ausrichtungen beim Spielstart (*Forschungsfokus*, *Handelsrepublik*, *Expansionistisch*, *Pazifistisch*, *Kybernetisch*) sowie aktivierbare Imperiums-Edikte mit laufenden Kosten und strategischen Effekten.

---

## [x] M68: Traditionsbäume & Aufstiegspfade
**Status:** Erledigt
**Ziel:** Neue Ressource *Einfluss* schaltet Traditionsbäume (*Entdeckung*, *Wohlstand*, *Vorherrschaft*, *Harmonie*) frei; jeder abgeschlossene Baum gewährt einen mächtigen Aufstiegsvorteil (*Kybernetische Evolution*, *Psionisches Erwachen*, *Weltenformer*, *Megastruktur-Meister*).

---

## [x] M69: Tiefes Anführer-System (Traits, Spezialisierungen & Imperiums-Rat)
**Status:** Erledigt
**Ziel:** Anführer erhalten individuelle Charakter-Traits, wählbare Spezialisierungs-Zweige beim Level-Up, persönliche Story-Events, Alterung/Nachfolge sowie Minister-Posten im Imperiums-Rat (*Forschungsleiter*, *Handelsminister*, *Flottenadmiral*).

---

## [x] M70: Archäologische Ausgrabungsstätten & Relikt-Tresor
**Status:** Erledigt
**Ziel:** Entdeckte Systeme enthalten mehrstufige Ausgrabungsstätten, die über mehrere Runden erforscht werden, Kapitel für Kapitel eine antike Geschichte erzählen und am Ende mächtige **Relikte** (passiver + aktivierbarer Bonus) freischalten.

---

## [x] M71: Wissenschaftsschiffe & Trümmerfeld-Bergung
**Status:** Erledigt
**Ziel:** Eigene Forschungsschiff-Klasse zum gezielten Scannen gefährlicher Anomalien sowie zum Bergen von Raumschlacht-Trümmern für direkten Forschungsfortschritt.

---

## [x] M72: Innere Politik & Fraktionen
**Status:** Erledigt
**Ziel:** Politische Interessengruppen im eigenen Imperium (*Handelsgilde*, *Akademie*, *Flottenkommando*, *Ökologen*), deren Zufriedenheit von Entscheidungen, Steuern und Kriegen abhängt und zusätzlichen *Einfluss* oder Unruhe erzeugt.

---

## [x] M73: Galaktische Gemeinschaft & Resolutionen
**Status:** Erledigt
**Ziel:** Ausbau des Galaktischen Rats mit abstimmbaren galaxisweiten Gesetzen (*Freihandelszone*, *Wissenschafts-Charta*, *Flottenbegrenzung*, *Krisen-Mobilmachung*) und gemeinsamen Föderations-Flotten.

---

## [x] M74: Mid-Game-Krisen & Erwachende Vorläufer-Reiche
**Status:** Erledigt
**Ziel:** Stagnierende, uralte Vorläufer-Reiche mit Spitzen-Technologie sowie dynamische Mid-Game-Herausforderungen (*Korsaren-Khanat*, *Subraum-Sturm*, *KI-Rebellion*).

---

## [x] M75: Erweiterte Megastrukturen & Orbital-Habitate
**Status:** Erledigt
**Ziel:** Weitere Großprojekte neben der Dyson-Sphäre (*Ringwelt-Sektor*, *Forschungs-Nexus*, *Sprungtor-Netzwerk*, *Orbital-Habitat* über unbewohnbaren Planeten).

---

## [x] M76: Adaptiver WebAudio-Soundtrack & Kampf-Sounddesign
**Status:** Erledigt
**Ziel:** Stimmungsabhängige prozedurale Klangwelten (Frieden, Erkundung, Krieg) plus dezente Sci-Fi-UI-, Laser-, Torpedo- und Event-Sounds.

---

## [x] M77: Ultra-Galaxien (3 neue Mega-Größen bis 1.000 Systeme)
**Status:** Erledigt
**Ziel:** Drei zusätzliche gigantische Galaxie-Größen oberhalb von *Galaktisch (180)* für epische Langzeit-Kampagnen bis zu **1.000 Sternensystemen**.

- **Core (`crates/moo-core/src/config.rs`, `galaxy.rs`):**
  - `MAX_SYSTEM_COUNT` auf `1000` anheben und 3 neue `GalaxySize`-Stufen einführen: *Supercluster (320)*, *Quadrant (550)* und *Universum (1.000)*.
  - Performante, deterministische Sternen- & Hyperraum-Generierung sowie erweiterte eindeutige Sternennamen für bis zu 1.000 Systeme + Unit-Tests.
- **UI (`crates/moo-ui/src/views/starmap.rs`, `menu.rs`, `i18n`):**
  - Erweiterter Zoom-Bereich (`MIN_ZOOM = 0.04`), flüssiges Viewport-Culling und DE/EN-Übersetzungen für die 3 neuen Größen.

---

## [x] M78: Organische Gebäude-Platzierung im Planeten-Panorama
**Status:** Erledigt
**Ziel:** Gebäude werden nicht mehr einfach nur unten in einer starren Reihe aufgereiht, sondern landschafts- und kontextgerecht in das Planeten-Panorama eingebettet (z. B. Orbit-Strukturen wie *Sternenbasis* & *Orbitalwerft* am Himmel/Orbit, Forschung & Monumente auf Anhöhen/Horizont, Industrie & Farmen in passenden Tiefenebenen mit perspektivischer Skalierung und Boden-Schatten).

- **UI (`crates/moo-ui/src/views/planet_screen.rs`):**
  - Ersetzen des starren 2-Reihen-Bodenrasters durch definierte, überlappungsfreie Ankerpunkte pro Gebäude-Kategorie bzw. Ebene (Orbit/Himmel, Hintergrund-Horizont, Mittelgrund, Vordergrund) inkl. tiefenabhängiger Skalierung (kleiner im Hintergrund, größer im Vordergrund) und passendem Bodenschatten.
  - Unit-Test aktualisieren, damit weiterhin alle 16 Gebäude auf Desktop und Mobile sauber, überlappungsfrei und innerhalb der Panorama-Fläche platziert werden.

---

## [x] M79: Ausgebauter Forschungsbaum & visuelle Knoten-Baumstruktur
**Status:** Erledigt
**Ziel:** Deutlich tieferer, verzweigter Technologiebaum mit zusätzlichen Forschungszweigen, Stufen und Synergien sowie einer echten, visuell verbundenen Knoten-Baumstruktur statt einer einfachen flachen Liste.

- **Daten & Core (`assets/data/techs.ron`, `crates/moo-core/src/tech.rs`):**
  - Ausbau des Tech-Baums um weitere Forschungsstufen (Tier 4–6), klar getrennte Disziplinen (*Physik*, *Ingenieurwesen*, *Gesellschaft/Biologie*, *Wirtschaft/Logistik*) sowie echte Verzweigungen und optionale Quer-Voraussetzungen inkl. Zyklen- & Validierungs-Tests.
- **UI (`crates/moo-ui/src/views/tech_tree.rs`, `assets/i18n/{de,en}.json`):**
  - Echter grafischer Tech-Tree-Canvas mit horizontalen/vertikalen Tier-Spalten, gezeichneten Verbindungslinien (Pfeile/Kurven) zwischen Voraussetzungen und Folgetechnologien, farbcodiertem Status (*Erforscht*, *Aktiv*, *Verfügbar*, *Gesperrt*, *Übersprungen*), Zoom/Scroll sowie Detail-Tooltip für Freischaltungen (Gebäude, Waffen, Systeme, Boni).

---

## [x] M80: Parallele Forschungs-Disziplinen (3 gleichzeitige Slots)
**Status:** Erledigt
**Ziel:** Statt nur einer einzelnen Technologie laufen **3 Disziplinen parallel** (*Physik*, *Ingenieurwesen*, *Gesellschaft & Biologie*) mit eigener Forschungspunkt-Verteilung (Standard je 33 % oder per Gewichtung priorisierbar).

---

## [x] M81: Waffen- & Modul-Miniaturisierung
**Status:** Erledigt
**Ziel:** Höhere Forschungsstufen in *Waffen*, *Konstruktion* und *Energie* schrumpfen Platz- und Energiebedarf älterer Waffen/Subsysteme stufenweise (-15 % pro Tech-Tier-Vorsprung) und schalten **Waffen-Modifikationen** (*Schwer*, *Schnellfeuer*, *Schildbrechend*) im Schiffsdesigner frei.

---

## [x] M82: Seltene & Gefährliche Technologien
**Status:** Erledigt
**Ziel:** Besondere seltene (violett) und gefährliche (rot) Schlüsseltechnologien (z. B. *Raumzeit-Faltung*, *Bewusste KI-Matrix*, *Vakuum-Nullpunkt-Extraktor*), die über Anomalien, Relikte oder Ethiken freigeschaltet werden — mit enormen Boni, aber spürbarem Krisen-/Rebellionsrisiko.

---

## [x] M83: Sternenpfad- & Raum-Manipulation
**Status:** Erledigt
**Ziel:** Tiefes Forschungsnetz rund um das Galaxie-Gefüge: *Hyperraum-Kartierung* (deckt ferne Korridore auf), *Sternenpfad-Stabilisator* (erschafft neue Hyperraum-Verbindungen zwischen nahen Systemen), *Subraum-Blockierer* (verlangsamt feindliche Flotten) und *System-Tarnfeld*.

---

## [x] M84: Tiefes Planet- & Klima-Engineering
**Status:** Erledigt
**Ziel:** Mehrstufiger Umwelt- und Planeten-Zweig: *Atmosphären-Konverter*, *Künstliche Magnetosphäre* (gegen Strahlung), *Ökopolis-Ausbau* (Hochdichte-Metropole mit +8 Max-Pop) und *Gaia-Synthese* als Krönung.

---

## [x] M85: Exotische Spezial-Module & Flotten-Superwaffen
**Status:** Erledigt
**Ziel:** Game-Changer-Module im Schiffsdesigner: *Phasen-Tarnvorrichtung* (Erstschlag-Bonus), *Subraum-Teleporter* (Positionswahl im Taktikkampf), *Zeit-Dilatations-Feld* (zusätzliche Aktion), *Traktorstrahl* und *Orbital-Disruptor* für Titanen & Todessterne.

---

## [x] M86: Wiederholbare Endgame-Technologien
**Status:** Erledigt
**Ziel:** Nach Tier 6 schalten sich unendlich skalierende Endgame-Forschungen frei (*Verstärkte Panzerung I–X*, *Hochenergie-Optik I–X*, *Effiziente Verwaltung I–X*, *Langlebigkeits-Therapie I–X*), sodass Forschung auch im späten Lategame und in 1.000-Systeme-Galaxien dauerhaft wertvoll bleibt.

---

## [x] M87: Forschungs-Synergien, Durchbrüche & Reverse-Engineering
**Status:** Erledigt
**Ziel:** Kombinierte **Forschungs-Durchbrüche** beim Meistern verknüpfter Zweige, gezieltes **Reverse-Engineering** geborgener Feind-Trümmer (schaltet fremde Techs direkt frei) und interaktive **Tech-Pfad-Suche** im Knoten-Baum („Zeige kürzesten Weg zu *Ziel-Tech*“).

---

## [x] M88: Vollständige i18n-Bereinigung (Schiffs-, Flotten-, Kategorien- & Eigennamen)
**Status:** Erledigt
**Ziel:** Alle bisher hartcodierten deutschen Eigennamen und Labels (Start-Schiffsdesigns & Schiffsnamen wie *Aufklärer* / *Kolonieschiff*, Flottennamen, Tech-Kategorien im Forschungsbaum-Filter, KI-/Krisen-Namen) konsequent über i18n-Keys / IDs lokalisieren – inkl. automatisiertem Test gegen deutsche Rest-Strings im englischen UI.

---

## [x] M89: Größere & detailliertere Pixelart-Schiffsmodelle
**Status:** Erledigt
**Ziel:** Alle Schiffsrümpfe (Aufklärer, Fregatte, Zerstörer, Kreuzer, Schlachtschiff, Titan, Todesstern, Kolonieschiff, Truppentransporter, Wissenschaftsschiff) als deutlich größere, detailreiche Pixelart-Sprites mit markanten Silhouetten, Triebwerksglühen und größeren Render-Skalen im Schiffsdesigner, auf der Sternenkarte und in der 2D-Taktikschlacht neu gestalten.

---

## [x] M90: Rundenbeginn-Infofenster (Rundenbericht)
**Status:** Erledigt
**Ziel:** Kompaktes Übersichts-Fenster zu Beginn einer neuen Runde, sobald relevante Ereignisse eingetreten sind (fertiggestellte Gebäude, neue Schiffe, abgeschlossene Technologien, Terraforming/Ökopolis, fertige Megastrukturen, neue Krisen/Entdeckungen) – jeweils mit Direkt-Sprung-Button zur betroffenen Kolonie, Flotte oder Ansicht sowie optionalem Filter („Nur wichtige Meldungen“).

---

## [x] M91: Galaxie-Topologien (Spiral-Arme, Ring, Cluster & Kern)
**Status:** Erledigt
**Ziel:** Wählbare Galaxie-Formen beim Spielstart (*Elliptisch*, *2-Arm-Spirale*, *4-Arm-Spirale*, *Ring-Galaxie*, *Insel-Cluster*) für völlig unterschiedliche strategische Engpässe, Frontlinien und Sternenpfad-Netze.

---

## [x] M92: Besondere Sternentypen & Gefahren-Systeme
**Status:** Erledigt
**Ziel:** Besondere Sternentypen mit spürbaren Gefechts- und Wirtschaftsregeln: *Pulsare* (Schilde deaktiviert), *Schwarze Löcher* (erschwerter Rückzug, +4 Forschung), *Neutronensterne* (erhöhte Waffenreichweite) und *Ionen-Stürme* (verlangsamte Flotten), klar auf der Sternenkarte erkennbar.

---

## [x] M93: Kampagnen-Chronik, Galaxie-Zeitraffer & Sieges-Statistik
**Status:** Erledigt
**Ziel:** Interaktive Zeitraffer-Wiedergabe der galaktischen Gebietsausbreitung über alle Runden, Meilenstein-Chronik aller großen Schlachten, Koloniegründungen und Wunder sowie ausführliche Imperiums-Graphen im Archiv und am Spielende.

---

## [x] M94: Freies Umbenennen & Imperiums-Wappen-Editor
**Status:** Erledigt
**Ziel:** Systeme, Planeten, Kolonien, Flotten und Schiffe direkt im UI frei umbenennen sowie beim Spielstart ein eigenes Imperiums-Wappen (Symbol + Primär-/Sekundärfarbe) festlegen.

---

## [x] M95: KI-Persönlichkeiten, Adaptiver Schiffsbau & Balance-Pass
**Status:** Erledigt
**Ziel:** Ausgeprägte KI-Archetypen (*Expansionist*, *Technokrat*, *Handelsgilde*, *Eroberer*, *Diplomat*) mit eigenem Forschungs-, Flottenbau- und Diplomatie-Verhalten, **adaptiver Konter-Logik** (KI passt Schiffsdesigns an erkannte Gegner-Waffen/Schilde an), Anzeige der KI-Persönlichkeit im Diplomatie-Screen sowie Balance-/Performance-Check für 1.000-Systeme-Galaxien.

---

## [x] M96: Spielstand-Manager (Mehrere Slots, Autosave & Export/Import)
**Status:** Erledigt
**Ziel:** Mehrere benannte Speicherstände im Browser (`localStorage`), konfigurierbares automatisches Speichern alle *N* Runden sowie JSON-Download/-Upload zum Sichern, Teilen oder Übertragen von Kampagnen.

---

## [x] M97: Taktikkampf 2.0 (Schild-Quadranten, Ausrichtung, Flankieren & Terrain)
**Status:** Erledigt
**Ziel:** Erweiterung des 2D-Taktikkampfs um **4 Schild-Quadranten** (Front/Heck/Backbord/Steuerbord), Schiffs-Ausrichtung (`Facing` / `CombatRotate`) mit Flankier-Schaden, **Asteroidenfelder** (Deckung / Sichtlinie), Distanzabfall für Strahlenwaffen und eine Zugreihenfolge-Leiste oben im Gefechtsfenster.

---

## [x] M98: Waffen-Dynamik (Raketen-Projektile, Punktverteidigung, EMP & aktive Module)
**Status:** Erledigt
**Ziel:** **Raketen & Torpedos** als eigenständige Projektile über 1–3 Runden im Taktik-Feld, automatische **Punktverteidigung (PD)** gegen anfliegende Salven, **Ionen-/EMP-Debuffs** (Antrieb/Schilde lahmlegen), **aktive Spezialsystem-Buttons mit Cooldown** (Tarnung, Schild-Überladung, Reparatur-Drohnen, Subraum-Sprung) sowie Kampf-Effekt-Queue & Geschwindigkeitsregler (`1x / 2x / Instant`).

---

## [x] M99: Kolonie-Blockaden, Bombardement-Folgen & Belagerungs-Menü
**Status:** Erledigt
**Ziel:** Neues Kommando `BlockadeColony` (kappt Handelsrouten & Markt-Zugang der belagerten Kolonie + Blockade-Symbol auf der Sternenkarte), Risiko einer **Biom-Verschlechterung** bei schwerem Bombardement sowie ein dediziertes **Belagerungs-Menü** nach Orbit-Sieg (Blockieren / Bombardieren / Invasion) mit Garnisons- & Erfolgschancen-Vorschau.

---

## [x] M100: Schiffs-Veteranen-Ränge (XP) & Aktive Admiral-Fähigkeiten
**Status:** Erledigt
**Ziel:** Einzelne Schiffe sammeln Gefechts-XP und steigen in Rängen auf (*Rekrut → Veteran → Elite*) mit Rang-Abzeichen sowie Treffer-/Initiative-Boni; zugewiesene Flotten-Admiräle schalten 1–2 **aktive Kommando-Fähigkeiten** pro Taktikgefecht frei (z. B. *Fokusfeuer*, *Notfall-Schildboost*).

---

## [x] M101: Neutrale Weltraum-Wächter (Kristall-Entität & Leeren-Leviathan)
**Status:** Erledigt
**Ziel:** Zusätzliche einzigartige neutrale System-Wächter (*Kristall-Entität*, *Leeren-Leviathan*, *Antike Wächter-Drohne*) in 1–3 Hochwert-Systemen pro Galaxie mit eigenem Gefahren-Icon auf der Sternenkarte und exklusiven Belohnungen (Gaia-Planet, seltene Tech oder Rohstoff-Schatz).

---

## [x] M102: Konfigurierbare Krisen-Stärke, Punktesieg & Endlos-Weiterspielen
**Status:** Erledigt
**Ziel:** Konfigurierbare **Endgame-Krisen-Stärke & Start-Runde** (*Aus / Normal / Stark*) im Spielstart-Menü, optionaler **Punktesieg** mit Rundenlimit, **Siegpfad-Fortschrittsübersicht** im Topbar-Menü, Diplomatie-Bonus *„Gemeinsame Bedrohung“* während Krisen sowie eine **„Weiterspielen“-Option** nach dem Sieg-Screen.

---

## [x] M103: Audio-Lautstärke-Slider & persistente Audio-Einstellungen
**Status:** Erledigt
**Ziel:** Ergänzung des bestehenden WebAudio-Systems um einen **Lautstärke-Slider** in der Topbar sowie dauerhafte Persistierung von Mute-Status, Ambient-Status und Lautstärke im `eframe::Storage` / `localStorage`.

---

## [x] M104: Eigene Völker-Presets (Speichern/Laden/Löschen & Portrait-Wahl)
**Status:** Erledigt
**Ziel:** Ausbau des „Eigenes Volk“-Tabs um Portrait-Auswahl (`assets/sprites/races/`) sowie dauerhaftes Speichern, Laden und Löschen eigener Spezies-Presets im `eframe::Storage` / `localStorage`.

---

## [x] M105: Außenposten-Bau (`BuildOutpost`) & Treibstoff-Reichweiten-Overlay
**Status:** Erledigt
**Ziel:** Neues Kommando `BuildOutpost { fleet_id, system_id }` zum Errichten von Versorgungs-Außenposten an unbesiedelten Systemen (erweitert die Treibstoff-Reichweite) sowie ein umschaltbares Reichweiten-Kreis-Overlay auf der Sternenkarte.

---

## [x] M106: Strategische Ressourcen-Anforderungen & Karten-Icons
**Status:** Erledigt
**Ziel:** Verknüpfung von High-End-Waffen, Top-Gebäuden und Megastrukturen mit strategischen Ressourcen-Beständen (*Exotische Kristalle*, *Helium-3*, *Erz*, *Biomasse*) sowie kompakte Ressourcen-Icons direkt an erkundeten Systemen auf der Sternenkarte.

---

## [x] M107: Animierte Handelsrouten-Linien & Frachter-Konvois auf der Galaxiekarte
**Status:** Erledigt
**Ziel:** Umschaltbare Handelsrouten-Linien und animierte kleine Frachter-Konvoi-Icons entlang aktiver Handelsrouten auf der Sternenkarte inkl. Piraten-Warn-Indikator.

---

## [x] M108: Planeten-Cracker (`CrackPlanet`) & Zerbrochene Welten
**Status:** Erledigt
**Ziel:** Neues Kommando `CrackPlanet { system_id, planet_id }`, um unbewohnte tote Planeten permanent in ein extrem ergiebiges Asteroiden-Minenfeld (+Credits/+Erz pro Runde) zu zerlegen, inkl. eigener Darstellung in der System-Ansicht.

---

## [x] M109: Materie-Dekompressor (Schwarzes Loch) & Direkt-Sternentor-Routing
**Status:** Erledigt
**Ziel:** Neue Megastruktur **Materie-Dekompressor** (nur an Schwarzen Löchern baubar, liefert massive Legierungen/Erz) sowie direktes 1-Runden-Routing zwischen zwei eigenen aktiven Sprungtoren auf der Galaxiekarte.

---

## [x] M110: Pixelart-Megastrukturen in allen Baustufen (System-Ansicht & Karten-Badge)
**Status:** Erledigt
**Ziel:** Detaillierte `128×128`-Pixelart-Sprites für alle Megastrukturen in allen Baustufen (`<structure_id>_stage_<1..4>.png`), direkt und interaktiv geschichtet in der System-Ansicht gerendert, plus `16×16`-Badge auf der Galaxiekarte und 100-%-Abdeckungstest.

---

## [x] M111: 3-Stufige Exklusive Aufstiegspfade (Genetisch, Synthetisch, Psionisch)
**Status:** Erledigt
**Ziel:** Drei gegenseitig exklusive 3-Stufen-Aufstiegspfade (`ChooseAscensionPath`, `UnlockAscensionTier`): *Genetisch* (Bio-Wachstum & Pop), *Synthetisch* (Maschinen-Umwandlung ohne Nahrungsbedarf, +Produktion), *Psionisch* (+Spionage, +Initiative & Schleier-Boni) mit eigenem UI-Tab.

---

## [x] M112: Erfolge & Meilenstein-Archiv (Achievements)
**Status:** Erledigt
**Ziel:** 15+ dauerhaft im `localStorage` gespeicherte Erfolge (`assets/data/achievements.ron`, `evaluate_achievements`), dezentes Toast-Popup bei Freischaltung sowie eine Erfolgs-Übersicht im Hauptmenü.

---

## [x] M113: Headless-Balancing-Simulator & Automatisierte Telemetrie (`crates/moo-sim`)
**Status:** Erledigt
**Ziel:** Natives CLI-Crate `crates/moo-sim` (rein an `moo-core` gebunden, aus WASM-Build ausgeklammert), das hunderte deterministische KI-vs-KI-Partien parallelisiert (Full-Game-Sim, Combat-Arena-Sim & interaktiver `--step-json`-Modus) in Sekunden simuliert, Telemetrie-Reports (`balance_report.json` / `docs/BALANCE_REPORT.md` inkl. Fraktions-Winrates, Siegpfaden, Wirtschafts-Engpässen, Kampf-Meta, Dead-Content-Check & `--compare`-Diff) erzeugt, Balance-Zielkorridore in `docs/BALANCING.md` dokumentiert und über Determinismus- & 100-Partien-Stabilitäts-Tests abgesichert ist.

---

## [x] M114: Großer Gebäude-Ausbau, Umwelt-Mechanik & Reichs-Wunder
**Status:** Erledigt
**Ziel:** `assets/data/buildings.json` auf 50–60+ abwechslungsreiche Gebäude über alle Spielphasen ausbauen – mit echten Zielkonflikten (Energie, Umweltverschmutzung) und einzigartigen Reichs-Wundern.

- **Data (`assets/data/buildings.json` & `assets/i18n/{de,en}.json`):**
  - **Nahrung & Biologie:** Hydroponik-Turm, Algen-Bioreaktor, Wetterkontroll-Netzwerk, Klon-Klinik, Gen-Gärten, Biosphären-Kuppel.
  - **Industrie & Energie:** Geothermie-Kraftwerk, Fusionsreaktor, Antimaterie-Kraftwerk, Automatisierte Gießerei, Nano-Montagehalle, Roboter-Fertigung, Gravitations-Schmiede, Orbitaler Weltraumlift.
  - **Forschung, Wirtschaft & Moral:** Tiefenraum-Observatorium, Quanten-Rechenzentrum, Holo-Universität, Xeno-Archiv, Galaktische Börse, Vergnügungs-Kuppel, Medien-Zentrum, Verwaltungs-Zitadelle.
  - **Verteidigung & Logistik:** Tiefenraum-Sensorarray, Subraum-Störsender (verlangsamt feindliche Flotten), Planetare Flak-Batterie, Bunker-Netzwerk, Großwerft (erhöht Baugeschwindigkeit für Großkampfschiffe).
  - **Reichs-Wunder (`unique_per_empire: true`):** 6–8 mächtige Unikate (z. B. *Galaktische Zentralbank*, *Große Akademie*, *Quanten-Archiv*, *Schild-Zitadelle*), die pro Reich nur einmal gebaut werden dürfen.
- **Core (`crates/moo-core`):**
  - **Umweltverschmutzung (Pollution):** Schwere Industrie-Gebäude erzeugen Verschmutzung; übersteigt sie das Planeten-Limit, sinken Nahrungs-Output und Moral (Gegenmaßnahmen: *Öko-Filter*, *Kern-Abfallentsorgung*, *Atmosphären-Reiniger*).
  - **Energie-Bilanz pro Kolonie:** High-Tech-Gebäude verbrauchen Energie; bei Energiedefizit arbeiten sie mit reduzierter Effizienz.
  - Validierung für `unique_per_empire` und `unique_per_galaxy` in der Bauschleife; Unit-Tests für Verschmutzungs-Malus, Energiedefizit und Wunder-Limit.
- **UI & Pixelart (`crates/moo-ui` & `assets/sprites/buildings/`):**
  - Jedes neue Gebäude erhält ein eigenes `32x32`- (bzw. `48x48`- für Wunder) Pixelart-Sprite (100 % Abdeckung durch den bestehenden Asset-Test aus M14a).
  - Kategorie-Filter im Bau-Menü (*Alle, Nahrung, Industrie, Forschung, Verteidigung, Wunder*) + Anzeige für Energie- und Umwelt-Bilanz im Planeten-Screen.

---

## [x] M115: Tiefer Forschungsbaum (8 Zweige, „1 aus 3“-Dilemmata & Endgame-Techs)
**Status:** Erledigt
**Ziel:** Ausbau von `assets/data/tech.json` auf 80–100+ Technologien mit spürbaren strategischen Entscheidungen, wiederholbaren Late-Game-Techs und gefährlichen Technologien.

- **Data (`assets/data/tech.json` & `assets/i18n/{de,en}.json`):**
  - **8 klassische Sci-Fi-Zweige** über je 10 Stufen: *Konstruktion, Energie, Physik, Biologie, Informatik, Soziologie, Antrieb & Raumfahrt, Waffen & Panzerung*.
  - **„1 aus 3“-Gruppen (MoO2-Kernmechanik):** Auf jeder Stufe wählt der Spieler 1 von 2–3 Technologien; die übrigen werden gesperrt (Ausnahme: Spezies-Trait *Kreativ*, Diplomatie-Tausch M21 oder Spionage-Diebstahl M21).
  - **Wiederholbare Endgame-Techs (ab Stufe 10):** Endlos erforschbare Upgrades (*+5 % Strahlenwaffen*, *+5 % Raketenschaden*, *+5 % Schildkapazität*, *+5 % Industrie*, *+5 % Verwaltungslimit*), damit Forschung im Late-Game relevant bleibt.
  - **Gefährliche Technologien:** 3–4 extrem starke High-End-Techs (z. B. *Ungebundene KI-Kerne*, *Subraum-Riss-Antrieb*), markiert mit `dangerous: true`, die das Risiko und den Zeitpunkt der Endgame-Krise (M23) beeinflussen.
- **Core (`crates/moo-core`):**
  - Erweiterung der Tech-Logik um exklusive Wahl-Gruppen, `repeatable`-Counter, Tech-Freischaltung per Handel/Spionage und Krisen-Risiko-Modifikator.
  - Unit-Tests für „1 aus 3“-Sperrlogik, Kreativ-Ausnahme, Repeatable-Skalierung und fehlende/zyklische Abhängigkeiten im Techtree.
- **UI (`crates/moo-ui`):**
  - Übersichtlicher, zoom-/scrollbarer Techtree mit Farbcodierung (Erforscht, Verfügbar, Gesperrt durch Wahl, Gefährlich-Warnung) und Such-/Filterfunktion (auch auf Mobile nutzbar).

---

## [x] M116: Waffen-, Modifikator- & Schiffsmodul-Arsenal
**Status:** Erledigt
**Ziel:** Massiver Ausbau des Schiffsdesigners (M11) und Taktikkampfs (M16/M17) durch Waffen-Modifikationen, neue Waffengattungen, Träger-Hangars und Großkampfschiffe.

- **Data (`assets/data/weapons.json` & `assets/data/ship_modules.json`):**
  - **Neue Waffengattungen:** Kinetische Railguns/Massebeschleuniger (stark gegen Panzerung, schwach gegen Schilde), Plasmawerfer, Tachyon-Lanzen (hohe Reichweite), Schwarm-Raketen (überlasten Punktverteidigung), Raumminen, **Enter-Kapseln** (ermöglichen das Kapern geschwächter Schiffe).
  - **Waffen-Modifikationen (MoO2-System):** Jede Waffe lässt sich im Designer mit Tech-Upgrades anpassen (*Schwerer Lauf* für Reichweite/Schaden, *Punktverteidigung*, *Autofeuer*, *Schilddurchdringend*, *Kontinuierlicher Strahl*) – jeweils mit angepasstem Platz- und Kostenfaktor.
  - **Neue Spezialsysteme:** Träger-Hangars (starten Jäger/Bomber auf dem Hex-Feld), Traktorstrahl (hält Gegner fest), Phasen-Tarnung, Reparatur-Naniten, Flotten-Kommandokern (Aura-Buff für benachbarte Schiffe).
  - **Komplette Rumpf-Leiter:** Korvette → Fregatte → Zerstörer → Kreuzer → Schlachtschiff → **Titan** (Flaggschiff mit zentraler Superwaffe).
- **Core (`crates/moo-core`):**
  - Berechnung der modifizierten Waffenwerte im Schiffsdesigner; Integration von Jäger-/Bomber-Staffeln, Enter-Aktionen und Aura-Buffs im `CombatState` (M16/M17).
  - Unit-Tests für Modifikator-Mathematik, Kaper-Bedingungen, Hangar-Staffeln und Titan-Limits.
- **UI (`crates/moo-ui`):**
  - Modifikator-Checkboxen direkt pro Waffen-Slot im Schiffsdesigner mit Live-Vorschau von Platz, DPS und Baukosten; eigene Pixelart-Sprites für neue Schiffsklassen und Jäger-Staffeln.

---

## [x] M117: Tiefere Anno-Produktionsketten, Kolonie-Edikte & Reichs-Politiken
**Status:** Erledigt
**Ziel:** Wirtschaft und Verwaltung gewinnen durch mehrstufige Güterketten und aktive politische Verordnungen deutlich an taktischer Tiefe.

- **Data (`assets/data/goods.json` & `assets/data/edicts.json`):**
  - **3-stufige Produktionsketten:** Rohstoffe (*Erz, Gas, Bio-Masse*) → Zwischenprodukte (*Legierungen, Silizium-Wafer, Chemikalien*) → High-Tech- & Luxusgüter (*Quantenchips, Supraleiter, Luxus-Nahrung, Holo-Elektronik*).
  - **Kolonie-Edikte & Reichs-Politiken:** 12–15 aktive Verordnungen mit klaren Vor- und Nachteilen (z. B. *Kriegswirtschaft: +25 % Schiffsbau, -15 % Moral*; *Forschungs-Offensive: +20 % Forschung, +20 % Unterhalt*; *Freihandelszone*; *Umweltschutz-Pakt*; *Kriegsrecht*).
- **Core (`crates/moo-core`):**
  - High-Tech-Güter werden für Top-Gebäude (M114), Großkampfschiffe (M116) und hohe Bevölkerungs-Zufriedenheit (Wachstums- & Forschungsbonus) benötigt.
  - `GameCommand::ToggleColonyEdict` und `SetEmpirePolicy` mit Cooldown gegen ständiges Hin- und Herschalten.
  - Unit-Tests für mehrstufige Ketten-Verrechnung, Mangel-Effekte und Edikt-Modifikatoren.
- **UI (`crates/moo-ui`):**
  - Visuelle Produktionsketten-Ansicht im Handels-/Wirtschafts-Screen (Input → Fabrik → Output) sowie kompakter Edikte-Tab im Planeten- und Reichs-Screen.

---

## [x] M118: Antike Relikte & Galaktische Naturwunder
**Status:** Erledigt
**Ziel:** Belohnt Erkundung (M15/M20) mit einzigartigen, sammelbaren Artefakten und unvergesslichen Schlüssel-Systemen auf der Sternenkarte.

- **Data (`assets/data/relics.json` & `assets/data/wonders.json`):**
  - **10+ Antike Relikte:** Werden durch Anomalien, System-Wächter (M20) oder die Endgame-Krise (M23) erbeutet. Jedes Relikt bietet einen dauerhaften Passiv-Bonus und einen starken **Aktiv-Effekt mit Cooldown** (z. B. *Antiker Sternenkern: +50 % Energie für 10 Runden*, *Zeit-Kristall: Sofort-Fortschritt auf aktuelle Tech*).
  - **6+ Galaktische Naturwunder:** 1–2 pro Galaxie generiert (z. B. *Ewiger Nebel*, *Zerschmetterte Titanen-Welt*, *Kristall-Stern*, *Singulärer Nexus*) mit massiven System-Boni für den Besitzer.
- **Core (`crates/moo-core`):**
  - `RelicInventory` pro Spieler + `GameCommand::ActivateRelic { relic_id }` mit Cooldown-Tracking; Platzierung der Naturwunder im Galaxie-Generator.
  - Unit-Tests für Relikt-Aktivierung, Cooldowns, Besitzwechsel bei Eroberung eines Naturwunder-Systems und `serde`-Persistenz.
- **UI (`crates/moo-ui`):**
  - Relikt-Kammer im Reichs-Screen (mit Pixelart-Icons, Passiv-Text und Aktivieren-Button); auffällige Spezial-Marker für Galaktische Naturwunder auf der Sternenkarte und in der System-Ansicht.

---

## [x] M119: Flotten- & Schiffsübersicht als Grid View (MoO2-Stil)
**Status:** Erledigt
**Ziel:** Die bisherige Tab-Leiste pro Flotte/Schiff im Flotten-Inspektor durch eine übersichtliche, skalierbare Kachel-Ansicht (Grid View) ersetzen, die auch bei großen Flotten (20+ Schiffe) komfortabel bedienbar bleibt.

- **Core (`crates/moo-core` – nur falls noch nicht vorhanden):**
  - Sicherstellen, dass Flotten-Befehle für Mehrfachauswahl bzw. Flotten-Management existieren: `SplitFleet` (einzelne Schiffe abspalten), `MergeFleets` (Flotten im selben System zusammenlegen) und `ScrapShips` (mehrere ausgewählte Schiffe verschrotten).
  - Unit-Tests für Split/Merge-Validierung (nur im selben System) und `serde`-Konsistenz.
- **UI (`crates/moo-ui` – Umbau Flotten-Inspektor):**
  - **Oberer Filter- & Aktionsbalken:**
    - Filter-Chips statt einzelner Flotten-Tabs: *Alle Schiffe*, *Im aktuellen System*, *Im Flug*, *Untätig* sowie Sortierung (nach System, Schiffsklasse, Kampfkraft, HP).
    - Kompakte Reichs-Kennzahlen: Gesamtanzahl Schiffe, Flottenlimit/Kommandopunkte und Unterhalt.
  - **Kachel-Raster (Responsive Grid View):**
    - Alle passenden Schiffe werden in einem scrollbaren Kachel-Raster dargestellt (Desktop: 4–6 Spalten, Mobile: 2–3 Spalten).
    - Inhalt pro Schiffs-Kachel:
      - Pixelart-Schiffssprite (`TextureOptions::NEAREST`), Schiffsname & Klasse.
      - Kompakte HP-Leiste, Rang-Abzeichen (z. B. *Rekrut / Veteran / Elite*) und Standort- bzw. Flugziel-Badge (z. B. *Orbit Sol* oder *→ Alpha Centauri (2 R)*).
      - Optische Hervorhebung bei Auswahl (heller Rahmen); Klick wählt ein Schiff aus, `Shift`/Toggle-Klick erlaubt Mehrfachauswahl (auch per Touch auf Mobile via „Auswahl-Modus“).
  - **Detail- & Befehls-Panel (rechts oder unten fixiert):**
    - Zeigt für das aktuell fokussierte Schiff bzw. die gewählte Gruppe alle Detailwerte (HP, Angriff, Schilde, Panzerung, Tempo, Waffenliste, ggf. zugewiesener Admiral).
    - Direkte Aktions-Buttons für die aktuelle Auswahl: *Bewegen*, *Auto-Erkunden*, *Umbenennen*, *Flotte teilen / zusammenlegen* und *Verschrotten* (mit Sicherheitsabfrage bei mehreren Schiffen).
  - Alle neuen Filter-, Sortier- und Button-Texte in `assets/i18n/{de,en}.json` ergänzen.
- **Akzeptanzkriterium:** Statt einzelner Tabs pro Flotte erscheinen alle Schiffe übersichtlich im Grid View; Mehrfachauswahl, Bewegen, Zusammenlegen/Teilen und Verschrotten funktionieren flüssig auf Desktop und Mobile (`cargo check --target wasm32-unknown-unknown` & `cargo test --workspace` grün).

---

## [x] M120: Interaktiver 2D-Taktikkampf (MoO2-Stil)
**Status:** Erledigt
**Ziel:** Statt nur einen textbasierten Kampfbericht anzuzeigen, öffnet sich bei einem Flottentreffen eine interaktive 2D-Weltraum-Arena, in der Schiffe rundenbasiert über das Spielfeld gesteuert, ausgerichtet und Waffen gezielt abgefeuert werden.

- **Core (`crates/moo-core`):**
  - **2D-Gefechts-Engine (`CombatState`):**
    - 2D-Spielfeld (klassisches MoO2-Raster, z. B. 20×14 Felder) mit deterministischer Logik und vollständiger `serde`-Persistenz (Browser-Reload mitten im Gefecht bleibt erhalten).
    - **Aufstellung:** Angreifer links, Verteidiger rechts; bei Kämpfen um eine Kolonie stehen Planet und ggf. Sternenbasis/Orbitalgeschütze auf der Verteidigerseite. Zufällige Asteroidenfelder als Deckung/Hindernisse.
    - **Zugreihenfolge & Bewegung:** Initiative nach Antrieb/Computer; jedes Schiff hat Bewegungspunkte (MP), eine Blickrichtung (8 Richtungen) und 4 Schild-Quadranten (Front, Heck, Backbord, Steuerbord).
    - **Waffen & Feuerkontrolle:** Einzelne Waffengruppen an-/abschaltbar, Reichweiten-Abzug für Strahlenwaffen, Raketen/Torpedos als eigene 2D-Projektile auf dem Feld, Punktverteidigung gegen anfliegende Raketen.
    - **Aktionen (`CombatCommand`):** `MoveTo(x, y)`, `FireWeapon { target_id, weapon_slots }`, `Wait` (Zug ans Rundenende schieben), `Done` (Zug beenden), `Retreat` (Flucht nach X Runden), `ToggleAutoCombat`.
  - **KI-Steuerung im 2D-Kampf:** Deterministische Taktik-KI für feindliche Schiffe (und den Auto-Kampf-Modus), die optimale Waffenreichweite sucht, beschädigte Schildseiten wegdreht und Fokusfeuer nutzt.
  - Unit-Tests: 2D-Pfadfindung um Asteroiden, Schild-Quadranten-Berechnung, Reichweiten-Modifikator, Flucht-Logik, Auto-Kampf-Abschluss und `serde`-Roundtrip.
- **UI (`crates/moo-ui` – neue `View::TacticalCombat`):**
  - **2D-Arena (`egui::Painter` + Pixelart-Sprites):**
    - Sternenhintergrund mit optionalem Nebel/Planeten-Hintergrund, feines ein-/ausblendbares 2D-Raster.
    - Alle Schiffe als gedrehte Pixelart-Sprites (`TextureOptions::NEAREST`) mit kompakter HP-/Schild-Anzeige und Hervorhebung des aktuell aktiven Schiffs.
    - **Interaktive Vorschau:** Hover über ein Feld zeigt die Bewegungsroute und verbleibende MP; Hover über ein feindliches Schiff zeigt Trefferchance, Distanz und erwarteten Schaden.
  - **2D-Kampf-Animationen:**
    - Fließende Schiffsbewegung von Feld zu Feld, leuchtende Laser-/Plasmastrahlen, fliegende Raketen mit Rauchspur, aufblitzende Schildkuppeln, Pixel-Explosionen und aufsteigende Schadenszahlen.
    - Geschwindigkeits-Toggle (`1x / 2x / Instant`).
  - **MoO2-HUD am unteren Rand:**
    - *Links:* Ausgewähltes Schiff (Sprite, HP, 4-Quadranten-Schildgrafik, MP).
    - *Mitte:* Anklickbare Waffen- & Spezialsystem-Buttons (mit Munitions-/Cooldown-Anzeige).
    - *Rechts:* Befehle *Warten*, *Fertig*, *Auto*, *Rückzug* sowie die Initiative-Leiste oben.
  - **Nach dem Gefecht:** Der bestehende Kampfbericht dient als kompakte Abschluss-Zusammenfassung (Sieger, Verluste, gewonnene XP) statt als einziger Kampf-Screen.
  - Alle neuen Kampf-Labels und Tooltips in `assets/i18n/{de,en}.json`; Touch-Steuerung (Tap zum Bewegen/Feuern, Pinch-Zoom) für Mobile.
- **Akzeptanzkriterium:** Bei einem Flottentreffen startet das 2D-Gefecht direkt auf der Weltraum-Karte; Schiffe lassen sich sichtbar bewegen, drehen und feuern animierte Salven ab; „Auto“ übernimmt jederzeit nahtlos bis zum Abschluss-Kampfbericht (`cargo test --workspace` & `cargo check --target wasm32-unknown-unknown` grün).

---

## [x] M121: Rework Planeten-Screen mit separatem Gebäude- & Schiffs-Baumenü
**Status:** Erledigt
**Ziel:** Der Planeten-Screen wird optisch aufgeräumt (mehr Raum für das Pixelart-Panorama samt gebauter Gebäude), während Bauen von Gebäuden und Schiffen in zwei eigene, übersichtliche Spezial-Menüs ausgelagert wird.

- **Core (`crates/moo-core` – nur falls noch nicht vollständig vorhanden):**
  - Sicherstellen, dass die Kolonie-Bauschleife alle Projekttypen sauber trägt (`BuildQueueItem::Building`, `BuildQueueItem::ShipDesign`, `BuildQueueItem::RepeatProject` wie *Wohlstand* / *Forschung*).
  - Commands für Bauschleifen-Komfort: `EnqueueBuildItem`, `CancelBuildQueueItem { index }`, `ReorderBuildQueue { from, to }`, `BuyoutCurrentBuild` (Sofortkauf mit Credits) und `DemolishBuilding`.
  - Helper-Funktionen für die UI, die pro Kolonie sauber getrennt zurückgeben:
    1. alle baubaren/gesperrten Gebäude inkl. Begründung (bereits gebaut, Tech fehlt, Limit erreicht),
    2. alle baubaren Schiffsentwürfe (Standard- & eigene Designs aus M11) inkl. Bauzeit auf dieser Kolonie und Werft-Anforderungen.
  - Unit-Tests für gemischte Bauschleifen, Reihenfolge-Änderung, Sofortkauf-Kosten und Abbruch ohne Verlust-Bugs.
- **UI (`crates/moo-ui` – Umbau `View::Colony`):**
  - **1. Aufgeräumter Planeten-Hauptscreen:**
    - **Kopfzeile:** Planetenname, Biom, Größe, Schwerkraft, Moral sowie Netto-Ertrag pro Runde (Nahrung, Produktion, Forschung, Credits, ggf. Energie/Umwelt).
    - **Großes Pixelart-Panorama im Zentrum:** Mehr sichtbare Baufläche, auf der bereits errichtete Gebäude als Pixelart-Sprites dargestellt werden; Hover zeigt Gebäude-Tooltip (Effekt & Unterhalt), Klick erlaubt optionalen Abriss (mit Bestätigung).
    - **Kompakte Steuerleiste (unten/seitlich):**
      - Bevölkerung & Arbeiter-Verteilung (Nahrung / Industrie / Forschung) mit schnellen `+/-`-Steuerungen (inkl. Gouverneur-Fokus-Slot).
      - Bauschleife: Aktuelles Projekt mit Sprite, Fortschrittsbalken, Restrunden, Sofortkauf-Button sowie kompakte Warteschlange (Hoch/Runter/Entfernen).
      - Zwei klare Haupt-Buttons direkt an der Bauschleife: **„Gebäude bauen“** und **„Schiffe bauen“** (plus schneller Wechsel zu Dauerprojekten wie *Handelsgüter* / *Forschung*).
  - **2. Separates Gebäude-Baumenü (Overlay / Modal):**
    - Kategorie-Filter (*Alle, Nahrung, Industrie, Forschung, Wirtschaft, Verteidigung, Wunder*) + Toggle „Bereits gebaute ausblenden“.
    - Karten- oder Listenansicht mit Pixelart-Sprite (`NEAREST`), Name, Produktionskosten, berechneter Bauzeit in Runden, Unterhalt (Credits/Energie) und kompakten Effekt-Icons.
    - Klick fügt das Gebäude direkt an die Bauschleife an (optional `Shift`-Klick / Button für „An Position 1 setzen“); aktuell nicht baubare Gebäude zeigen klar den Grund (z. B. fehlende Ressource).
  - **3. Separates Schiffs-Baumenü / Werft-Menü (Overlay / Modal):**
    - Filter nach Typ (*Alle, Zivil, Eskorte, Großkampfschiff*) mit allen verfügbaren Standard-Schiffen und eigenen Entwürfen aus dem Schiffsdesigner.
    - Zeigt pro Schiff: Pixelart-Sprite, Klasse, Kernwerte (HP, Angriff, Schilde, Panzerung, Tempo), Baukosten, Bauzeit in Runden und ggf. strategische Ressourcen.
    - Direkter „+1“ / „+5“-Button für die Bauschleife sowie ein Absprung-Button „Schiffsdesigner öffnen“.
    - Klare Kennzeichnung, falls für größere Rümpfe noch eine Raumwerft auf der Kolonie fehlt.
  - **Mobile & Lokalisierung:**
    - Beide Baumenüs sind auf schmalen Bildschirmen als sauber scrollbare Fullscreen-/Sheet-Overlays bedienbar; alle neuen Labels und Filter in `assets/i18n/{de,en}.json`.
- **Akzeptanzkriterium:** Der Planeten-Screen wirkt luftig und zeigt gebaute Gebäude prominent auf der Oberfläche; Gebäude und Schiffe werden über zwei getrennte, filterbare Baumenüs in dieselbe Bauschleife eingereiht und korrekt fertiggestellt (`cargo test --workspace` & `cargo check --target wasm32-unknown-unknown` grün).

---

## [x] M122: Modernisierung & ausgewogenes Dashboard-Layout für den Planeten-Screen
**Status:** Erledigt
**Ziel:** Das Ungleichgewicht im Planeten-Screen nach der Auslagerung der Baumenüs (M121) beseitigen – keine leere rechte Spalte und kein unnötiges Scrollen auf der linken Seite – sowie das gesamte Fenster optisch modernisieren.

- **UI (`crates/moo-ui` – `planet_screen.rs`):**
  - **Moderne KPI-Badge-Leiste in der Kopfzeile:** Nahrung, Produktion, Forschung, Credits, Moral, Energie und Umwelt als klar gerahmte, farbcodierte Stat-Pills statt unruhiger Trennstrich-Zeilen.
  - **Ausgewogenes 2-Spalten-Dashboard (Desktop):**
    - *Linke Spalte:* Kompakte Bevölkerungs- & Arbeiter-Karte (inkl. Gouverneur/Auto-Build & Sammelpunkt).
    - *Rechte Spalte:* Bauschleifen-Karte (inkl. prominenter „+ Gebäude bauen“ / „+ Schiffe bauen“-Buttons ohne fehlende Emoji-Glyphen, Reorder & Dauerprojekte), darunter eine eigene, modern gerahmte **Kolonie-Edikte-Karte** mit aktiven Toggle-Chips und Cooldown-Anzeige sowie die **Errichteten Gebäude** als kompaktes **2-Spalten-Kachel-Grid** mit Pixelart-Sprites und Hover-Details statt einer langen vertikalen Liste.
  - **Modernes Karten-Styling:** Einheitliche abgerundete Karten-Frames (`corner_radius`), dezente Akzentrahmen, saubere Abstände und klar strukturierte Überschriften auf Desktop und Mobile.
- **Akzeptanzkriterium:** Linke und rechte Spalte unter dem Planeten-Panorama sind optisch ausgewogen, alle KPIs und gebauten Strukturen auf einen Blick lesbar, und `cargo test --workspace`, `cargo check --target wasm32-unknown-unknown` & `cargo clippy --workspace --all-targets -- -D warnings` laufen ohne Fehler durch.

---

## [x] M123: Überarbeitete Pixelart-Völkerporträts (Nano Banana)
**Status:** Erledigt
**Ziel:** Alle 8 bisherigen, stark vereinfachten Völkerporträts (`assets/sprites/races/*.png`) durch ausdrucksstarke, stilistisch einheitliche Retro-Sci-Fi-Pixelart-Porträts ersetzen – detailliert und charaktervoll im 16/32-Bit-Stil (nicht zu realistisch, aber deutlich hochwertiger als die bisherigen Platzhalter).

- **Assets (`assets/sprites/races/*.png`):**
  - Neugenerierung aller 8 Fraktionsporträts (1:1 zu `assets/data/races.ron`) im einheitlichen Retro-Sci-Fi-Pixelart-Stil mit Nano Banana:
    - `terrans.png` (Terranische Föderation – anpassungsfähige Händler & Entdecker)
    - `aetherians.png` (Ätherianisches Konklave – leuchtende, hochintelligente Denker)
    - `torvaks.png` (Torvak-Klan – gepanzerte Krieger & Baumeister)
    - `virex.png` (Virex-Brut – reptilische Zivilisation mit unterirdischen Megastädten)
    - `xylar.png` (Xylar-Schwarm – insektoider Schwarm mit Chitinpanzer)
    - `umbrans.png` (Umbran-Syndikat – geheimnisvolle Schatten- & Spionagemeister)
    - `nyxari.png` (Nyxari-Jägerbund – furchtlose, scharfsinnige Jäger)
    - `altair.png` (Altair-Hegemonie – pragmatische Sternenbaumeister)
  - Einheitliche Aufbereitung als scharfe `96x96`-Pixelart-PNGs (`TextureOptions::NEAREST`, kompakte Dateigröße für WASM, 100% eigene Designs ohne geschützte Fremd-IP).
- **Akzeptanzkriterium:** Alle 8 Porträts liegen als scharfe `96x96`-Pixelart-PNGs vor, passen stilistisch zueinander und alle Checks (`cargo test --workspace`, `cargo check --target wasm32-unknown-unknown`, `cargo clippy --workspace --all-targets -- -D warnings`) laufen grün durch.

---

## [x] M124: Modernisierung & 2-Spalten-Dashboard für den „Neues Spiel“-Screen
**Status:** Erledigt
**Ziel:** Die bisherige, lange einspaltige Konfigurationsliste im „Neues Spiel“-Screen durch ein modernes, zentriertes 2-Spalten-Dashboard mit thematisch sauber getrennten Karten ersetzen, sodass Galaxie-Regeln und Imperiums-Erstellung auf einen Blick (ohne unnötiges Scrollen auf Desktop) bedienbar sind.

- **UI (`crates/moo-ui` – `menu.rs`):**
  - **Thematisches 2-Spalten-Layout (Desktop, max. ~980 px zentriert; Mobile einspaltig):**
    - *Linke Karte („Galaxie & Spielregeln“):* Galaxie-Größe, Galaxie-Form, Spieleranzahl, Schwierigkeitsgrad (inkl. Start-Credits), Endgame-Krise, Hyperraum-Korridore und Galaxie-Seed logisch vereint.
    - *Rechte Karte („Dein Imperium“):* Volk & Spezies-Traits prominent oben mit vergrößertem `96×96`-Pixelart-Porträt und klar strukturierten Trait-Badges, darunter Imperiums-Wappen (große Vorschau + `44×44` Bevel-Buttons + Farbwahl) sowie Imperiums-Ethik & Ausrichtung.
  - **Einheitliches modernes Karten-Styling:** Abgerundete Karten-Frames, Cyan-Sektionsüberschriften, dezente Trennlinien und klare visuelle Hierarchie.
  - **Kompakte Fußzeile:** `Zurück`-Button links, Live-Zusammenfassung der gewählten Konfiguration in der Mitte (Desktop) und prominenter `Spiel starten`-Button rechts.
- **Lokalisierung (`assets/i18n/{de,en}.json`):** Neue Sektions-Titel für beide Setup-Karten ergänzen.
- **Akzeptanzkriterium:** Der „Neues Spiel“-Screen wirkt aufgeräumt, modern und zentriert; Galaxie- und Imperiums-Optionen sind sauber getrennt und alle Pflicht-Checks (`cargo test --workspace`, `cargo check --target wasm32-unknown-unknown`, `cargo clippy --workspace --all-targets -- -D warnings`) laufen ohne Fehler durch.

---

## [x] M125: Erweiterte Mehrsprachigkeit (Spanisch, Portugiesisch, Italienisch, Französisch)
**Status:** Erledigt
**Ziel:** Orion 4X neben Deutsch und Englisch vollständig auf **Spanisch (`ES`)**, **Portugiesisch (`PT`)**, **Italienisch (`IT`)** und **Französisch (`FR`)** spielbar machen – inklusive vollständiger Schlüssel-Parität, Sprachumschalter auf allen Menüs/Leisten und automatischer Persistenz.

- **Assets (`assets/i18n/{es,pt,it,fr}.json`):**
  - Vollständige Übersetzung aller UI-, Tech-, Gebäude-, Flotten-, Event-, Diplomatie-, Kampf- und Relikt-Texte (100 % Schlüssel-Parität mit `de.json`/`en.json`, ohne geschützte Fremd-IP).
- **UI (`crates/moo-ui` – `i18n.rs`, `menu.rs`, `app.rs`):**
  - `Language`-Enum um `Es`, `Pt`, `It`, `Fr` (`Language::ALL`) erweitern, eingebettet per `include_str!` (WASM-sicher) mit Fallback auf Englisch.
  - Sprachauswahl im Hauptmenü, im „Neues Spiel“-Screen sowie in der In-Game-Topbar/Mobile-Menü für alle 6 Sprachen (`DE`, `EN`, `ES`, `PT`, `IT`, `FR`) zugänglich machen.
  - Unit-Tests in `i18n.rs` prüfen Parsebarkeit, vollständige Schlüssel-Parität und IP-Freiheit für alle 6 Sprachdateien.
- **Akzeptanzkriterium:** Alle 6 Sprachen lassen sich jederzeit umschalten, alle Keys sind in allen 6 Dateien identisch vorhanden und alle Pflicht-Checks laufen fehlerfrei durch.

---

## [x] M126: Spielstand-Import direkt vom Startscreen
**Status:** Erledigt
**Ziel:** Spieler können direkt vom Startscreen aus einen exportierten Spielstand (JSON-Datei im Browser oder eingefügter Spielstand-Text) importieren und ohne Umweg über ein neues Spiel sofort ab diesem Stand weiterspielen.

- **UI (`crates/moo-ui` – `menu.rs`, `save_load.rs`, `app.rs`):**
  - Neuer Button **„Spielstand importieren“** direkt auf dem Startscreen unterhalb von „Neues Spiel“ / „Weiterspielen“.
  - Kompakter, zentrierter Import-Dialog auf dem Startscreen:
    - Browser/WASM: Direkt-Upload einer `.json`-Datei über den Dateiauswahl-Dialog (`trigger_browser_json_upload`).
    - Alle Plattformen: Mehrzeiliges Textfeld zum Einfügen eines kopierten Spielstands (JSON/RON) + Button **„Importieren & weiterspielen“**.
  - Validierung über `GameCommand::LoadGame` / `GameEngine::from_json`: Bei gültigem Spielstand wird dieser direkt geladen, als aktiver Spielstand persistiert und sofort auf die Galaxiekarte (`AppScreen::InGame`) gewechselt; bei fehlerhaftem Inhalt erscheint eine klare Fehlermeldung im Dialog.
  - Alle neuen Labels in allen 6 Sprachen (`assets/i18n/{de,en,es,pt,it,fr}.json`).
- **Akzeptanzkriterium:** Ein exportierter Spielstand lässt sich direkt vom Startscreen importieren und nahtlos weiterspielen; fehlerhafte Eingaben werden sauber abgefangen (`cargo test --workspace`, `cargo check --target wasm32-unknown-unknown`, `cargo clippy --workspace --all-targets -- -D warnings` grün).

---

## [ ] M127 (Optional): Flotten-Manager & Auto-Verstärkung (Stellaris-Stil)
**Status:** Offen (Optional)
**Ziel:** Große Flotten lassen sich über wiederverwendbare Vorlagen (Templates) planen und mit einem Klick automatisch über die schnellsten Werften nachbauen und zusammenführen.

- **Core (`crates/moo-core`):**
  - `FleetTemplate`-Struktur (Soll-Bestand pro `ShipDesignId`) verknüpft mit bestehenden oder neuen Flotten, vollständig `serde`-serialisierbar.
  - Neue Commands: `SetFleetTemplate { fleet_id, desired_ships }`, `ReinforceFleet { fleet_id }` und `UpgradeFleetShips { fleet_id }` (Umrüstung veralteter Designs auf neue Versionen an einer Werft).
  - **Verstärkungs-Logik:** Berechnet die Differenz zwischen Soll- und Ist-Bestand (inkl. bereits im Bau befindlicher Schiffe), verteilt die fehlenden Bauaufträge automatisch auf eigene Kolonien mit passender Werft (gewichtet nach Bauzeit + Flugdistanz) und markiert die Schiffe mit einem `reinforce_target_fleet_id`.
  - Nach Fertigstellung fliegen Verstärkungsschiffe automatisch zur Ziel-Flotte und verschmelzen dort selbstständig (unter Berücksichtigung von Treibstoff-Reichweite und Sternentoren).
  - Unit-Tests für Soll/Ist-Differenz, Werft-Verteilung, automatisches Zusammenführen und Abbruch, falls die Ziel-Flotte zwischenzeitlich zerstört wurde.
- **UI (`crates/moo-ui`):**
  - Neuer Tab „Flotten-Manager“ im Flotten-Screen: links Liste aller Flotten mit Ist/Soll-Anzeige (z. B. `7/10`), rechts Editor für die Ziel-Zusammensetzung (`+`/`-` pro Design).
  - Ein-Klick-Button **„Flotte verstärken“** inkl. Vorschau der Gesamtkosten und benötigten strategischen Ressourcen (M27) sowie Fortschrittsanzeige laufender Nachbauten.
  - Alle Labels in `assets/i18n/{de,en,es,pt,it,fr}.json`.
- **Akzeptanzkriterium:** Eine dezimierte Flotte wird per Klick auf „Verstärken“ über mehrere Werften automatisch nachgebaut und die neuen Schiffe finden selbstständig zur Hauptflotte (`cargo test --workspace` & `cargo check --target wasm32-unknown-unknown` grün).

---

## [x] M128: Reichs-Übersicht (Empire Ledger)
**Status:** Erledigt
**Ziel:** Eine zentrale, sortierbare Gesamt-Tabelle aller eigenen Kolonien, um große Reiche ohne ständiges Durchklicken einzelner Planeten effizient zu verwalten.

- **Core (`crates/moo-core`):**
  - Read-Only-Aggregations-Helper `EmpireLedgerSnapshot` mit allen relevanten Kennzahlen pro Kolonie (Name, Biom, Bevölkerung/Max, Netto-Nahrung, Produktion, Forschung, Credits, Energie, Umwelt, Moral, aktuelles Bauprojekt inkl. Restrunden, Gouverneur-Fokus).
  - Optionaler Sammel-Command `SetColonyGovernorFocus` direkt aus der Übersicht heraus.
- **UI (`crates/moo-ui` – neue `View::EmpireLedger`):**
  - Scrollbare, nach jeder Spalte auf-/absteigend sortierbare Tabelle (Desktop) bzw. kompakte Karten-Liste mit Sortier-Dropdown (Mobile).
  - Farbliche Warn-Markierungen bei Problemen (z. B. Nahrungsdefizit, leere Bauschleife, hohe Umweltverschmutzung, niedrige Moral).
  - **Direkt-Interaktion:** Klick auf den Kolonienamen öffnet den Planeten-Screen; Klick auf das Bauprojekt-Feld öffnet direkt das Gebäude-/Schiffs-Baumenü (M121); Gouverneur-Fokus direkt inline umschaltbar.
  - Summenzeile am unteren Rand für den gesamten Reichs-Output; Lokalisierung in `assets/i18n/{de,en,es,pt,it,fr}.json`.
- **Akzeptanzkriterium:** Bei 15+ Kolonien lassen sich Engpässe sofort erkennen, sortieren und Bauaufträge oder Gouverneur-Modi direkt aus dem Ledger heraus steuern.

---

## [x] M129: Intelligenter „Nächste Runde“-Button & Runden-Event-Ticker
**Status:** Erledigt
**Ziel:** Verhindert versehentlich verschenkte Züge und bündelt alle Ereignisse des Rundenwechsels in einer schnellen, anklickbaren Übersicht.

- **Core (`crates/moo-core`):**
  - Reine Prüf-Funktion `collect_turn_reminders(state, player_id) -> Vec<TurnReminder>` für offene Pflicht- und Hinweis-Aktionen (Priorität: *Ungeklärte Anomalie/Abstimmung → Keine aktive Forschung → Kolonie ohne Bauauftrag → Untätige Flotte mit Bewegungspunkten*).
  - Strukturiertes `TurnLogEvent` pro Runde mit Kategorie (*Bau, Forschung, Kampf, Diplomatie, Handel/Piraten, Erkundung*) und Ziel-Referenz (`SystemId` / `ColonyId` / `FleetId`), sauber serialisierbar.
  - Unit-Tests für Reminder-Erkennung, Priorisierung und Event-Verknüpfung.
- **UI (`crates/moo-ui`):**
  - **Kontextsensitiver „Nächste Runde“-Button:** Solange offene Reminder existieren, zeigt der Button statt „Nächste Runde“ die wichtigste offene Aktion an (z. B. *„Forschung wählen“*, *„Kolonie untätig (2)“*) und springt per Klick direkt dorthin. Ein kleiner sekundärer Button (oder `Shift+Enter`) erlaubt jederzeit das sofortige Beenden der Runde.
  - **Event-Ticker:** Kompakte, einklappbare Liste am Bildschirmrand nach jedem Rundenwechsel mit farbigen Kategorie-Icons; Klick auf einen Eintrag zentriert die Karte bzw. öffnet direkt das betroffene System/den Planeten.
  - Tastatur-Shortcuts (`Enter` für nächste Aktion/Runde, `Tab` zum Durchschalten der Reminder) plus Touch-freundliche Bedienung auf Mobile.
- **Akzeptanzkriterium:** Keine Runde wird mehr aus Versehen ohne Forschung oder Bauauftrag beendet; alle Meldungen des Rundenwechsels führen per Klick direkt an den Ort des Geschehens.

---

## [x] M130: Politische Grenzen & Karten-Linsen (Map Overlays)
**Status:** Erledigt
**Ziel:** Macht Territorien, Konfliktzonen und Wirtschaftsströme auf der Sternenkarte auf einen Blick erfassbar.

- **UI (`crates/moo-ui` – Erweiterung Galaxiekarte, kein Umbau in `moo-core`):**
  - **Politische Einfluss-Zonen:** Deterministische, weiche territoriale Grenzen um besiedelte Systeme in der jeweiligen Fraktionsfarbe (z. B. geglättete Voronoi-/Metaball-Flächen mit niedriger Deckkraft und feiner Außenkontur), respektiert Fog of War (M15) und wird nur bei Besitzwechsel neu berechnet (gecacht für flüssige WASM-FPS).
  - **Umschaltbare Karten-Linsen (Toolbar am unteren Rand + Hotkeys `1–5`):**
    1. *Standard:* Nebel, politische Grenzen, Sterne, Flotten.
    2. *Diplomatie:* Färbt Systeme und Grenzen nach Beziehung zum Spieler (Grün = Verbündet/Vertrag, Gelb = Neutral, Rot = Krieg).
    3. *Handel & Piraterie:* Hebt Handelsrouten, Frachter-Konvois und Piraten-Risikozonen (M28) klar hervor und dimmt den Rest.
    4. *Ressourcen:* Zeigt strategische Ressourcen (M27), Naturwunder (M118) und unbesiedelte Top-Biome prominent über den Sternen.
    5. *Reichweite & Sensoren:* Zeichnet Treibstoff-Reichweitenkreise (M26), aktive Sensorradien und Sternentor-/Wurmloch-Verbindungen.
  - Legende zur aktuell aktiven Linse in `assets/i18n/{de,en,es,pt,it,fr}.json`.
- **Akzeptanzkriterium:** Alle 5 Linsen schalten verzögerungsfrei per Klick oder Hotkey `1–5` um, zeigen ausschließlich im Fog of War bekannte Daten und halten Zoom/Pan auf Desktop und Mobile flüssig.

---

## [x] M131: Savegame-Schema-Versionierung & Automatische Migration
**Status:** Erledigt
**Ziel:** Bestehende Spielstände im `localStorage` sowie exportierte JSON-Saves bleiben auch nach neuen Meilensteinen und Datenmodell-Erweiterungen sauber ladbar.

- **Core (`crates/moo-core`):**
  - Explizites `schema_version: u32`-Feld im Root-Save-Wrapper (`SaveFile { schema_version, state }`) mit Konstante `CURRENT_SAVE_SCHEMA_VERSION`.
  - Zentrale Migrations-Pipeline `migrate_save_json(raw: serde_json::Value) -> Result<GameState, SaveError>`, die ältere Versionen schrittweise (`v1 -> v2 -> ... -> current`) auf das aktuelle Format hebt und fehlende Felder mit sinnvollen Defaults befüllt.
  - Klare, typsichere Fehlermeldungen bei wirklich inkompatiblen oder beschädigten Dateien statt Silent-Fallback oder Crash.
  - Unit-Tests mit gespeicherten JSON-Fixtures älterer Schema-Versionen, um Abwärtskompatibilität dauerhaft in der CI abzusichern.
- **UI (`crates/moo-ui`):**
  - Beim Laden aus `localStorage` oder JSON-Import wird automatisch `migrate_save_json` durchlaufen; bei erfolgreicher Migration erscheint ein dezenter Hinweis-Toast (*„Spielstand auf Version X aktualisiert“*), bei Fehler ein sauberer Dialog mit Export-Option des Roh-Saves zur Sicherung.
- **Akzeptanzkriterium:** Alte Test-Spielstände aus früheren Schema-Versionen laden ohne Panic ins aktuelle Spiel; `cargo test --workspace` prüft alle Migrationspfade automatisch.

---

## [x] M132: Architektur-Refactoring & Code-Hygiene (Kein Feature-Change)
**Status:** Erledigt
**Ziel:** Gewachsene Dateien in klare, kleine Module aufteilen, versehentlich ins UI gerutschte Spiellogik zurück nach `moo-core` ziehen und die Codebasis für die kommenden großen Systeme wartbar und agentenfreundlich halten. **Keine neuen Features, 100 % unverändertes Spielverhalten.**

- **Core (`crates/moo-core`):**
  - **Modularisierung großer Dateien:** Dateien über ~600–800 Zeilen (z. B. `lib.rs`, `state.rs`, `command.rs`, `colony.rs`, `tactical.rs`) in fokussierte Untermodule aufsplitten (`systems/economy.rs`, `systems/research.rs`, `systems/fleet.rs`, `systems/combat.rs`, `commands/`).
  - **Command-Handler entzerren:** Große `match`-Blöcke in `execute` an dedizierte Sub-Handler pro Domäne delegieren, sodass neue Commands nur noch an einer Stelle ergänzt werden müssen.
  - **Logik aus dem UI zurückholen:** Alle Berechnungen für Bauzeiten, Netto-Erträge, Unterhalt, Reichweiten oder Kampf-Vorschauen als reine Read-Only-Helper in `moo-core` bereitstellen (wichtig für `moo-sim`).
  - **Daten-Hygiene:** Eventuelle hardcoded IDs, Gebäudewerte, Tech-Namen oder Balance-Konstanten im Rust-Code identifizieren und sauber in `assets/data/*.ron` / `*.json` auslagern.
- **UI (`crates/moo-ui`):**
  - **Views sauber trennen:** Große UI-Dateien (z. B. `app.rs`, `planet_screen.rs`) in schlanke View-Module (`views/galaxy.rs`, `views/system.rs`, `views/colony.rs`, `views/fleet.rs`, `views/combat.rs`, `views/menu.rs`) und wiederverwendbare Widgets (`widgets/`) aufteilen.
  - **Strikte Trennung:** `moo-ui` liest nur noch State/View-Models aus `moo-core` und feuert `GameCommand`s – keinerlei eigene Regel- oder Wirtschaftsmathematik mehr im UI.
  - **Asset- & i18n-Check:** Verwaiste UI-Strings, ungenutzte `i18n`-Keys oder doppelte Sprite-Ladelogik bereinigen.
- **Qualitätssicherung & Akzeptanzkriterium:**
  - `cargo clippy --workspace --all-targets -- -D warnings` läuft ohne eine einzige Warnung durch.
  - `cargo fmt --all -- --check` ist grün.
  - **Verhaltens-Garantie:** Alle bestehenden Unit-Tests (`cargo test --workspace`) sowie ein bestehender Savegame-Load-Test laufen unverändert grün; `cargo check --target wasm32-unknown-unknown` und `trunk build --release` bauen fehlerfrei.
  - Keine einzelne `.rs`-Datei im Workspace überschreitet ohne triftigen Grund ~600–800 Zeilen.

---

## [x] M133: 2D-Taktikkampf Visual-FX-Upgrade (Waffeneffekte, Feuer, Explosionen & Treffer-Feedback)
**Status:** Erledigt
**Ziel:** Der interaktive 2D-Raumkampf fühlt sich durch echte, visuell unterscheidbare Waffeneffekte, Schild-Aufblitzen, brennende/beschädigte Schiffe, Partikel-Explosionen und Screen-Juice spürbar lebendig und wuchtig an (100 % WASM-sicher über `egui`-Frame-Zeit).

- **Core (`crates/moo-core` – minimale Event-Metadaten für VFX):**
  - `TacticalShot` um Waffentyp-Kategorie (`Beam`, `Plasma`, `Railgun`, `Missile`, `Torpedo`, `PointDefense`, `Emp`), Treffer-Quadrant (`ShieldArc`), Schild-/Hüllenschaden und `destroyed: bool` anreichern (falls noch nicht vorhanden), damit das UI jede Waffe optisch exakt darstellen kann.
- **UI (`crates/moo-ui` – `tactical_combat.rs` & neues VFX-Submodul `tactical_vfx.rs`):**
  - **Waffenspezifische Effekte:**
    - *Strahlenwaffen (Laser / Phaser / Tachyon-Lanze):* Mehrschichtiger Core- + Glow-Strahl mit Mündungsblitz (Muzzle Flash) und kurzem Nachglühen am Einschlagpunkt.
    - *Plasma / Partikel:* Fliegende leuchtende Energie-Kugeln mit Funken-Schweif und Plasma-Splash beim Einschlag.
    - *Railguns / Kinetik:* Hochgeschwindigkeits-Tracer mit hellen Metall-Funken beim Panzerungstreffer.
    - *Raketen & Torpedos:* Animierte Flugbahn mit pulsierendem Triebwerksfeuer, Rauchspur und Abfang-Blitzen der Punktverteidigung.
  - **Schild- & Hüllen-Feedback:**
    - Gerichteter, aufblitzender Schildbogen genau auf dem getroffenen Quadranten (Front / Heck / Backbord / Steuerbord) mit Ripple-Welle.
    - **Feuer, Rauch & Hüllenschäden:** Stark beschädigte Schiffe (< 50 % HP) zeigen animierte Funken, flackernde Brände und Rauchfahnen direkt am Schiff; bei Zerstörung mehrstufige **Pixel-/Partikel-Explosion** mit Schockwellen-Ring und umherfliegenden Trümmern.
    - Aufsteigende, farbcodierte Schadenszahlen (Cyan = Schild, Orange/Rot = Hülle, `KRIT!` / `ABGEFANGEN`) sowie dezenter, optionaler Hit-Shake.
  - **Geschwindigkeit & Performance:** Respektiert `1x / 2x / Instant`-Toggle, fordert `ctx.request_repaint()` nur solange aktive Partikel/Effekte laufen (keine unnötige CPU-Last im Ruhezustand).
- **Akzeptanzkriterium:** Jeder Waffentyp ist in der 2D-Arena optisch sofort erkennbar; Treffer erzeugen gerichtete Schildblitze, beschädigte Schiffe brennen/funken sichtbar, Zerstörungen explodieren mit Schockwelle und Trümmern (`cargo test --workspace`, `cargo check --target wasm32-unknown-unknown` & `cargo clippy --workspace --all-targets -- -D warnings` grün).

---

## [ ] M134 (Optional): Custom Sci-Fi UI-Theme, Typografie & 16×16-Icon-Set
**Status:** Offen (Optional)
**Ziel:** Weg vom Standard-`egui`-Look hin zu einem eigenständigen, konsistenten Retro-Sci-Fi-Interface mit sofort erfassbaren Icons statt langer Textzeilen.

- **Assets (`assets/sprites/icons/` & `assets/fonts/`):**
  - Einheitliches `16x16`-Pixelart-Icon-Set (PNG, transparent, `TextureOptions::NEAREST`) für alle Kernwerte: *Nahrung, Produktion, Forschung, Credits, Bevölkerung, Moral, HP, Angriff, Schilde, Panzerung, Tempo, Warnung, Rundenzeit*.
  - Eingebettete Schriftarten (via `include_bytes!`, WASM-sicher): eine gut lesbare Sci-Fi-/Sans-Serif-Font für Fließtext/Überschriften sowie Tabular-Numbers/Monospace für Zahlenwerte, damit Bilanzen beim Rundenwechsel nicht springen.
- **UI (`crates/moo-ui/src/theme.rs`):**
  - Zentrales `OrionTheme` (`egui::Visuals` + Farbkonstanten): tiefes Weltraum-Anthrazit/Blau als Hintergrund, dezente Cyan-/Stahlblau-Rahmen, einheitliche Zustandsfarben (*Grün = Überschuss/Bereit, Gelb = Warnung, Rot = Defizit/Gefahr, Gedimmt = Inaktiv*).
  - Wiederverwendbare Mini-Widgets (`widgets/stat_badge.rs`): Icon + Wert-Chip für Topbar, Planeten-Screen, Schiffs-Kacheln und Kampfbericht.
  - Einheitliche Fenster-/Modal-Rahmen (konsistente Kopfzeile, Schließen-Button immer oben rechts, saubere Abstände auf Desktop & Mobile).
- **Akzeptanzkriterium:** Alle Haupt-Screens nutzen das zentrale Theme und die `16x16`-Icons; alle Zahlen bleiben stabil ausgerichtet; `cargo check --target wasm32-unknown-unknown` & `trunk build --release` grün.

---

## [x] M135: Lebendige Sternenkarte („Game Juice“ & Kamera-Komfort)
**Status:** Erledigt
**Ziel:** Die Galaxiekarte wirkt durch subtile Animationen, Tiefenwirkung und weiche Kamera-Übergänge deutlich hochwertiger, ohne neue Spielregeln einzuführen.

- **UI (`crates/moo-ui` – Erweiterung `views/galaxy.rs`):**
  - **Parallax-Sternenhintergrund:** 2–3 Ebenen prozeduraler Hintergrundsterne (deterministisch aus dem Galaxie-Seed), die sich beim Panning mit leicht unterschiedlicher Geschwindigkeit bewegen.
  - **Weiche Kamera (Lerp) & Zustandserhalt:** Zentrieren auf ein System (z. B. per Klick, Event oder Hotkey) gleitet sanft statt hart zu springen; Zoom-Stufe und Kamera-Position bleiben beim Wechsel in den System-/Planeten-Screen und zurück exakt erhalten.
  - **Flugrouten & ETA direkt auf der Karte:** Fliegende Flotten zeigen eine gestrichelte, leicht animierte Bewegungslinie mit Pfeilspitze und kleinem Runden-Badge (`2 R`) direkt auf der Strecke.
  - **Subtiles visuelles Feedback:** Sanftes Pulsieren um das aktuell ausgewählte System, dezenter Lichtkranz um besiedelte Systeme und klares Hover-Highlight an Sternen und Flotten-Icons.
  - **Performance-Check:** Hintergrundsterne und statische Geometrie effizient zeichnen, sodass Zoom/Pan in WASM (Desktop & Mobile) konstant flüssig laufen.
- **Akzeptanzkriterium:** Die Galaxiekarte fühlt sich beim Zoomen, Verschieben und Verfolgen von Flotten geschmeidig an; Kamera-Position geht bei Screen-Wechseln nicht mehr verloren.

---

## [x] M136: Aufgeschlüsselte Tooltips & System-Hover-Vorschau
**Status:** Erledigt
**Ziel:** Jede wichtige Zahl im Spiel ist per Hover sofort nachvollziehbar, und Systeme lassen sich auf der Sternenkarte ohne unnötiges Hineinklicken bewerten.

- **Core (`crates/moo-core` – reine Read-Only-Helper):**
  - Kompakte `Breakdown`-Strukturen für Ressourcen-Bilanzen (Credits, Nahrung, Produktion, Forschung) mit einzelnen Posten (*Basis, Gebäude, Spezies-Traits, Unterhalt, Netto*).
  - Unit-Tests stellen sicher, dass die Summe aller Breakdown-Posten exakt dem tatsächlichen Runden-Ertrag entspricht.
- **UI (`crates/moo-ui`):**
  - **Bilanz-Tooltips:** Hover über jede Ressource in der Topbar und im Planeten-Screen zeigt die vollständige Aufschlüsselung mit farbcodierten Plus-/Minus-Werten.
  - **System-Hover-Karte:** Hover über ein bekanntes Sternensystem auf der Galaxiekarte zeigt ein kompaktes Vorschau-Panel: Systemname, Besitzer, kleine Planeten-Icons (Biom & Größe) sowie stationierte Flotten – respektiert Fog of War.
  - **Gebäude-/Schiffs-Tooltips:** Klare, einheitlich formatierte Tooltips für Kosten, Bauzeit, Unterhalt und Effekte; auf Mobile per kurzem Info-Icon (`i`) abrufbar.
  - Alle Breakdown-Labels in `assets/i18n/{de,en}.json`.
- **Akzeptanzkriterium:** Alle Kern-Bilanzen lassen sich per Hover exakt nachrechnen; bekannte Systeme zeigen ihre Planeten-Zusammensetzung direkt im Karten-Tooltip.

---

## [x] M137: Tastatur-Shortcuts, Maus-Komfort & UX-Feinschliff
**Status:** Erledigt
**Ziel:** Deutlich schnellere und flüssigere Bedienung für Desktop- und Power-User bei gleichzeitig sauberem Touch-Fallback.

- **UI (`crates/moo-ui`):**
  - **Globale Tastatur-Shortcuts** (automatisch deaktiviert, solange ein Texteingabefeld wie Umbenennen/Suche aktiv ist):
    - `Enter` / `Leertaste`: Nächste Runde (mit Schutz vor versehentlichem Doppel-Trigger).
    - `Esc`: Schließt das oberste offene Modal/Overlay oder kehrt eine Ebene zurück (Planet → System → Galaxie).
    - `WASD` / Pfeiltasten: Galaxiekarte verschieben; `+`/`-`: Zoom.
    - `H` / `Pos1`: Kamera sanft auf das Heimatsystem zentrieren.
    - `1`–`5`: Schneller Wechsel zwischen den Haupt-Screens (Galaxie, Kolonien, Flotten, Forschung, Handel/Diplomatie).
  - **Maus-Komfort:**
    - Doppelklick auf einen Stern öffnet direkt die System-Ansicht (bei nur einer eigenen Kolonie optional direkt den Planeten-Screen).
    - Rechtsklick bricht aktive Modi ab (z. B. Flotten-Bewegungsmodus) oder hebt die aktuelle Auswahl auf.
  - **Shortcut-Hilfe:** Kleiner `?`-Button in der Topbar (oder Taste `F1`), der ein kompaktes Overlay mit allen Tastaturkürzeln anzeigt (DE/EN).
- **Akzeptanzkriterium:** Alle Shortcuts funktionieren zuverlässig, blockieren keine Texteingaben und `Esc` führt aus jedem beliebigen Untermenü sauber zurück zur Galaxiekarte (`cargo test --workspace` & `cargo check --target wasm32-unknown-unknown` grün).

---

## [x] M138: Speicher-Komfort, Rolling Autosaves & „1 Runde zurück“
**Status:** Erledigt
**Ziel:** Schützt lange Partien zuverlässig vor Fehlklicks oder geleertem Browser-Cache durch mehrere Save-Slots, Datei-Export und eine optionale Rückgängig-Funktion.

- **Core (`crates/moo-core`):**
  - Neues Feld in `GameConfig`: `allow_turn_undo: bool` (Default: `true`).
  - Kompakte Ringpuffer-Verwaltung (oder Snapshot-Helper) für die letzten 3–5 Runden-Zustände, nur aktiv wenn `allow_turn_undo == true`.
  - Unit-Tests für Default-Wert (`true`), Deaktivierung bei `false` und sauberes Zurücksetzen auf den vorherigen Rundenstand inkl. RNG-Determinismus.
- **UI (`crates/moo-ui`):**
  - **New-Game-Screen:** Checkbox **„Runde zurück erlauben“** (standardmäßig aktiviert; deaktiviert für Ironman-Partien).
  - **„Letzte Runde laden“-Button:** In der Topbar bzw. im Spielmenü (nur sichtbar/aktiv, wenn `allow_turn_undo == true` und mindestens ein Autosave vorhanden ist), lädt sofort den vorherigen Runden-Snapshot.
  - **Mehrere Spielstand-Slots:** Save-/Load-Dialog mit mehreren benannten Slots im `localStorage` (Anzeige von Fraktion, Rundennummer, Galaxiegröße und Zeitstempel).
  - **JSON-Export & -Import:** Browser-Download und Datei-Upload für `.json`-Spielstände (läuft beim Import automatisch durch `migrate_save_json` aus M131).
  - Alle neuen Labels und Bestätigungsdialoge in `assets/i18n/{de,en,es,fr,it,pt}.json`.
- **Akzeptanzkriterium:** Bei aktiviertem „Runde zurück“ lässt sich jederzeit 1–5 Runden zurückspringen; bei abgewählter Option im New-Game-Screen ist der Button dauerhaft gesperrt. Exportierte Spielstände lassen sich in einem anderen Browser fehlerfrei importieren.

---

## [x] M139: PWA-Support (Offline & Vollbild) & Sci-Fi WASM-Ladescreen
**Status:** Erledigt
**Ziel:** *Orion 4X* startet im Browser ohne leere Lade-Pause und lässt sich auf Desktop, iOS und Android als eigenständige Offline-App im Vollbild installieren.

- **Web / Build (`index.html`, `manifest.json`, `sw.js`, `Trunk.toml`):**
  - **Sci-Fi WASM-Ladescreen:** Leichtgewichtiges HTML/CSS-Overlay (dunkler Sternenhintergrund, Spieltitel, dezenter Ladebalken/Spinner), das sofort beim Seitenaufruf erscheint und sauber ausgeblendet wird, sobald `eframe`/WASM initialisiert ist.
  - **PWA-Manifest (`manifest.json`):** App-Name, `display: "standalone"`, passende Theme-/Hintergrundfarben und Pixelart-App-Icons (`192x192`, `512x512`, Apple Touch Icon).
  - **Service Worker (`sw.js`):** Cached die statischen Build-Artefakte (`.wasm`, `.js`, `index.html`), damit das Spiel auch komplett offline startet, und aktualisiert sauber bei neuen Deployments auf GitHub Pages.
- **Akzeptanzkriterium:** `trunk build --release` erzeugt ein vollständiges PWA-Bundle; im Browser erscheint beim Laden sofort der Sci-Fi-Ladescreen; die App lässt sich auf Desktop/Mobile zum Startbildschirm hinzufügen und offline starten.

---

## [x] M140: System-Animationen, CRT-Filter, UI-Skalierung & Barrierefreiheit
**Status:** Erledigt
**Ziel:** Mehr Atmosphäre in der System-Ansicht und beim Rundenwechsel sowie bessere Lesbarkeit auf unterschiedlichsten Monitoren und für farbenblinde Spieler.

- **UI (`crates/moo-ui` – kein Umbau in `moo-core`):**
  - **Subtile System-Animationen (`views/system_view.rs`):** Sanft pulsierende Sternen-Corona, dezentes Schimmern/langsame Rotation an Planeten und leicht schwebende stationierte Flotten im Orbit.
  - **Rundenwechsel-Feedback:** Kurzes, dezentes Aufblinken (Highlight-Fade) der veränderten Bilanzzahlen in der Topbar direkt nach „Nächste Runde“.
  - **Optionaler Retro-CRT-/Scanline-Filter:** Abschaltbarer Toggle in den Einstellungen (Default: Aus), der ein sehr dezentes Scanline-Overlay über die Pixelart-Ansichten legt.
  - **UI-Skalierung (`80 % – 150 %`):** Slider in den Einstellungen (`ctx.set_zoom_factor`), persistiert im `localStorage` – ideal für Ultrawide-/4K-Displays und kleine Bildschirme.
  - **Farbenblind-Modus:** Toggle in den Einstellungen, der zusätzlich zu Rot/Grün-Indikatoren eindeutige Symbole (`+`/`−`, Dreieck/Kreis/Kreuz) und kontraststarke Alternativfarben (z. B. Blau/Orange) aktiviert.
  - Alle neuen Einstellungs-Labels in `assets/i18n/{de,en,es,fr,it,pt}.json`.
- **Akzeptanzkriterium:** Alle vier Optionen (CRT-Filter, UI-Skalierung, Farbenblind-Modus, System-Animationen) wirken sofort ohne Neustart, überleben einen Browser-Reload und halten die Framerate in WASM stabil (`cargo check --target wasm32-unknown-unknown` & `trunk build --release` grün).

---

## [ ] M141: Entschlackte & übersichtlichere Schiffs- und Flottenansicht (UX-Redesign)
**Status:** Offen (ToDo)
**Ziel:** Die Schiffs- und Flottenübersicht (`views/fleet_view.rs`) deutlich aufräumen, visuell vereinfachen und intuitiver bedienbar machen.

- **UI (`crates/moo-ui`):**
  - **Weniger visuelle Überladung:** Kacheln und Detail-Panel entschlacken – Fokus auf das Wesentliche (Schiffs-Sprite, Name/Klasse, System/Status, HP & Kampfwert), statt alle Einzelwerte, Filter, Badges und Aktionen gleichzeitig auf engem Raum zu stapeln.
  - **Klare Hierarchie & Gruppierung:** Saubere Trennung zwischen Flotten-Ebene (Ort, Bewegung, Auto-Erkunden, Warten, Sprung ins System) und Schiffs-Details (Bewaffnung/Subsysteme einklappbar oder kompakt als Tooltip/Tab).
  - **Vereinfachte Bedienung:** Filter-, Sortier- und Mehrfachauswahl-Steuerung reduzieren bzw. klarer strukturieren, damit man Schiffe und Flotten auf einen Blick findet und mit 1–2 Klicks steuert.
  - **Konsistenz:** Prüfen, ob sich die Überschneidung zwischen Flotten-Inspektor (`fleet_view.rs`) und Imperium→Flotten-Tab (`empire_screens/mod.rs`) sinnvoll vereinheitlichen lässt.
- **Akzeptanzkriterium:** Die Schiffsansicht wirkt auf Desktop und Mobile sofort erfassbar, ohne Textwände oder überladene Button-Leisten; alle Kernaktionen (Bewegen, Warten, Auto-Erkunden, Zum System springen, Teilen/Zusammenlegen, Verschrotten) bleiben schnell erreichbar.
