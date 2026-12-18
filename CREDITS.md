# Credits & Lizenzen

Embervillage verwendet ausschließlich frei nutzbare Inhalte Dritter (CC0, MIT, CC BY 4.0, OFL). Danke an alle Künstler! Der Code ist eigene Arbeit (MIT), in Teilen übernommen aus Emberwake (eigenes Projekt).

## 3D-Modelle (CC0)
| Paket | Autor | Quelle | Lizenz |
|---|---|---|---|
| KayKit Character Pack: Adventurers | Kay Lousberg | https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Adventures-1.0 | CC0 |
| KayKit Character Pack: Skeletons | Kay Lousberg | https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Skeletons-1.0 | CC0 |
| KayKit Dungeon Remastered | Kay Lousberg | https://github.com/KayKit-Game-Assets/KayKit-Dungeon-Remastered-1.0 | CC0 |
| KayKit Medieval Hexagon Pack | Kay Lousberg | https://github.com/KayKit-Game-Assets/KayKit-Medieval-Hexagon-Pack-1.0 | CC0 |
| KayKit Halloween Bits | Kay Lousberg | https://github.com/KayKit-Game-Assets/KayKit-Halloween-Bits-1.0 | CC0 |
| KayKit Fantasy Weapons Bits | Kay Lousberg | https://kaylousberg.itch.io/fantasy-weapons-bits | CC0 |

## Tiere (CC BY 4.0)
Modelle von Polyfork (https://polyfork.dev), CC BY 4.0, https://creativecommons.org/licenses/by/4.0/. Geändert: umbenannt, im Spiel skaliert und eingefärbt, nicht verwendete Bewegungen entfernt.
- Sheep, Saddled Horse, Deer, Fox, Crow, Owl, Bat, Beelzebufo Giant Frog, Tarantula, Leopard Slug, Thorn Boar, Wolf, Stag Beetle, Firefly – jeweils „<Name> by Polyfork (https://polyfork.dev/asset/<id>), CC BY 4.0“.
- Hof-Tiere und Hühnerstall (`assets/models/farm/`):
  - „Chicken by Polyfork (https://polyfork.dev/asset/chicken-base), CC BY 4.0“ – die Hühner.
  - „Cow by Polyfork (https://polyfork.dev/asset/cow-base), CC BY 4.0“ – die Kühe.
  - „Chicken Coop by Polyfork (https://polyfork.dev/asset/chicken-coop-371f97), CC BY 4.0“ – der Hühnerstall.

Gelände, Pflanzen auf dem Feld, Felsen, Bäume, Gegenstand-Symbole und die Oberfläche werden zur Laufzeit erzeugt.

## Small Magic (MIT) – der gemalte Look
Die gemalte Darstellung der Welt ist eine Portierung von **Small Magic** von Patch (https://patch.gg/play/blendi/small-magic), **Version 2.2.1 unter der MIT-Lizenz** (Volltext: [`LICENSES/small-magic-MIT.txt`](LICENSES/small-magic-MIT.txt), „Copyright (c) 2026 Patch“), über Emberwake übernommen: Licht- und Luftmodell, Gras und Blumen, Baumkronen aus Pinseltupfern, gemalte Rinde und Felsen, Boden, Himmel mit Wolken, Wasser, ferne Bergketten (`assets/shaders/paint/*.wesl`, `src/paint/`).

## Musik (CC BY 4.0)
Lizenztext: [`LICENSES/CC-BY-4.0.txt`](LICENSES/CC-BY-4.0.txt). Geändert: lautheitsnormalisiert, als Ogg Vorbis kodiert.
- „Enchanted Valley“ (Titel) – Kevin MacLeod (incompetech.com), CC BY 4.0
- „Achaidh Cheide“ (Hof und Wiesen) – Kevin MacLeod (incompetech.com), CC BY 4.0
- „Evening Fall (Harp)“ (Dorf) – Kevin MacLeod (incompetech.com), CC BY 4.0

## Weitere Musik, Umgebungsklänge & Soundeffekte (CC0)
Vollständige Liste pro Datei: [`assets/audio/CREDITS.md`](assets/audio/CREDITS.md). Musik u. a. von Le Mandrill, Komiku, RandomMind und hc; Effekte u. a. von Kenney, rubberduck und artisticdude.

## Schriftarten (SIL Open Font License 1.1)
- **Cinzel** – Natanael Gama · https://github.com/google/fonts/tree/main/ofl/cinzel
- **Alegreya** / **Alegreya Sans** – Huerta Tipográfica · https://github.com/google/fonts/tree/main/ofl/alegreya

## Technik
- [Bevy Engine](https://bevy.org) 0.20 (MIT/Apache-2.0)
- **wgpu-hal** (gfx-rs, MIT/Apache-2.0) in `third_party/wgpu-hal/`, mit einer Änderung in `src/vulkan/descriptor.rs` (ein vom Treiber verweigertes Descriptor-Set kommt aus einem neuen Pool statt eines Absturzes; Mali-G68). Lizenztexte liegen dort bei.
