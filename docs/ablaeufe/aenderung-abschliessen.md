# Ablauf: eine Änderung abschließen

1. **Beleg passend zur Art der Änderung:**
   - Bugfix: Test, der auf dem alten Code fehlschlägt und auf dem neuen besteht (alte Datei kurz zurücklegen, nie `git stash`).
   - Umbau ohne Verhaltensänderung: Fingerabdrücke aller Tests vorher und nachher gleich.
   - Aussehen: Vorher-nachher-Bilder in voller Größe, selbst angesehen (Ablauf Grafikänderung).
   - Leistung: Zahlen vorher und nachher, abwechselnd gemessen, schlechteste Bilder.
2. **Die Tests, die zu dieser Änderung gehören** (siehe AGENTS.md); für sichtbare Änderungen `tools/autotest.sh farm` und `tour`, dazu `cargo fmt --check` und `cargo clippy -- -D warnings`. Bei Prüfskripten die letzte Zeile lesen, nicht nur den Exit-Code.
3. **Code entfernt?** Das echte Spiel auf jeder Zielplattform starten (nativ, Android-Schalter `EMBERVILLAGE_ANDROID=1` und `EMBERVILLAGE_PHONE=1` am Rechner) und nach jedem entfernten Namen suchen.
4. **Version neu lesen, dann erhöhen**, Changelog-Eintrag für Spieler in einfachen Sätzen ohne Dateinamen.
5. **Dateien einzeln stagen**, Commit mit technischer Beschreibung.
6. **`docs/STATUS.md` aktualisieren**: was erledigt ist, was auf den Nutzer wartet. Was nicht mehr stimmt, löschen.
7. **Bei einer spielbaren Stufe:** Eintrag oben in `docs/AUSPROBIEREN.md` (was drücken, worauf achten, welche Frage es beantwortet).
8. **Hat die Arbeit eine Runde Fixes gekostet?** Ein, zwei Zeilen in `docs/FALLEN.md`: was passiert ist, welche Regel es verhindert.
9. **Bericht an den Nutzer:** was sich im Spiel geändert hat, welche Tests liefen und was herauskam, was nicht geprüft werden konnte (z. B. nur auf dem Gerät), Bilder bei sichtbaren Änderungen.
