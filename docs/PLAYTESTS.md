# Playtests

Jede Stufe wird von fünf synthetischen Testern geprüft (Game Tester, Game Dev, Publisher, Quest Dev, Pro Gamer), jeweils mit den Bot-Screenshots, dem Bot-Protokoll, dem Spielstand und dem Code. Ihre Befunde und was daraus wurde.

## v1.0 – Runde auf dem Papier (2026-12-18)

Grundlage: Code in `src/game/` und der Darstellung, Bot-Bilder aus Dorf und Mine (Haus-Bilder lagen noch nicht vor). Gespielter Verlauf: Tag 1 mit 500 T und 15 Rübensamen, erste Ernte an Tag 5, Ende Woche 1 etwa 2.000–3.000 T, Ende Saison 1 etwa 15.000–25.000 T (reicht für Hühnerstall und Kupferwerkzeug, Hausausbau gegen Ende). Mit Angeln oder Einmachgläsern ging alles drei- bis fünfmal schneller.

### Spieletester
- Verwelkte Pflanzen blieben für immer liegen; kein Werkzeug räumte sie weg.
- Speichern mitten in der Mine und neu laden: Figur auf dem Hof, aber das Spiel glaubt, sie sei in der Mine (nichts lässt sich mehr benutzen).
- Die Angel ging bei vollem Rucksack für immer verloren; ebenso Truhen, Geräte, Holz, Erz und Möbel.
- Das Bett ließ sich nie bewegen.
- Das Schwert traf auch ohne Energie.
- Heu konnte man nicht verschenken, obwohl Marta es mag.
- Talent „Waldläufer“ wirkte nicht.
- Falsche Hinweise: Handwerk-Menü zeigt volle Mengen trotz „Sparsam“, Marta zeigt volle Holz/Stein-Mengen trotz „Baumeister“, Abgabe-Satz auch bei Misserfolg, „noch 1 Tage“, „Sense“ statt „Sichel“, Schleim „für Dünger“, Vogelscheuche gegen Krähen ohne Krähen.
- Nach Umfallen in der Mine nach 23 Uhr folgte gleich der 2-Uhr-Kollaps.

### Spieleentwickler
- Jeder Befehl (auch abgelehnte und der Uhr-Takt) markiert den Spielstand als geändert; der Hof wird dann neu abgeglichen (mögliche Ruckler auf Handys).
- Viele Einzelobjekte auf vollem Hof; Mine mit 8 Lichtern.
- Kampf liegt in der Darstellung statt im Spielmodul.
- `give()` löscht bei vollem Rucksack still.
- Kein Speichern beim Pausieren auf Android.
- Halbfertig: Karte (Taste M tut nichts), Laterne ohne Licht, mehrere Möbel nirgends erhältlich.

### Publisher
- Erste 10 Minuten schön, aber ohne Führung; Ziel nur im Menü.
- Keine Karte auf einer 2,4-km-Insel: größter Frust.
- Dorf wirkt leer, Mine sehr dunkel; Haus, Tiere, Gewächshaus brauchen gute Bilder.
- Texte nicht neutral zur Spielfigur („die mit dem Hof“).
- Für einen Store fehlen: eigenes App-Symbol, englische Texte, Datenschutz, eigener Signierschlüssel als Secret.

### Quest-Designer
- 10 Story-Schritte, alle „zähle X“; nichts führt zu Mine, Tieren, Haus, Angeln, Gewächshaus.
- Aufhänger liegen bereit (Kunos Goldflosse, Brunos Glutgestein, Martas Tiere).
- Herzen über 3 bewirken nichts; wenige Sätze pro Person.
- Albrecht siezt, sagt nach Abgabe aber „Danke dir!“; Öffnungszeiten in Sätzen stimmen nicht.
- Aushang: Holz/Stein absurd gut bezahlt, Blumenkohl/Melone/Kürbis mit zu kurzer Frist.
- Greta verspricht Möbel, verkauft keine.

### Profi-Spieler
- Angeln ist energie-positiv und bringt 2.000–4.000 T am Tag ab Tag 1.
- Einmachglas: jede Rübe wird 180 T, jede wilde Beere 220 T.
- Dünger wirkt für immer.
- Werkzeugstufen lohnen sich kaum (nur 0,15 Energie weniger).
- Kochen vernichtet Wert; Kampfbeute fast wertlos; Mine lässt sich neu würfeln.
- Spätspiel ohne Ziele (keine Sammlung, kein Museum).
- „Händler“ gilt nicht für die Versandkiste.

### Was daraus wurde (v1.0)

- Umgesetzt: verwelkte Pflanzen wegräumbar (Sichel, Hacke, Spitzhacke); Laden nach Speichern in der Mine startet oben; Fundkiste statt Verlust; Kuno gibt eine neue Angel, wenn keine mehr da ist; Bett drehen und (mit zweitem Bett) aufheben; Schwert ohne Energie nur schwach statt Fehlermeldung; Heu verschenkbar; Waldläufer wirkt; Handwerk und Ställe zeigen die Talent-Mengen; Abgabe-Satz erst bei Erfolg (Albrecht siezt); „1 Tag“; Sichel; Schleim- und Vogelscheuchen-Text; neutrale Sätze (Bruno, Lina, Marta); Öffnungszeiten in Sätzen.
- Gleichgewicht: Angeln kostet 8 Energie, rohe Fische geben 3–5 und sind billiger; Einmachglas braucht etwa 100 T Ware je Glas; Dünger hält bis zur Ernte; Gerichte bringen mehr als ihre Zutaten; Aushang zahlt Holz/Stein angemessen und gibt langsam wachsenden Pflanzen 12–16 Tage.
- Neu: Karte mit Orten und Leuten; Ziel im HUD; Geschichte +5 Schritte (Angeln, Mine, Tiere, Kochen, Gewächshaus); bessere Hacke/Gießkanne arbeiten eine Reihe; Greta verkauft Möbel (je Jahreszeit); Speichern beim Wechsel in den Hintergrund (Android).
- Verschoben: Herzensereignisse und Feste (v2), Kampf ins Spielmodul (v1.5), englische Texte und Store-Vorbereitung (nur auf Anweisung).
