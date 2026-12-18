# Entscheidungen

Neueste oben. Jede mit Datum, Anlass und (wo vorhanden) den Worten des Nutzers.

- 2026-12-18 **Politur 3.1**: „Okay mir fehlt so bisschen Story und an die Hand nehmen, und gameplay ist auxh noch nicht so geil und HUD und wie die items aussehen im Menü und taskbar usw. Einfach das ganze game nochmal richtig polishen bitte“ → Runde 3.1: Geschichte, Führung, Spielgefühl, HUD, Symbole.
- 2026-12-18 **Geschichte**: Der Nutzer wählte „Das Glutlicht“: Der alte Leuchtturm von Glimmbach ist erloschen; mit den Dorfbewohnern bringt man das Licht zurück, in Kapiteln (Hof, Dorf, Insel/Mine, Leuchtturm). Umsetzung: Einleitung in vier Seiten, vier Kapitel mit Abschluss-Seiten, das Glutherz aus der Kiste der Bergleute (Ebene 50), Leuchtturm an der Nordküste mit vier Zuständen.
- 2026-12-18 **Führung**: Der Nutzer wählte „Geführter erster Tag“: Schritt für Schritt (hacken, säen, gießen) mit Zielanzeige oben links, Pfeil zum Ziel und Häkchen; danach immer ein sichtbares Ziel mit Wegweiser.
- 2026-12-18 **Eigene Balance-Wahl (dem Nutzer gemeldet)**: Brennt das Glutlicht, bringt alles Verkaufte 5 % mehr („die Schiffe kommen wieder“). Klein gehalten, damit es eine Belohnung ist und nichts verschiebt.
- 2026-12-17 **Grundlage**: Embervillage baut direkt auf Emberwake auf (Gelände, gemalter Look, Eingabe, Android, Diagnose), das Spiel selbst ist neu. „Ich möchte noch ein weiteres game haben und wir bauen direkt auf emberwake auf. Diesmal soll es aber mehr in die Richtung cozy gehen.“
- 2026-12-17 **Genre**: Cozy Farming- und Aufbau-Simulation mit offener Welt, prozeduralen Höhlen, Fähigkeiten und Talenten, Dorfbewohnern mit Aufträgen, Einkaufen/Verkaufen, Hofausbau, Tierzucht, Haus einrichten, Möbel kaufen und bauen, Craften. Vorbild ist das Genre („sowas wie luma island, coral island“), kein bestimmtes Spiel wird nachgebaut.
- 2026-12-17 **Welt**: „Auch eine so große map wie wir sie haben, ggf noch größer“ → Insel 2432 m Kartenquadrat (Emberwake: 2048 m), Rastergröße 2 m.
- 2026-12-17 **Geräte**: „Wieder tablet und mobile apks“ → zwei APKs (Tablet: Controller + Touch; Handy: Touch zuerst).
- 2026-12-17 **Versionsplan**: „Fang mit drei Versionen unter v1 an, dann v1, dann v1.5, dann v2, dann v3; v3 wirklich ohne Bugs spielbar.“ → v0.1, v0.2, v0.3, v1.0, v1.5, v2.0, v3.0; jede Stufe selbst geprüft mit Bot-Screenshots und synthetischen Testern (Game Tester, Game Dev, Publisher, Quest Dev, Pro Gamer).
- 2026-12-17 **Technik**: Spiellogik als reine Daten in `src/game/` (Befehle → Ereignisse, unit-getestet), Bevy nur für Darstellung und Eingabe. Spielstände als JSON mit Version, 3 Plätze, Speichern jeden Morgen.
- 2026-12-17 **Tag**: 6:00–2:00, 10 Spielminuten = 7 Sekunden (ein Tag ≈ 14 Minuten). Pflanzen wachsen nur gegossen. Um 2 Uhr umfallen kostet 10 % Geld (max. 1000).
