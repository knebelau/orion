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
