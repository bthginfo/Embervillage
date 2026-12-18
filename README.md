# Embervillage

Ein gemütliches Hof- und Inselleben in 3D: Übernimm den verwilderten Hof deiner Großtante am Rand von Glimmbach, bestelle Felder, verkaufe deine Ernte, lerne die Leute kennen, erkunde eine große Insel und ihre Höhlen.

Für Android-Tablets (Controller oder Touch) und Android-Handys (Touch), gebaut mit [Bevy](https://bevy.org) (Rust).

## Spielen

APKs entstehen bei jedem Versions-Tag über GitHub Actions und hängen am jeweiligen Release: `Embervillage-Tablet-<Version>.apk` und `Embervillage-Phone-<Version>.apk`.

Am Rechner: `cargo run --release`.

## Steuerung

| | Controller | Tastatur/Maus | Touch |
| --- | --- | --- | --- |
| Laufen | linker Stick | WASD | linke Bildschirmhälfte |
| Kamera | rechter Stick, LT/RT | rechte Maustaste, Rad | rechte Hälfte wischen |
| Werkzeug | X | J / linke Maustaste | grüner Knopf |
| Aktion | A | E | gelber Knopf |
| Essen | Y | K | roter Knopf |
| Werkzeugleiste | LB / RB | 1–0 | antippen |
| Menü | Start | I | „Rucksack“ |

## Entwicklung

Siehe [AGENTS.md](AGENTS.md) und [docs/](docs/). Credits und Lizenzen: [CREDITS.md](CREDITS.md).
