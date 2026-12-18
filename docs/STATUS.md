# Stand

Stand: 2026-12-18 · Version im Code: siehe `Cargo.toml` · Arbeitszweig `claude/awesome-feynman-l2f32d`

## Was geht

- **v0.1** Hof: hacken, säen, gießen, wachsen, ernten; Unkraut, Steine, Äste, Stümpfe, Bäume räumen. Versandkiste (Verkauf über Nacht). Uhr 6–2 Uhr, Wetter, Jahreszeiten, Energie, Essen, Umfallen. Rucksack, Werkzeugleiste, Fähigkeiten (Stufen), drei Spielstände, Speichern jeden Morgen. Titel, neuer Hof (Name, Hofname, Figur), Ladebildschirm, Nachtbericht. Touch, Controller, Tastatur.
- **v0.2** Dorf (im Bot geprüft: Reden, Laden, Verkaufen, Abgeben, Aushang, Handwerk, Aufgaben)
  - Neun Bewohner in Glimmbach mit Tagesplan (Arbeit, Dorfplatz, Wirtshaus, Steg, See, Waldrand, nachts im Haus), Namen über dem Kopf (`?` = noch nicht kennengelernt, `!` = etwas abzugeben).
  - Reden (einmal am Tag zählt), Schenken (einmal am Tag, zweimal die Woche), Herzen 0–10.
  - Läden mit Öffnungszeiten: Hannes Laden, Schmiede, Schreinerei, Wirtshaus, Martas Tierhof; Kaufen und Verkaufen.
  - Geschichte in 10 Schritten und täglich neue Bitten am Aushang.
  - Wildnis: Sammelstellen je Landschaft und Jahreszeit, Stämme (Axt), Felsen und Erz (Spitzhacke), wachsen nach.
  - Handwerk: 24 Rezepte, viele werden mit Fähigkeitsstufen gelernt. Sprinkler gießen jeden Morgen.
- **v0.3** Mine, Kampf, Talente, Tiere, Schmied
  - Mine am Fuß der Kupferberge: jede Ebene wird neu erzeugt (Höhle, Steine mit Erz und Edelsteinen, Gegner, Leiter nach unten). Alle 5 Ebenen ein Förderkorb (Aufzug) und eine Ruheebene ohne Gegner.
  - Kampf mit dem Schwert (bekommt man beim ersten Besuch), 5 Gegnerarten, Gesundheit; wer umkippt, wacht zu Hause auf und verliert etwas Geld.
  - 28 Talente (je Fähigkeit zwei Wahlen auf Stufe 5 und 10), Wahl im Menü „Fähigkeiten“.
  - Schmied Bruno: Erz zu Barren schmelzen, Werkzeuge in 4 Stufen verbessern.
  - Martas Tierhof: Hühnerstall und Stall bauen, Hühner, Kühe, Schafe kaufen; sie laufen auf dem Hof, wollen gestreichelt und gefüttert werden (Heu oder Weide), geben Eier, Milch, Wolle, bekommen Nachwuchs.
- **v1.0 (in Arbeit, Spiellogik getestet, Ansicht noch im Bot zu prüfen)**: Haus betreten (A an der Tür), Bett zum Schlafen, Möbel aufstellen (X), drehen (Y), aufheben (A). Bei Greta: Haus ausbauen (2 Stufen, die erste mit Küche), Tapeten und Böden. Kochen in der Küche (11 Rezepte). Man wacht morgens im Bett auf.

## Offen / bekannt

- Tags `v*` lassen sich aus dieser Umgebung nicht pushen (nur der Arbeitszweig). APKs: Tag selbst setzen oder den Workflow „Android APK“ von Hand starten.
- Truhe lagert noch nichts; Einmachglas, Käsepresse, Webstuhl, Bienenhaus, Mühle stehen nur da (geplant für v1.5).
- Vogelscheuche ohne Wirkung (es gibt noch keine Krähen).
- Angeln fehlt (v1.5).
- Startbildschirm-Symbole sind noch die von Emberwake.

## Tests

- `cargo test`: 63 Tests grün (Spiellogik inkl. Mine, Kampf, Talente, Tiere, Schmied, Haus, Kochen; Symbole, Welt, Bewohner).
- Bot `farm` (v0.1) und `village` (v0.2) mit Screenshots geprüft. Bots `mine` und `home` laufen.
