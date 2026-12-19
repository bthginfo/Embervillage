# Embervillage – Spielbeschreibung

## In einem Satz

Ein verwilderter Hof am Rand des Dorfs Glimmbach auf einer großen Insel: Du machst ihn Tag für Tag zu deinem Zuhause, lernst die Leute kennen und entdeckst die Insel – gemütlich, ohne Druck, mit ein wenig Abenteuer unter der Erde.

## Säulen

1. **Der Tag hat einen Rhythmus.** Morgens gießen, mittags ins Dorf, abends nach Hause. Die Uhr läuft (6:00 bis 2:00, ein Tag ≈ 14 Minuten), Energie ist das, was man einteilt. Um 2 Uhr fällt man um.
2. **Alles wächst sichtbar.** Felder, Geld, Werkzeuge, Fähigkeiten, Haus, Tiere, Freundschaften. Jeder Tag bringt etwas Neues.
3. **Eine Insel zum Entdecken.** 2,4 km × 2,4 km, zwölf Landschaften (Wiesen, Flüsterwald, Herbsthain, Kupferberge, Spiegelsee, Sonnenküste, Nebelmoor, Blütenhügel, Frostgipfel …), Dinge zum Sammeln je Landschaft und Jahreszeit.
4. **Ein bisschen Abenteuer.** Unter der Erde (Mine, Ruinen, Gruft) jedes Mal anders erzeugte Höhlen mit Erz, Edelsteinen und harmlosen bis frechen Wesen. Kämpfen ist ein Nebenweg, kein Muss.
5. **Gemütlich und fair.** Kein Verlust, der schmerzt; alles lässt sich nachholen. Spielbar mit Controller, Tastatur und Touch.

## Der Kreislauf

Felder anlegen (hacken) → säen → täglich gießen → ernten → in die Versandkiste (über Nacht verkauft) oder im Dorf verkaufen → Geld für Samen, Werkzeug-Verbesserungen, Möbel, Tiere, Hof-Ausbau → mehr und wertvollere Ernte.

Nebenkreise: Sammeln (Beeren, Pilze, Muscheln), Holz und Stein (Bäume, Felsen), Erz in den Höhlen → Barren beim Schmied → bessere Werkzeuge; Tiere (Hühner, Kühe, Schafe) → Eier, Milch, Wolle → Handwerkswaren (Käse, Stoff, Marmelade); Aufträge der Bewohner → Freundschaft, Geld, Rezepte.

## Systeme (Stand und Plan)

| System | Stand |
| --- | --- |
| Hof: hacken, säen, gießen, wachsen, ernten, welken außer Saison | v0.1 |
| Gegenstände (~150), Rucksack 30 Plätze, Werkzeugleiste 10 | v0.1 |
| Zeit, Wetter (Sonne, Regen, Schnee), 4 Jahreszeiten à 28 Tage | v0.1 |
| Energie, Essen, Umfallen um 2 Uhr | v0.1 |
| Versandkiste, Verkauf über Nacht | v0.1 |
| 7 Fähigkeiten mit je 10 Stufen | v0.1 (Stufen), Talente ab v0.3 |
| Dorf mit Bewohnern, Läden (Samen, Schmied, Schreiner, Tierhof, Wirtshaus) | v0.2 |
| Aufträge der Bewohner, Freundschaft | v0.2 |
| Sammeln und Abbauen in der Wildnis | v0.2 |
| Craften (Werkbank: Kisten, Sprenger, Vogelscheuche, Wege, Zäune, Möbel) | v0.2 |
| Höhlen (prozedural), Kampf, Erz, Talente | v0.3 |
| Tiere: Stall, Füttern, Produkte, Nachwuchs | v0.3 |
| Haus betreten und einrichten, Möbel kaufen und bauen | v1.0 |
| Hof-Ausbau (Scheune, Stall, Gewächshaus, Haus größer) | v1.0 |
| Angeln, Truhen, Geräte (Einmachglas, Käsepresse, Webstuhl, Mühle, Ofen, Bienen), Karte | v1.0 |
| Wünsche der Freunde (3 und 6 Herzen), Sammelbuch, tiefe Mine mit Kiste auf Ebene 50 | v1.5 |
| Feste (4 im Jahr), Herzensszenen (4/8/10), Rabatt ab 7 Herzen, Kampf im Spielmodul, Glutwächter auf Ebene 50 | v2 |
| Knopf halten arbeitet weiter, passendes Werkzeug kommt von selbst zur Hand | v3.2 |
| Geschichte „Das Glutlicht“ (Einleitung, 4 Kapitel, 17 Schritte, Leuchtturm), geführter erster Tag, Zielanzeige mit Wegweiser, Rückmeldung bei jeder Tat (Krümel, Tropfen, „+3 Rübe“), gemalte Symbole in groß | v3.1 |
| Fehlerfrei spielbar: Sicherung der Spielstände, Doppeltipp für Endgültiges, Kamera an Häusern, Jahres-Test über zwei Jahre | v3 |

## Steuerung

| | Controller | Tastatur/Maus | Touch |
| --- | --- | --- | --- |
| Laufen | linker Stick (weit = rennen) | WASD (Umschalt rennt) | linke Bildschirmhälfte |
| Kamera | rechter Stick, LT/RT Zoom | rechte Maustaste ziehen, Rad | rechte Hälfte wischen, zwei Finger zoomen |
| Werkzeug benutzen (halten: weiterarbeiten) | X | J oder linke Maustaste | grüner Knopf |
| Aktion (ernten, Kiste, Tür, reden; halten: weiter ernten) | A | E / Leertaste | gelber Knopf |
| Essen | Y | K | roter Knopf |
| Werkzeugleiste | LB / RB | 1–0 | Platz antippen |
| Menü | Start | I / Esc | „Rucksack“ |

## Zahlen (siehe `src/game/tuning.rs`)

- Start: 500 Taler, 200 Energie, Werkzeuge (Hacke, Gießkanne, Axt, Spitzhacke, Sense), 15 Rübensamen.
- Werkzeug-Einsatz: 2 Energie (weniger mit Fähigkeitsstufe und besserem Werkzeug). Sense kostet nichts.
- Rübe: 4 Tage, Samen 20 T, Ernte 35 T. Erdbeeren tragen mehrfach. Außer Saison welkt alles.
- Umfallen: ein Zehntel des Geldes (höchstens 1000 T), halbe Energie am nächsten Morgen.

## Welt

- Insel ~2080 m Durchmesser in 2432 m Kartenquadrat, Wasser ringsum. Dein Hof im Westen (96 × 72 Felder à 1,25 m), Dorf Glimmbach in der Mitte, Wege zu allen Landschaften.
- Eingänge in die Unterwelt: Mine (Kupferberge), Ruinen (Nebelmoor), Gruft (Blütenhügel-Rand).
