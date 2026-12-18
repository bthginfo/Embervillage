# Embervillage: Übergabe für KI-Agenten

Immer lesen: diese Datei und `docs/STATUS.md`. Vor jedem Vorschlag: `docs/ENTSCHEIDUNGEN.md`. Vor Arbeit am Aussehen: `docs/ART-DIRECTION.md`. Den Rest nur, wenn die Arbeit ihn berührt (Index unten).

## Was das Spiel ist

Ein gemütliches Hof- und Inselleben (Cozy Farming Sim) in 3D: ein verwilderter Hof am Rand des Dorfs Glimmbach auf einer großen Insel (2,4 × 2,4 km, offene Welt). Anbauen, ernten, verkaufen, Bewohner kennenlernen und ihre Aufträge erfüllen, sammeln und abbauen, Werkzeuge verbessern, craften, Tiere halten, das eigene Haus einrichten, ein bisschen kämpfen in prozedural erzeugten Höhlen, Fähigkeiten und Talente. Vorbild ist das Genre (Inselleben-Farmspiele), kein bestimmtes Spiel.

Plattformen: Android-Tablet (Controller, Touch geht auch) und Android-Handy (Touch zuerst) als zwei APKs, dazu der Desktop zum Entwickeln. Gebaut aus Emberwake (`bthginfo/emberwake-rpg`): Gelände, gemalter Look (Small Magic, MIT), Eingabe, Android-Gerüst, Diagnose. Das Spiel selbst ist neu.

Ausführlich: `docs/GDD.md`.

## Für wen du arbeitest

- Der Nutzer designt und spielt und liest den Code nicht. Erkläre in einfachen Worten, Antwort zuerst, kurz, auf Deutsch. Sag, was sich **im Spiel** geändert hat.
- Zeigen statt behaupten: Bilder für alles Sichtbare (Bot-Screenshots), Tests und Zahlen für den Rest.
- Frag, wenn die Entscheidung beim Nutzer liegt (Aussehen, Balance-Haltung, Welt). Naheliegende Technik entscheidest du selbst.
- Nenne in jedem Bericht, welche Tests liefen, was herauskam und was nicht geprüft werden konnte (z. B. nur auf dem Gerät).
- Eigene Ideen kommen in `docs/IDEEN.md`, nicht ins Spiel.

## Harte Regeln

- Jede Änderung am Spiel: Changelog-Eintrag + Versionssprung + Commit (`tools/release.sh <version> "<Punkte; getrennt>"`). Version direkt vorher neu lesen.
- Dateien einzeln mit Namen stagen, nie `git add -A`. Keine gepushten Commits ändern.
- Pushen ist erlaubt (Arbeitszweig). APKs entstehen über GitHub Actions bei einem Tag `v*`. Veröffentlichen für Spieler (Store, Patch, öffentlicher Download) nur auf ausdrückliche Anweisung.
- Einen Test nie ändern, nur damit er besteht.
- Aller Zufall im Spielablauf über `util::Rng` mit Seed (der Spielstand trägt seinen Seed). Das Spiel-Modul `src/game/` kennt kein Bevy-Rendering und keine Uhrzeit des Rechners.
- Spielstände tragen `version`; ältere müssen weiter laden (`save::migrate`). Items werden beim Namen gespeichert: nie umbenennen, nur neue hinzufügen.
- Lizenzen nach `CREDITS.md`. Nur CC0, MIT, CC BY 4.0, OFL; kein Share-Alike. Ein fremdes Spiel wird nicht nachgebaut (Name, Figuren, Grafik, Musik, Level, Look).
- Prüfbilder nicht committen.
- Das alte Repo `emberwake-rpg` wird nie verändert; Teile werden kopiert.

## Bauen und testen

- `cargo build`, `cargo test` (Spiellogik, Symbole, Welt), `cargo clippy`.
- Echtes Spiel mit Bot und Screenshots: `tools/autotest.sh farm` (erster Tag: hacken, säen, gießen, Menüs, Kiste, schlafen, nächster Morgen, Abend, Nacht) und `tools/autotest.sh tour` (die Orte der Insel). Ohne Grafikkarte über Xvfb + lavapipe (das Skript erledigt das; ein Lauf dauert einige Minuten).
- Handy am Rechner: `EMBERVILLAGE_PHONE=1 EMBERVILLAGE_WINDOW=1300x600`. Tag schneller: `EMBERVILLAGE_TIME_SCALE=0.1`.
- Android: GitHub Actions (`.github/workflows/android.yml`) baut bei Tag `v*` Tablet- und Handy-APK und hängt sie an das Release.

## Aufbau des Codes

- `src/game/` – das Spiel als Daten: `Game` (der ganze Spielstand), `Cmd` (jede Spieleraktion) → `apply` → `Ev` (was geschah) oder `No` (warum nicht). Items, Pflanzen, Hof, Fähigkeiten, `tuning.rs` (alle Balance-Zahlen). Vollständig unit-getestet.
- `src/session.rs` – `Game` als Resource, `PlayerCommand`/`GameEvent`, Uhr, Nacht, Speichern am Morgen.
- `src/player.rs` – Laufen, Kamera, Ziel-Feld, Tasten → Befehle. `src/farmview.rs` – Hof als 3D (Boden, Pflanzen, Steine, Bäume). `src/models.rs` – Figuren, Animationen, Werkzeug in der Hand.
- `src/world/` – Insel (Gelände, Zonen, Straßen, Dorf, Bäume, Steg). `src/paint/` – gemalter Look, Tageslicht.
- `src/ui/` – HUD, Titel, Menü, Kiste/Schlafen/Nacht, Symbole (zur Laufzeit gemalt).
- `src/devtools.rs` – Test-Bot. `src/crashlog.rs`, `src/renderpath.rs` – Fehler auf dem Gerät sichtbar machen.
- Funktionen höchstens 300 Zeilen, Dateien höchstens etwa 3000.

## Index

| Datei | Wann lesen |
| --- | --- |
| `docs/STATUS.md` | immer; mit jedem Commit aktualisieren |
| `docs/ENTSCHEIDUNGEN.md` | vor jedem Vorschlag |
| `docs/GDD.md` | bei Arbeit am Spielinhalt |
| `docs/FALLEN.md` | bei Arbeit im betroffenen Bereich |
| `docs/ART-DIRECTION.md` | vor jeder Arbeit am Aussehen |
| `docs/ablaeufe/` | vor der jeweiligen Arbeit, zuerst `aenderung-abschliessen.md` |
| `docs/AUSPROBIEREN.md` | neuester Eintrag oben, nach jeder Stufe ergänzen |
| `docs/PLAYTESTS.md` | Ergebnisse der Testrunden (synthetische Tester) |
| `docs/IDEEN.md` | eigene Vorschläge |
| `CREDITS.md` | bei Assets |
