# Fallen

Was eine Runde Fixes gekostet hat, und die Regel, die es verhindert.

- **Wasserspiegel ist überall y = 0.** Ein Teich auf dem Hof muss tiefer als 0 liegen und der Hof selbst höher (Hof ≈ 1,9 m, Teichboden −2,2 m, Dorfplateau 4,2 m). Gelände nie unter 0 absenken, wo kein Wasser sein soll.
- **Shader kennen die Weltgröße.** `maps.wesl`, `air.wesl`, `actor.wesl` tragen die halbe Kartenbreite (1216) als Zahl. Der Test `shaders_know_the_size_of_the_world` prüft das; bei einer Größenänderung alle drei anpassen.
- **Headless starten:** Der Bot braucht `BEVY_ASSET_ROOT` auf den Repo-Ordner, sonst sucht Bevy die Assets neben der Binärdatei (`tools/autotest.sh` setzt es). Unter Linux braucht der Bau `libwayland-dev libxkbcommon-dev libudev-dev libasound2-dev`, zum Starten `libxkbcommon-x11-0`.
- **Regen gießt.** Tests, die Gießen prüfen, setzen `weather_tomorrow = Sun` vor dem Schlafen, sonst ist das Feld am Morgen schon nass.
- **Zeichen, die die Schrift nicht hat, sind einfach leer.** Bevy hat keinen Ersatz-Font: Ein `♥` oder `☀` im Text erscheint als Lücke, ohne Fehlermeldung. Symbole malen (`ui::icons`), nicht als Zeichen schreiben. Der Test `every_character_in_the_code_is_in_the_fonts` prüft alle Texte in Anführungszeichen gegen die drei Textschriften (Cinzel für Titel hat noch weniger Zeichen: keine Pfeile).
- **KayKit-Häuser:** Tür liegt auf +z; Drehung `face.x.atan2(face.y)`.
- **Ungenutzte Dateien wandern in die APK.** Alles unter `assets/` wird eingepackt. Pfade stehen als ganze Zeichenketten im Code (Klänge als Namenslisten in `audio.rs`); was dort nicht vorkommt, gehört gelöscht. Musik wird erst beim Abspielen gelesen: Ein neuer Name braucht seine Datei (Test `every_sound_has_its_file`).
- **Ein geänderter `Node` legt die ganze Oberfläche neu aus.** Positionen (`left`/`top`) nur schreiben, wenn sie sich geändert haben; Bevy prüft den Wert nicht selbst.
