# Playtests

Jede Stufe wird von fünf synthetischen Testern geprüft (Game Tester, Game Dev, Publisher, Quest Dev, Pro Gamer), jeweils mit den Bot-Screenshots, dem Bot-Protokoll, dem Spielstand und dem Code. Ihre Befunde und was daraus wurde.

## v3.1 – Politur-Runde (2026-12-18)

Grundlage: die 3.1-Arbeit im Code (Geschichte, Führung, Spielgefühl, HUD, Symbole) und die Bot-Bilder des Laufs `story` (Einleitung, erster Tag, Leuchtturm, Finale).

### Spieletester
- Kein Hänger in der Geschichte: Das Glutherz lässt sich nicht verkaufen, verschenken oder versenden, ein zweites gibt es nicht.
- **Liegt das Herz in einer Truhe, schickt das Ziel weiter in die Mine.** Am Turm steht mit Herz in der Hand der falsche Satz. Es wird nur das erste fehlende Material genannt. Nach dem Entzünden tut A am Turm noch etwas.
- Alte Spielstände sehen die Einleitung nie.

### Spieleentwickler
- **Aufsteigende Schilder stauen sich im Laden** (die Spielzeit steht dort) und kommen beim Schließen alle auf einmal.
- Die goldene Zielmarke scheint durch die Geschichtsseiten. Beim Umblättern blitzt der neue Text einen Moment voll auf. Banner liegen über den Seiten.

### Publisher
- **Der Richtungspfeil ist nur ein Punkt**, damit fehlt das Kernstück der Führung.
- Nach dem Finale ist die Zieltafel leer. Den Leuchtturm sieht man unterwegs selten.

### Quest-Designer
- „mit A“ steht fest im Text (stimmt nur am Controller). „Aufzug“ und „Förderkorb“ gemischt. „die Jungen zogen fort“, „gut Freund“ klingen schief.
- Angeln zeigt auf Kuno und Kochen auf Greta, auch wenn Angel und Küche schon da sind.

### Profi-Spieler
- Die 5 % mehr beim Verkauf lassen sich nicht ausnutzen (Verkauf bleibt der halbe Kaufpreis). Der erste Tag lässt sich nicht überspringen, hält aber nichts auf.

### Was daraus wurde (v3.1)

- Ziel und Hinweise: Liegt das Herz in einer Truhe, sagt die Tafel das. Am Turm heißt es mit Herz „Zeig es zuerst Bruno“, alle fehlenden Dinge werden zusammen genannt, und ein brennender Turm tut nichts mehr. Angeln und Kochen zeigen nur noch auf Kuno und Greta, solange Angel oder Küche fehlen.
- Der Richtungspfeil ist jetzt gemalt (wie alle Symbole). Die Zielmarke zeigt sich nur in der Welt. Banner warten, bis die Seite gelesen ist. Umblättern blitzt nicht mehr.
- Höchstens sechs Schilder gleichzeitig, sie laufen auch im Menü weiter.
- Nach dem Finale steht „Dein Inselleben“ auf der Tafel.
- Texte: keine festen Tasten mehr, überall „Förderkorb“, „die jungen Leute“, „Freunde dich … an“.
- Offen (in `docs/IDEEN.md`): „Was bisher geschah“ für alte Spielstände, Kameraschwenk zum Turm am Kapitelende.

## v3.0 – Runde auf dem Papier (2026-12-18)

Grundlage: der 2.0-Stand, die v3-Arbeit im Code (Jahres-Test, Clippy-Aufräumen, Martas Öffnungszeiten) und die Bot-Bilder aus 2.0. Ziel dieser Runde: Was hält „ohne Fehler spielbar“ noch auf?

### Spieletester
- **Ein Spielstand, der nicht lädt, wird still überschrieben.** Der Titel zeigt den Platz als leer, ein Tipp legt einen neuen Hof an.
- Wenn die Kiste der Bergleute aufgeht, liegen Hinweise und Banner übereinander.
- Am Tierhof nennt die Absage keine Öffnungszeit, der Kistentext vergisst den Münzstapel.

### Spieleentwickler
- **Die neue Kamera springt an Hauswänden auf 3 m heran**, weil der Held selbst im „Haus-Zylinder“ steht. Der Zylinder hat außerdem kein Dach: Weit herausgezoomt rückt die Kamera über den Dächern herein.
- Der Jahres-Test kommt nie über den Vormittag hinaus. Läden, Abend und das Umfallen um 2 Uhr prüft er also nicht.
- Wer um 2 Uhr in der Mine umfällt, behält Reste der Mine im Spielstand.
- Der Jahres-Test prüft nicht, ob Gegenstände verloren gehen.
- Fehlgeschlagene Bot-Prüfungen sieht niemand. Küche, Förderkorb und Aushang bauen sich in jedem Bild neu.
- Der Suppentopf hat keinen Kollider.

### Publisher
- Für „ohne Fehler spielbar“ zählen am meisten: kein Spielstand darf verloren gehen, ein Tipp darf nichts Endgültiges tun, und die Kamera darf im Dorf nicht springen.

### Quest-Designer
- Absagen klingen je nach Laden anders. Die Suppensätze am Sommerfest sind uneinheitlich.

### Profi-Spieler
- **Auf dem Handy verkauft ein einziger Tipp den ganzen Stapel.** Ebenso wählt ein Tipp sofort ein Talent für immer, und Werkbank und Küche stellen Rezept 1 sofort her.
- Der Kampf ist weiter fair. Neue Ausnutzer gibt es nicht.

### Was daraus wurde (v3.0)

- **Spielstände:**
  - Vor jedem Speichern bleibt der alte Stand als Sicherung liegen. Lädt der Hauptstand nicht, lädt das Spiel die Sicherung.
  - Lässt sich beides nicht laden, zeigt der Titel den Platz als „Spielstand lässt sich nicht laden“. A zeigt den Fehler, X löscht. Ein neuer Hof legt sich dort nie mehr darüber.
- **Tippen:** In Laden, Werkbank, Küche und bei Talenten zeigt der erste Tipp nur, was es ist. Erst ein zweiter Tipp auf dieselbe Stelle (innerhalb von 4 Sekunden) kauft, verkauft, stellt her oder wählt.
- **Kamera:**
  - Häuser haben jetzt eine Dachhöhe. Die Wand, an der der Held selbst steht, zählt nicht.
  - Die Kamera fährt weich heran (statt zu springen) und nach Ortswechseln neu an.
  - Erst der Bot-Lauf zeigte: Beim Reden auf dem Dorfplatz verdeckte das Brunnendach die Figuren. Der Brunnen war als einziges Gebäude nicht eingetragen. Jetzt zählt auch er. Beim nächsten Lauf kam die Kamera dafür so nah, dass der Kopf der eigenen Figur das Gegenüber verdeckte. Deshalb schaut die Kamera jetzt zuerst steiler über das Dach und rückt nur heran, wenn das nicht reicht. Tests prüfen beides.
- **Spielmodul:**
  - Umfallen um 2 Uhr in der Mine räumt die Mine ganz auf.
  - Marta prüft ihre Öffnungszeit selbst und nennt sie in der Absage.
- **Jahres-Test:** zwei Spieljahre mit drei Seeds über den ganzen Tag (bis spät in die Nacht). Er speichert und lädt jeden Abend und mittags. Er prüft die Bilanz der Gegenstände bei jedem Tauschen, Einlagern und Versenden. Er geht bis Ebene 30 und tiefer in die Mine.
- **Oberfläche:**
  - Hinweise stehen jetzt unter dem Banner statt dahinter.
  - Küche, Förderkorb und Aushang bauen sich nur noch bei Eingaben neu auf.
- **Bots:** Sie schreiben Prüfungen („CHECK … ok/FAIL“), und das Testskript bricht bei einem FAIL ab. Die Szenen-Prüfung verlangt, dass die Szene zu Ende und das Fenster zu ist.
- **Sommerfest:** Ein Suppentopf mit Feuer ersetzt das Fass. Man läuft nicht mehr durch ihn hindurch.
- **Nach dem Release (3.0.1):** Die Bot-Läufe Dorf, Hof und Mine zeigten einen alten Fehler: Die Schrift hat kein Herz-Zeichen. Die Freundschaftsherzen im Gespräch waren deshalb seit v0.2 unsichtbar, und beim Tier stand „Mimi (0 )“. Das Herz ist jetzt ein gemaltes Symbol. Ein Test prüft jetzt jedes Zeichen in den Spieltexten gegen die Schriften.
- **Verschoben:** einheitliche Absagen aller Läden (es klingt nur anders, die Zeiten stimmen). Englische Texte und Store-Vorbereitung kommen nur auf Anweisung.

## v2.0 – Runde auf dem Papier (2026-12-18)

Grundlage: der 2.0-Arbeitsstand im Code und die Bot-Bilder `fest` (g01–g08). Den Fehler mit dem Glutwächter hat erst diese Runde gefunden: Die Spiel-Tests waren grün, aber das echte Spiel zeigte ihn nicht.

### Spieletester
- **Auf Ebene 50 fehlt der Glutwächter.** Die Meldung erscheint, aber die Ebene ist leer. Die Kiste lässt sich nie öffnen.
- Eine Kiste der Bergleute ist in der Mine nirgends zu sehen.
- In der Werkzeugleiste steht „Schwert (Glut-)“ statt „Glutschwert“.
- Wer in einer Herzensszene B drückt, bricht sie ab. Der Rest der Szene ist dann für immer weg.
- Am Sommerfest stehen „In den Topf geben“ und „Schenken: Melone“ nebeneinander. Man kann sich leicht vertun.
- Die Namen sitzen jetzt richtig über den Köpfen.

### Spieleentwickler
- Spiel und Darstellung bauen die Ebene getrennt. Die Darstellung kennt den Wächter deshalb nicht. Ein Test, der beide Seiten vergleicht, fehlt.
- Der Wächter kann auf einem Stein stehen.
- Der Kampf rechnet richtig: Energie, müde Schläge und Bisse. Alte Spielstände laden ohne Fehler.
- Die Schreinerei prüft im Spielmodul das Fest nicht.
- Wer einen Spielstand vom Festmorgen lädt, sieht kein Fest-Banner.
- Bei alten Spielständen mit vielen Herzen kommen drei Szenen direkt nacheinander.

### Publisher
- Die Feste sind der stärkste Teil von 2.0. Der geschmückte Platz sieht morgens und abends gut aus.
- Der Glutwächter ist das Aushängeschild von 2.0, und er fehlt. So kann 2.0 nicht raus.
- Den Rabatt von 10 % sieht man nirgends.

### Quest-Designer
- Mehrere Szenen versprechen etwas, das es nicht gibt: geräucherte Forellen, Kunos Glücksfisch an der Wand, Oles Keller, Linas Stein „vom Strand“, Martas Satz über „deine Tiere“ ohne Tiere, Selmas geheime Stelle. Dazu kommen die „Bäche“ beim Lachs.
- Bei Albrecht entscheidet das Spiel für den Spieler, ob man sich duzt.
- An Festtagen sagen die Leute ihre normalen Sätze.
- Das Banner des Lichterfests nennt den Wichtel nicht.
- Nach 22 Uhr steht im Tagebuch weiter „heute“.

### Profi-Spieler
- Der Wächter beißt erst aus 1,3 m, der Spieler trifft aus 3 m. Wer zurückweicht und zuschlägt, wird nie gebissen. Er beißt außerdem schwächer als ein Skelett auf Ebene 49.
- Beim Erntefest gewinnt jeder Kürbis den ersten Platz, ein Diamant aber auch. Wer einen Stein zeigt, bekommt trotzdem 150 Taler.
- Eine falsche Zutat im Topf kostet alle Freundschaftspunkte, ohne Rückfrage.

### Was daraus wurde (v2.0)

- **Glutwächter:**
  - Er erscheint im echten Spiel. Die Mine nimmt ihre Ebene jetzt aus dem Spielmodul, und ein Test sichert das ab.
  - Er steht auf freiem Boden. Hinter ihm steht sichtbar die goldene Kiste der Bergleute, die nach dem Sieg verschwindet.
  - Er beißt aus 2,2 m und mit 30 Schaden. Zurückweichen hilft nicht mehr.
- **Szenen:**
  - B blättert in einer Szene weiter, nichts geht verloren.
  - Pro Person gibt es höchstens eine Szene am Tag.
  - Die Texte von Kuno, Ole, Lina, Marta, Selma und Albrecht passen jetzt zum Spiel. Ole schenkt einen Kerzenständer statt eines zweiten Fasses.
  - Der Lachs zieht „aus dem Meer in den See“.
- **Feste:**
  - Jede Person hat eigene Sätze für Festtage.
  - Wer einen Laden hat, sagt: „Heute bleibt der Laden zu – heute wird gefeiert!“ Die Schreinerei hat im Spielmodul ebenfalls zu.
  - Über der zuständigen Person steht „(Fest)“.
  - Das Banner des Lichterfests nennt den Wichtel.
  - Das Fest-Banner kommt auch beim Laden eines Spielstands am Festtag.
  - Neben „In den Topf“ und „Wichtelgeschenk“ gibt es kein „Schenken“ mehr.
  - In den Topf kommt nur Essbares. Anderes lehnt Ole ab, und niemand verliert Punkte.
  - Beim Erntefest zählt nur Ernte: Feldfrüchte, Gesammeltes, Fisch, Tierisches und Eingemachtes. Für einen Platz unter den ersten drei gibt es Geld.
  - Am Marktstand kosten die Samen der laufenden Jahreszeit den normalen Preis.
  - Das Tagebuch springt nach 22 Uhr oder nach dem Mitmachen zum nächsten Fest.
- **Rabatt:** Der Laden zeigt „Freundschaftsrabatt: −10 %“. Er gilt für Waren, nicht für Tiere, Ställe, Hausausbau oder Upgrades.
- **Werkzeugnamen:** Es heißt jetzt „Glutschwert“ und nicht mehr „Schwert (Glut-)“.
- **Verschoben auf v3:**
  - Tierkauf und Stallbau im Spielmodul an die Öffnungszeiten binden.
  - Ein echter Suppentopf statt des Fasses.
  - Die Kamera in Gesprächen nicht hinter Dächern.
  - Bäume, die die Figur verdecken.
  - Ein Jahres-Test mit Speichern und Laden an jedem Tag.
  - Bots, die ihre Prüfungen selbst ins Protokoll schreiben.
- **Textprüfung (neu):** Ein Test liest alle Sätze und prüft, dass Anführungszeichen auf- und zugehen, dass Albrecht niemanden duzt und dass jede Zeile ins Gesprächsfenster passt. Er fand einen Festsatz, in dem Albrecht duzte. Albrecht hat jetzt eigene Festsätze.
- **Glutwächter wartet:** Er bleibt bei seiner Kiste und kommt erst, wenn man näher als 7 m herangeht.

## v1.5 – Runde auf dem Papier (2026-12-18)

Grundlage: Code von 1.0 und der 1.5-Arbeitsstand, Bot-Bilder `home`, `work`, `mine`, `village`. Das Sammelbuch und das Tagebuch mit Wünschen wurden nur im Code geprüft, im Bot erst nach den Fixes (Lauf `friends`).

### Spieletester
- Die Wünsche der Freunde sind schön. Man merkt aber nicht, wann ein neuer Wunsch da ist: Es gibt keinen Hinweis und kein Zeichen über dem Kopf.
- Heu kann man Marta im Gespräch immer noch nicht schenken.
- Am Aushang gibt A eine angenommene Bitte sofort zurück, ohne Nachfrage.
- Im Sammelbuch stehen keine Namen, und es gibt keine Tipps für dunkle Felder.
- „Hat dir etwas vor die Tür gelegt“ stimmt nicht, das Geschenk liegt im Rucksack.
- Ebene 50 heißt „ganz unten“, aber die Leiter geht weiter.
- Wer nach 1 Uhr in der Mine umfällt, fällt um 2 Uhr gleich noch einmal um.
- Am Hofteich verdecken Bäume die Figur. Die Mine ist sehr dunkel.

### Spieleentwickler
- Erfüllte Wünsche werden als Platz in der Liste gespeichert. Ändert sich die Liste später, sind alte Spielstände kaputt. Es braucht eine feste Kennung.
- Bei alten Spielständen ist das Sammelbuch leer. Beim Laden kommt dann eine Flut von Hinweisen, und die Hinweisliste räumt in einem Bild nur einen alten Hinweis weg.
- Geräte nehmen die Ware aus dem ganzen Rucksack, die Qualität des Ergebnisses kommt aber vom Stapel in der Hand. Das ist ein Gold-Trick.
- Die Gießkanne füllt jetzt auch auf, wenn man vor einem Beet am Teichrand steht.
- Der Kampf liegt weiter in der Darstellung, nicht im Spielmodul.

### Publisher
- Version 1.5 liefert, was 1.0 fehlte: Gründe, ins Dorf zu gehen, und ein Ziel für das lange Spiel.
- Ein neuer Wunsch braucht einen eigenen Moment im Spiel, zum Beispiel ein Banner.
- Goldflosse und die Kiste der Bergleute eignen sich gut für Bilder.
- Für einen Store fehlen weiter: englische Texte, App-Symbol, Datenschutz und ein eigener Schlüssel.

### Quest-Designer
- Albrecht und Lina haben nur einen Wunsch, alle anderen zwei.
- Belohnungsrezepte laufen oft ins Leere, weil man sie schon kennt oder im Wirtshaus kaufen kann.
- Selmas Morchel-Text, Kunos Bäche, Oles „auf die Karte setzen“ und Brunos „Glutgestein“ widersprechen dem Spiel.
- Oles Eintopf hängt an der Frühlingskartoffel.
- Wünsche in der Ich-Form klingen wärmer. Ab 7 Herzen passiert nichts mehr.

### Profi-Spieler
- Gold-Trick: Mit einer Gold-Beere in der Hand gibt es beliebig viel Gold-Marmelade, ebenso mit Milch und Wolle.
- Melone und Kürbis verlieren im Einmachglas an Wert.
- Kisten-Rausch bis Ebene 50 in den ersten Wochen: bringt viel, ist aber Balance und kein Fehler.

### Was daraus wurde (v1.5)

- **Behoben:**
  - Geräte nehmen zuerst die Ware aus der Hand, und das Ergebnis bekommt die schlechteste eingesetzte Qualität. Damit ist der Gold-Trick weg.
  - Heu lässt sich im Gespräch verschenken.
  - Wünsche haben feste Kennungen.
  - Alte Spielstände füllen das Sammelbuch aus Rucksack und Truhen, ohne Flut von Hinweisen. Mehrere neue Seiten werden als ein Hinweis gemeldet, und die Hinweisliste bleibt bei vier.
  - Wer nach 1 Uhr in der Mine umfällt, wird direkt ins Bett gebracht. Es gibt nur eine Strafe.
  - Die Gießkanne füllt nur direkt am Ufer auf. Nur die Angel reicht weiter.
- **Neue Wünsche sind sichtbar:**
  - Ein Banner sagt „Kuno hat eine Bitte an dich“.
  - Über dem Kopf steht ein rosa „(Bitte)“.
  - Das Tagebuch erklärt, ab wann Freunde fragen.
- **Belohnungen:**
  - Gespräch und Tagebuch zeigen den Lohn.
  - Wer das Rezept schon kennt, bekommt stattdessen zwei Portionen.
- **Sammelbuch:**
  - Der Reiter heißt „Sammelbuch“.
  - Mit dem Cursor sieht man den Namen und die Beschreibung, bei unbekannten Seiten einen Tipp.
- **Texte:** Alle Wünsche stehen in der Ich-Form. Korrigiert sind Morchel (Frühling und Herbst), Forelle (Teich, See, Meer), Pilzpfanne, Gläser, Dorffest statt Erntefest, Goldflosse (ab Angeln Stufe 5), Brunos Glutkern, „Nachwuchs bei deinen Tieren“, „hat dir heute früh etwas geschenkt“ und „Auf Ebene 50“.
- **Neue Wünsche:** Albrecht (Glocke, 2 Goldbarren) und Lina (Honig für Oma).
- **Gleichgewicht:**
  - Am Aushang gibt es keine langsamen Pflanzen mehr in den letzten 10 Tagen einer Jahreszeit.
  - Fischeintopf braucht Mehl statt Kartoffel, das geht das ganze Jahr.
  - Melone und Kürbis kommen nicht mehr ins Einmachglas. Sie bringen frisch mehr ein.
- **Rückfrage:** Am Aushang kommt vor dem Zurückgeben die Frage „Wirklich zurückgeben?“.
- **Verschoben:**
  - Kampf ins Spielmodul (v2).
  - Bäume, die die Figur verdecken, durchsichtig machen (v2).
  - Hellere Mine (v2).
  - Herzen 7–10 mit Ereignissen und Festen (v2).
  - Store-Vorbereitung (nur auf Anweisung).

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
