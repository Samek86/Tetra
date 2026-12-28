# Änderungsverlauf

Wird von `cargo xtask version` aus den Dateien in `.changeset/` erzeugt. Die englische Fassung ist [CHANGELOG.md](CHANGELOG.md).

## 0.4.10 (2026-12-28)

### Fehlerbehebungen

- Komprimieren fragt jetzt zuerst: den Namen des Archivs, das Format (ZIP, 7z oder TAR.GZ, mit TAR, TAR.ZST, TAR.BZ2 und TAR.XZ unter den erweiterten Einstellungen), die Komprimierungsstufe und, wo das Format es erlaubt, ein Kennwort (ZIP und 7z; 7z kann auch die Dateinamen verschlüsseln), das Aufteilen in Teile (ZIP und 7z) und einen Integritätstest, der das fertige Archiv vor der Veröffentlichung zurückliest. TAR.XZ, TAR.BZ2 und TAR.ZST werden jetzt in Tetra selbst erstellt und gelesen statt über die libarchive von Windows, TAR.LZ4- und TAR.BR-Archive sowie geteilte Sätze aller Formate öffnen sich als Ordner, und Namen wie .cbz, .cbt, .cb7, .cbr, .epub, .jar und .apk werden als die Archive erkannt, die sie sind; ein EPUB zeigt in der Vorschau weiterhin sein Cover. Der Fortschritt zeigt Prozent, Restzeit und Geschwindigkeit und kann pausiert werden.
- Viele kleine Korrekturen: FTP-Ordner listen ihren Inhalt statt sich selbst, Kopien zu und von Servern und Telefonen behalten ihr Änderungsdatum, und das Ablegen von Dateien aus einem Archivmanager friert nicht mehr alle Fenster ein, während sie entpackt werden (Dateien, die ein Programm nur verschieben lässt, werden auch genommen). In der Spaltenansicht haben Einträge in der übergeordneten Spalte ihr eigenes Kontextmenü, Umbenennungsfeld und Tastaturbefehle, und ein Laufwerk dort hat sein Seitenleistenmenü. Angeheftete Start- und andere Seiten kommen als Seite zurück, ein Tab auf Downloads oder einem anderen eigenen Ordner zeigt dessen Symbol, und ein Tab verlässt einen Ordner, dessen übergeordneter anderswo gelöscht wurde. Windows Terminal startet über seinen Ausführungsalias, ein Druckserver wird an den Explorer übergeben, Telefon- und Serverordner öffnen in einem neuen Fenster, und Deinstallieren ohne Programmdatei gibt jedes Ordnerverb zurück. Die eingeklappte Seitenleiste zeigt einen Ort ohne Laufwerksbuchstaben als Symbol, der aktuelle Ordner wird auch unter Netzwerk ins Bild gerollt, Tab nach einem ganzen Ordnernamen in der Pfadleiste geht hinein, gemischte Ordner bleiben beim Gruppieren nach Größe in einer Gruppe, Umschalt+Rücktaste löscht in Textfeldern, Ziehen aus dem Umbenennungsfeld behält die Stelle im Namen, und Tastenkürzel werden bei Layoutwechsel neu gebunden. Kleine Bilder zeigen sich im Vorschaubereich in eigener Größe, Blattzeilennummern bleiben am Ende neben ihren Zeilen, Schalter, Tasten und der Problembericht werden unter der Maus gelesen, eine angeheftete Menüzeile behält ihren Zugriffsschlüssel, und das Hauptmenü sagt nichts, wo es keine anderen Einträge hat.
- Ein Laufwerk, dem der Suchindexer folgt, lässt sich wieder auswerfen. Kennwortgeschützte RAR-Dateien werden nicht mehr als unlesbarer Inhalt geschrieben oder als beschädigt gemeldet: Tetra sagt, dass es sie nicht entsperren oder lesen kann, und bietet ein anderes Programm an. Eine IME-Komposition bleibt in dem Feld, in dem sie begonnen wurde, und kann keinen Namen löschen, der gerade umbenannt wird. FTP-Namen werden in der Codepage des Systems gelesen, und Dateien auf Servern, die Pfade ablehnen, lassen sich wieder öffnen. Ein erneuter Versuch als Administrator wiederholt nur, was abgelehnt wurde, ein teilweise fehlgeschlagenes Ausschneiden bleibt für den Rest ausgeschnitten, und Einfügen über ein Linkkabel geht. Außerdem: Eigenschaften öffnet auch die rechte Alt-Taste (AltGr), angeheftete Untermenüs behalten ihren Pfeil, Orte in der Seitenleiste und Hinweise in den Einstellungen folgen einem Sprachwechsel, kein Tooltip verdeckt die Stelle, an der gerade etwas abgelegt wurde, die Radeinstellung „eine Bildschirmseite“ blättert eine Seite, gezogene Start-/Einstellungs-Tabs zeigen ihr eigenes Symbol, die Spalte „Ursprünglicher Ort“ im Papierkorb bleibt beim Breitziehen, Hintergrundbilder brauchen weniger Speicher, ein breites Leerzeichen zeigt die Vorschau, Tab kann ein Tastenkürzel sein, Alt-Code-Zeichen piepen nicht, Tooltips erreichen Screenreader, Umbenennen über Fotos zeigt den ganzen Namen, Favoriten lassen sich immer aus ihrem Menü entfernen, die Win+E-Einstellung heißt, wie sie wirkt, und neue Verknüpfungen folgen Explorers Benennungseinstellungen.
- Eine Runde Korrekturen: Der Suchindex baut sich nicht mehr immer wieder neu auf, während sich Dateien ändern, das Regal behält jeden hineingelegten Eintrag (egal wie viele), und beim Hochladen auf einen FTP-Server, der pausiert, werden Teile der Datei nicht mehr zweimal gesendet. Der Papierkorb lässt sich über eine Sortieren-Schaltfläche in seiner Befehlsleiste sortieren, ein Auswahlrahmen lässt sich von der leeren Fläche einer Zeile aus ziehen, und sein Kontextmenü zeichnet Ausschneiden richtig. Das Tray-Symbol kommt nach einem Neustart des Explorers zurück, ein während des Verbindens getrenntes Laufwerk hinterlässt keine hängende Zeile mehr, und die Schaltfläche für Vorgänge erscheint jetzt auch auf Start, Einstellungen und den anderen Seiten. Größen in den Details sind so groß wie der übrige Text, Umbenennen direkt nach „Alles auswählen“ funktioniert, und die Ansicht jedes Ordners wird ohne Grenze gemerkt. HEIC-, JPEG-XL- und Kamera-RAW-Bilder erscheinen auf Ordnersymbolen, die eigenen Symbole der Programme auf Netzlaufwerken, ein PDF, das Tetra nicht lesen kann, zeigt die Miniaturansicht eines anderen Programms, und der Miniatur-Helfer startet auf einem zweiten Weg, wenn der erste fehlschlägt. Zip-Passwörter werden auch in den Codepages des Systems versucht, von der Cloud-Synchronisierung ausgeschlossene Dateien bekommen kein grünes Häkchen mehr, und kein Helferprozess kann ein offenes Archiv gesperrt halten.
- Bilder öffnen sich jetzt in Tetras eigenem Betrachter: „In Tetra öffnen“ in Vorschau und Quick Look öffnet ein eigenes Fenster mit Drehen, Spiegeln, Diashow, Miniaturleiste, GIF/WebP-Animation, cursorzentriertem Zoom und schnellem Vorladen der Nachbarn. Die neue Seite Einstellungen › Dateien öffnen wählt je Art (PDF, Markdown, Bilder samt Kamera-RAW), ob ein Doppelklick den Tetra-Betrachter, die Windows-Standard-App oder ein benanntes Programm öffnet; die Voreinstellung behält das bisherige Verhalten, Windows-Standardprogramme bleiben unverändert.
- Korrekturen zur Bildbetrachter-Beschleunigung nach adversarialer Prüfung: Ein vergrößertes Fenster blockiert die gezoomte Volldekodierung nicht mehr, in einem kleineren Fenster zwischengespeicherte Bilder werden im größeren Fenster aufgewertet, Zoomen während der EXIF-Vorschau behält dieselbe Vergrößerung, wenn das Bild ankommt, Miniaturen und die Volldekodierung sind wieder exakt statt kleiner als verlangt, ein gefälschter EXIF-Vorschau-Header kann keine riesige Zuweisung erzwingen, und veraltete Warteschlangenarbeit liest keine Cloud-Platzhalter ungefragt
- Der Bildbetrachter ist deutlich schneller: Die eingebettete JPEG-Vorschau erscheint, während das Bild dekodiert wird, Fotos werden nahe der Fenstergröße statt ganz dekodiert, viel mehr Nachbarn bleiben dekodiert (nach Speicher bemessen, die fernsten zuerst verworfen), und schnelles Blättern lässt keine Dekodierungen übersprungener Bilder zurück und dekodiert keine Datei zweimal
- Sperrprüfung: Im Kontextmenü einer Datei oder eines Ordners sehen Sie, welche Programme sie geöffnet haben (Name, EXE, PID, Benutzer, gesperrter Pfad). Sie können aktualisieren, als Administrator erneut suchen, einen Task beenden (die Zeile von Tetra schließt nur die Vorschau; Systemprozesse bleiben deaktiviert) oder unter Erweitert nur die Handles zwangsweise schließen. „Beenden und löschen“ fragt zuerst und verschiebt die Elemente dann in den Papierkorb. Scheitert Löschen oder Umbenennen, weil etwas die Datei verwendet, zeigt Tetra diese Programme mit Abbrechen und Sperre prüfen; sind die Halter weg, läuft das ursprüngliche Löschen oder Umbenennen erneut.
- Markdown nutzt jetzt standardmäßig die volle Breite, wie in PoitoMark2: Die Einstellung „Text in voller Breite anzeigen“ (standardmäßig an), die Taste F7 und die Schaltfläche in der Symbolleiste des Markdown-Betrachters wechseln zwischen voller Breite und der zentrierten 840px-Karte. Quick Look folgt derselben Einstellung.
- Markdown liest sich jetzt genau wie im Ansichtsmodus von PoitoMark2, hell und dunkel: dieselben Überschriften mit Falt-Chevrons, Listen und Kontrollkästchen, Zitate und Callouts, Codeblöcke mit Sprachchip und Kopierschaltfläche, Tabellen und Seitenkolumne. Vorschau und Quick Look zeigen es ebenso, und „In Tetra öffnen“ öffnet Tetras eigenen Markdown-Betrachter mit Zoom, Suche, Textauswahl und automatischem Neuladen bei Dateiänderungen.
- Ctrl+Mausrad im Markdown-Betrachter zoomt jetzt in die richtige Richtung: nach oben vergrößern, nach unten verkleinern, wie überall sonst in Tetra.
- Der Nightly-Updatekanal ist weg: In den Einstellungen gibt es nur noch Stable und RC. Eine gespeicherte Nightly-Auswahl wechselt zu RC, sodass diese Installationen weiter Updates erhalten.
- Bildlaufleisten lassen sich leichter greifen: Der Griff ist überall breiter und sitzt etwas weiter innen, sodass Ziehen nicht mehr zur Größenänderung des Fensters oder der Quick-Look-Karte wird. Auch die Markdown- und PDF-Betrachterfenster zeigen jetzt Bildlaufleisten. Über einer Bildlaufleiste ist der Zeiger ein Pfeil, kein Text-I-Balken.
- Behoben: Dateien auf dieser Festplatte zeigten in den Ergebnissen der Unterordnersuche eine Cloud-Markierung, die auch ihre Vorschau blockierte. Die Nur-online-Markierung des Index wird jetzt wie bei der Suche auf „Dieser PC“ an der Datei selbst geprüft.
- Beenden direkt nach dem Öffnen, Schließen oder Verschieben eines Tabs verliert diese Änderung nicht mehr: Die beim Beenden offenen Tabs werden so gespeichert, wie sie dann sind, und die Sitzung wird vor dem Prozessende geschrieben statt gegen ein 200-ms-Limit zu laufen
- Beim Ziehen eines Tabs an einen Bereichsrand wird nun genau die Hälfte des Bereichs eingefärbt, in der der neue Bereich geöffnet wird, statt eines nach rechts und unten verschobenen Rechtecks
- Tetra startet jetzt standardmäßig mit den Tabs der letzten Sitzung: Bestehende Einstellungen werden beim Aktualisieren einmal auf „Letzte Tabs“ (Einstellungen › Start › Neue Fenster öffnen mit) zurückgesetzt, und die Voreinstellungen der Willkommensseite ändern das nicht mehr. Wer danach in den Einstellungen einen anderen Start wählt, behält ihn
- Textschärfe (Einstellungen › Aussehen): Wählen Sie, wie jeder Buchstabe gezeichnet wird — Standard, Scharf (Glyphen bei üblichem Abstand auf ganze Pixel angepasst) oder Wie der Datei-Explorer (dessen Anpassung und Abstand) — und die Stärke des normalen Texts: Normal (400), Etwas fetter (450) oder Mittel (500). Ein Vorschausatz zeigt die Änderung sofort, Menüs eingeschlossen, ohne Neustart. Die Vorgaben behalten das bisherige Aussehen.
- Die Standard-Textstärke ist jetzt 450 (Einstellungen › Aussehen › Textschärfe): Die Auswahl ist Etwas dünner (400), Standard (450) und Etwas fetter (500), und bestehende Einstellungen wechseln einmal zum Standard. Wer danach wieder 400 wählt, behält es.
- Härtung der Markdown-, Bild- und PDF-Viewer nach einer adversarialen Prüfung: Tief verschachteltes Markdown stürzt den Parser nicht mehr ab, der Markdown-Viewer liest mit harter Größengrenze und zeigt UTF-16- und Legacy-Dateien korrekt. Automatisches Neuladen stapelt keine Arbeiter mehr und verliert keine Bildtexturen; Ordnerbilder sind begrenzt und können den Ordner über Links nicht verlassen. Der Bild-Viewer lehnt SVGs mit Verweisen auf externe Dateien ab, lädt beim Vorabladen keine Cloud-Platzhalter herunter und zeigt keine versteckten Nachbarn, löscht ein fehlgeschlagenes Bild statt das vorherige unter neuem Namen zu zeigen, begrenzt seinen Miniatur-Cache und passt Panoramen vollständig ein. Der PDF-Viewer zeichnet eine Seite nach der anderen (neuester Zoom gewinnt), begrenzt extrahierten Text und Suchtreffer, liest mit harter Grenze, extrahiert Text nur bei der Suche und unterscheidet Laden, Fehler und keine Treffer.
- XAML-Dateien lassen sich jetzt als Text vorschauen, ebenso die anderen XML-förmigen Quell- und Projektdateien (axml, csproj, props, targets, config, storyboard, xib, plist und Verwandte). Auch eine Datei mit unbekannter Endung wird vorgeschaut, wenn ihr Inhalt reiner Text ist.

## 0.4.9 (2026-12-25)

### Fehlerbehebungen

- Komprimieren, Entpacken sowie Kopieren oder Verschieben aus einem Archiv an einen Ort, an dem nur Administratoren schreiben dürfen (`C:\`, Program Files), fragt jetzt vorher um Erlaubnis, statt zu scheitern.
- Viele Korrekturen und kleine Verbesserungen: Ein Update, das Administratorrechte braucht, sagt das und bietet an, als Administrator zu aktualisieren; Programme und Verknüpfungen lassen sich in die Favoriten ziehen; ein Befehl kann mehrere Tastenkürzel haben; ein kaputter Einstellungswert setzt nicht mehr alle Einstellungen zurück; Skripte (.py, .vbs, .js...) lassen sich auf einen Ordner ziehen, um dort zu laufen; beim Entpacken in den Ordner selbst wird bei bereits vorhandenen Namen gefragt (Beide behalten, Ersetzen, Überspringen), statt sie still zu überspringen, und ein Passwort, das nach einem Ordnerwechsel eingegeben wird, entpackt weiterhin dorthin, wo gefragt wurde; Suchergebnisse lassen sich an Ort und Stelle umbenennen; die Windows-Fotoanzeige geht Bilder in der Reihenfolge der Ansicht durch; solange ein Menü offen ist, wirkt die Tastatur auf das Menü, nicht auf die Liste dahinter; das Anheften eines von zwei gleichnamigen Befehlen löst den anderen nicht; die Schaltfläche „+“ sagt, was sie tut; ein wieder geöffneter Tab behält seinen Verlauf für Zurück und Vorwärts; „Neuer Ordner“ bleibt in der Symbolleiste, während Einträge ausgewählt sind; in der Schnellansicht nimmt „Alles auswählen“ den gezeigten Text; Bildschirmleser lesen Daten so, wie die Datumseinstellung sie zeigt; das Symbol eines Programms oder einer Verknüpfung füllt seine Kachel in der Fotoansicht; der Papierkorb sagt, wie viele Einträge nicht gelesen werden konnten; ein Netzlaufwerk, das Windows kennt, aber nicht verbunden hat, wird als nicht verbunden aufgeführt und verbindet sich beim Öffnen; und eine Adresse ohne Server bekommt keine Vorschläge.
- Ordner zeigen überall ihr eigenes Symbol, die Suche eines Tabs kommt mit dem Tab zurück, und die Liste kann Länge- und Bitrate-Spalten für Musik und Video zeigen. Quick Look wechselt mit den Pfeiltasten zur nächsten Datei, per Touch lassen sich Dateien in andere Programme ziehen und mit Wischen auswählen, und „Verknüpfung einfügen“ kommt ins Ordnermenü. SFTP-Server, die nur mit altem SHA-1 signieren können, werden abgelehnt, bis Sie sie erlauben, ein Ordner auf einem Laufwerk, das Tetra nicht sehen kann, bleibt im Explorer, und der Papierkorb sagt in einer eigenen Zeile, wenn einige Elemente nicht gelesen werden konnten.
- Eine Runde Fixes aus Arke 0.15.0: Das Überwachen eines Netzwerkordners riskiert keinen Bluescreen mehr, ein Repository, dessen Aufzeichnungen auf einen Server zeigen, wird nicht mehr dorthin verfolgt, importierte Einstellungen zeigen die Programme, die sie ausführen würden, bevor eines übernommen wird, eingefügte virtuelle Dateien werden nicht mehr still gekürzt, und eine nicht lesbare Einstellungs-, Regal-, Ordneransichts-, Suchverlaufs-, Sitzungs- oder Tag-Datei wird beiseite kopiert statt überschrieben — Einträge einer späteren Version bleiben, wie sie waren. Kurz vor dem Beenden geänderte Tags werden gespeichert, Shift+Entf in einem Textfeld erreicht die Dateiliste nicht mehr, ein Semikolon in einem Pfad beendet keinen Windows-Terminal-Befehl mehr, Win+E öffnet nach dem Abschalten des Ordner-Handlers wieder den Explorer, gedrückt gehaltenes Enter wiederholt kein Öffnen mehr, Alles auswählen in einer langen Vorschau kopiert wirklich alles, ein übrig gebliebenes Teil-Zip stoppt die nächste Komprimierung nicht mehr, der Seitenleistenbaum zeigt seine ersten Ordner nach Namen, Namen angehefteter Tabs überleben ein abgebrochenes Ziehen, Listenspalten lassen Platz für Statusmarken, und Strg+T heißt nach dem, was die „+“-Schaltfläche tut.
- Beim Konvertieren lassen sich jetzt die Details für Bilder zu PDF und PDF-Seiten zu Bildern einstellen: Mehrere Bilder können ein PDF werden (Seitengröße, Ausrichtung, Anpassung, Rand und Qualität), und die Seiten eines PDFs können mit bis zu 600 dpi PNG-, JPEG-, WebP- oder TIFF-Dateien werden, mit Seitenbereich und optionalem Ordner mit dem Namen des Dokuments.

## 0.4.8 (2026-12-24)

### Fehlerbehebungen

- Im PDF-Viewer von Tetra blättert das Mausrad jetzt durch die Seiten (eine vergrößerte Seite scrollt zuerst und blättert an ihrem Ende weiter). Strg+Mausrad zoomt um den Zeiger, und auch ein Touchpad-Pinch zoomt.
- Lange Namen auf Kacheln umbrechen Zeichen für Zeichen und füllen beide Zeilen. Was trotzdem abgeschnitten ist, erscheint vollständig, wenn der Zeiger kurz darauf ruht.

## 0.4.7 (2026-12-24)

### Fehlerbehebungen

- Die PC-weite Suche bleibt ohne vollständigen Neuaufbau aktuell: Jedes Laufwerk hat einen eigenen Index, Änderungen werden fortlaufend übernommen. Unter Einstellungen › Suche lässt sich ein Standardausschluss zurücknehmen oder lassen sich mehrere häufig geänderte Ordner auf einmal ausschließen.
- PDFs lassen sich jetzt richtig öffnen, nicht nur in der Vorschau: Der Vorschau-Bereich und Quick Look zeigen die Schaltflächen „In Tetra öffnen“ und „Mit Standard-App öffnen“. Tetras eigener PDF-Viewer blättert, zoomt, wählt Text aus und kopiert ihn und findet Text mit Strg+F; die andere Schaltfläche übergibt die Datei an die mit PDFs verknüpfte App.
- Videos lassen sich jetzt auch über das Kontextmenü konvertieren: MP4, MOV, MKV und WebM zu MP4, einem animierten GIF oder einem animierten WebP, neben dem Original. Umschalt+Klick stellt Qualität und Skalierung ein.

## 0.4.6 (2026-12-23)

### Fehlerbehebungen

- Die Suche findet jetzt auch eine koreanische Silbe, die noch zusammengesetzt wird, Miniaturansichten im Netzwerk entstehen für Dateien jeder Größe (auch große Office-Dokumente), Ordnergrößen zählen auch Ordner über 260 Zeichen, und die sortierte Spalte erneut zu wählen kehrt die Reihenfolge um. Suche in Unterordnern, Ordnergrößen, Miniaturen und Sitzung brauchen außerdem weniger Speicher und schreiben seltener auf die Platte
- Ordner öffnen sich weiter in Tetra, wenn seine exe im Betrieb verschoben oder umbenannt wird, und eine nicht installierte Kopie gibt Ordner beim Beenden an den Explorer zurück; beim Umbenennen auf einen vergebenen Namen wird gefragt, lange Pfade werden richtig verschoben und rückgängig gemacht, und das Protokoll enthält keine Pfade und Dateinamen mehr
- Viele Korrekturen aus Arke 0.14.2: Fenster öffnen sich wieder an ihrer Stelle, versteckte Fenster antworten wieder, Popups erscheinen auf dem richtigen Monitor, Enter in einer Einstellungsliste stürzt nicht mehr ab, Miniaturansichten über das Netzwerk warten auf Kopien und nutzen nur eine Kopie der Bilddekoder, die GPU wird losgelassen, solange der Nutzer weg ist, Doppelklicks auf die Titelleiste folgen der Systemregel, ein Ordner öffnet sich in einem Tab, der Papierkorb folgt seinen Ordnern, und eine Statuszeile kann vorgelesen werden
- Die zuletzt verwendeten Dateien auf der Startseite haben jetzt kleine Tabs: Zuletzt verwendet, Zuletzt geändert und AutoWiederherstellen, das Office-Dateien zur automatischen Wiederherstellung und ungespeicherte Dateien (Excel, PowerPoint, Word) leicht auffindbar auflistet
- Ein Bild rechtsklicken und Konvertieren wählen, um daneben ein JPEG, PNG, WebP, AVIF, JPEG XL, TIFF, BMP, GIF, ICO, QOI oder PDF zu speichern. Umschalt+Klick stellt Qualität und Skalierung ein

## 0.4.5 (2026-12-22)

### Fehlerbehebungen

- Wenn Tetra auf einen unerwarteten Fehler stößt und schließen muss, zeigt es jetzt einen Dialog mit dem Grund und dem Ort, an dem die Details protokolliert wurden, statt lautlos zu verschwinden; die Meldung lässt sich für einen Problembericht kopieren

## 0.4.4 (2026-12-22)

### Fehlerbehebungen

- Das Git-/SVN-Abzeichen für ein geändertes Element ist jetzt ein bernsteinfarbener Kreis mit einem Stift statt eines roten Ausrufezeichens, das wie ein Fehler wirkte; Rot und das Ausrufezeichen bleiben fehlenden und konfligierenden Elementen vorbehalten

## 0.4.3 (2026-12-22)

### Fehlerbehebungen

- Lokale Dateien mit dem Offline-Attribut werden in der Suche auf dem ganzen PC nicht mehr als nur online angezeigt (und ihre Vorschau geht wieder): Dieses Bit allein macht keinen Cloud-Platzhalter, es zählt nur mit einem Reparse Point daneben, und Suchergebnisse prüfen die Markierung am aktuellen Dateizustand

## 0.4.2 (2026-12-21)

### Fehlerbehebungen

- PDF-Vorschauen werden in der App gezeichnet. Text in einem PDF lässt sich auswählen und kopieren, und Ctrl+F sucht darin, solange ein PDF auf dem Bildschirm ist.
- Git- und SVN-Abzeichen bleiben nicht mehr veraltet: Eine Änderung während des Lesens der Zustände (oder ein in einem anderen Client gelöster Konflikt) konnte das alte Abzeichen stehen lassen, etwa × an einem Element, das jetzt nur noch geändert oder hinzugefügt ist

## 0.4.1 (2026-12-21)

### Fehlerbehebungen

- OneDrive-Dateien auf „Immer auf diesem Gerät behalten“ zu setzen (oder Speicherplatz freizugeben) aktualisiert ihre Cloud-Markierung in der Liste jetzt ohne F5
- Mehrere Dateien aus verschiedenen Ordnern auf einmal zu öffnen, etwa Suchergebnisse, übergibt sie jetzt gemeinsam an ihr Programm, sodass ein Player sie als eine Wiedergabeliste erhält statt nacheinander (#1979)
- „Senden an“-Einträge wie „Bluetooth-Gerät“, „E-Mail-Empfänger“ und eigene Verknüpfungen von Apps tun jetzt ihre Arbeit, statt nichts zu tun (#1877)
- Zehntausende Dateien zu löschen, zu verschieben oder zu kopieren lässt Tetra am Ende nicht mehr für Sekunden einfrieren (8 s bei 20.000 Dateien), und der Vorgang selbst endet früher
- Ein WebDAV-Server hinter einem Reverse Proxy listet seinen eigenen Ordner nicht mehr als Eintrag in sich selbst, ein Server, der eine Anfrage ablehnt, sagt nicht mehr „ein Eintrag mit demselben Namen existiert“, und das Protokoll zeigt den Benutzernamen in der Adresse eines Ortes nicht mehr (#1991)
- Gelöschte Dateien erscheinen jetzt sofort in einem geöffneten Papierkorb-Tab, auch während er noch lädt (#1881)
- Der Fortschrittsbalken eines endgültigen Löschens läuft jetzt bis zum Ende weiter, statt mitten in einem großen Ordner stehen zu bleiben
- FTP-Server, die keine Anmeldung brauchen und die Verbindung mit „230 Ready!“ begrüßen, verbinden sich jetzt, statt mit einem Serverfehler zu scheitern (#2071)
- Eine neue Datei auf einen FTP-Server zu kopieren, der über nicht vorhandene Namen seltsam antwortet, scheitert nicht mehr mit „ein Eintrag mit diesem Namen ist inzwischen erschienen“ (#2074)
- Ordner auf einem WebDAV-Server, der eine Ordneradresse ohne abschließenden Schrägstrich mit einer Umleitung beantwortet, können wieder geöffnet, verschoben und gelöscht werden (#2094)
- Ein aus einem virtuellen Laufwerksprogramm ausgeworfenes Datenträgerabbild hinterlässt seinen Laufwerksbuchstaben nicht mehr in der Seitenleiste und auf Home (#2111)
- Wenn Win+E den Datei-Explorer öffnet, weil ein als Administrator laufendes Programm, etwa ein Spiel, im Vordergrund ist, sagt der Problembericht das jetzt (#1915)
- Dateien, die über ein Tastatur-und-Maus-Freigabewerkzeug von einem anderen Computer eingefügt werden, sagen dem Werkzeug jetzt wie der Datei-Explorer, dass sie eingefügt wurden, und Abbrechen stoppt ein Einfügen, das noch auf das Werkzeug wartet (#1705)
- Desktop, Downloads und die anderen Benutzerordner, die Sie auf ein anderes Laufwerk verschoben haben, behalten ihre Namen und Symbole in der Liste, der Pfadleiste und den Tabtiteln (#1820)
- Archiv-Eintragsnamen mit Zeilenumbrüchen oder anderen Steuerzeichen werden in der Vorschau in einer Zeile gezeigt, statt das Layout zu brechen
- Die Fenster für Dateikorb und Ordnerüberwachung öffnen sich jetzt zentriert auf dem Monitor, auf dem Tetra angezeigt wird
- In Tetra kopierte Dateien lassen andere Programme nicht mehr auf die Zwischenablage warten, nachdem Tetras Fenster geschlossen sind, was das Kopieren von Dateien aus einer Remotedesktop-Sitzung stoppen konnte
- Strg+Ziehen eines Auswahlrechtecks kehrt nun wie im Explorer die Auswahl der erreichten Elemente um, statt sie nur hinzuzufügen
- Ein nicht verbundenes Netzlaufwerk wird wieder aufgelistet, gleich welches Programm es bereitstellt (etwa ein SSHFS-Laufwerk), wie im Explorer, und Öffnen verbindet es wieder
- Beim Auswerfen eines optischen Laufwerks heißt es nun, die Disc wurde ausgeworfen, statt "kann sicher entfernt werden"
- Das Anzeigen einer exportierten Einstellungs-Sicherung öffnet ihren Ordner nun in einem neuen Tab (oder bringt den vorhandenen nach vorne) und lässt die Einstellungen offen
- Das erneute Öffnen einer Ordnerverknüpfung von außerhalb von Tetra bringt nun den Tab nach vorne, der bereits zeigt, wohin sie führt, statt jedes Mal einen neuen Tab zu öffnen
- Der Ordnerbaum folgt nun auch auf einem unter Netzwerk aufgeführten zugeordneten Laufwerk dem geöffneten Ordner, sobald das Laufwerk geladen ist
- Bei aktivem Einfachklick verengt das Zeigen auf eine von mehreren ausgewählten Dateien die Auswahl nicht mehr auf diese eine, sodass alle gemeinsam gezogen werden können
- Mit F1 oder über „Hilfe“ im Zahnradmenü öffnet sich die neue HTML-Hilfe mit Inhaltsverzeichnis und Bildschirmfotos
- Das Kandidatenfenster der Eingabemethode erscheint in jedem Textfeld, auch im Umbenennen-Feld der Dateiliste, neben dem eingegebenen Text, und die Eingabemethode bleibt in einem Textfeld an, solange es die Tastatur hat
- Die Suche auf dem ganzen Computer funktioniert auch mit einem älteren installierten Suchdienst weiter: Tetra und der Dienst einigen sich jetzt auf eine Protokollversion, statt bei Unterschieden die Verbindung zu trennen
- Die Suche auf dem ganzen Computer bleibt nicht mehr bei „Aktualisierung läuft“, wenn ein Laufwerk zu lange braucht, um zu antworten, während seine Änderungen zu überwachen begonnen werden
- Das Kopieren von Dateien, deren Pfad länger als 260 Zeichen ist, schlägt auf Laufwerken, auf denen Tetra nicht sein schnelles Kopieren verwendet, nicht mehr mit „Pfad zu lang“ fehl
- "In neuem Tab öffnen" in einem Menü öffnet den Tab nun wie Strg+Klick hinter dem vorderen, statt zu ihm zu wechseln
- In den Eigenschaften eines Ordners erreicht Tab jetzt den Balken „Wo der Platz hingeht“ und jeden der größten Ordner, und ein Screenreader liest sie vor
- Löschen in der Schnellansicht geht nun immer zum nächsten Element weiter (am Ende zum vorherigen), statt zu schließen
- Pinchen auf dem Touchpad zoomt Bilder in der Schnellansicht nun fließend statt in Stufen
- In einem schmalen Fenster drängen die Spalten des Papierkorbs die Namensspalte nicht mehr weg; die Spalte des ursprünglichen Speicherorts bleibt verborgen, bis für beide Platz ist
- Die oberen Ecken des Fensters lassen sich beim Ändern der Größe leichter greifen
- Gespeicherte Suchen (`.search-ms`), etwa die im Ordner „Saved Searches“ von Phone Link, öffnen sich jetzt wie im Explorer, statt in Tetra nicht aufgelistet werden zu können
- Zweimaliges schnelles Drücken der Zurück- oder Vorwärts-Seitentaste der Maus geht jetzt einmal pro Druck statt dreimal bei zwei Drücken
- Die Größe eines Ordners auf dem Datenträger stimmt jetzt mit den Windows-Eigenschaften überein, für von Windows komprimierte Dateien (Compact OS) und für komprimierte Dateien, die aus der Dateitabelle des Laufwerks gezählt werden
- Die Größe eines Ordners auf dem Datenträger in den Eigenschaften zählt komprimierte Dateien jetzt auch bei eingeschalteter Suche auf dem ganzen Computer als gespeichert: Die erste Antwort erscheint sofort und die Größe wird einen Moment später korrigiert, wenn sie abweicht
- Der stabile Update-Kanal bietet keine Vorabversionen mehr an, auch wenn ihre Version kein Vorabversions-Suffix hat
- Ein Update, das mittendrin fehlschlägt, etwa wenn ein Sicherheitsprogramm die neue Version entfernt, hinterlässt die Programmdatei von Tetra nicht mehr fehlend, was den Explorer jeden Ordner mit „Klasse nicht registriert“ beantworten ließ
- Win+E, Ordner aus anderen Apps und ein erneuter Start von Tetra wechseln nicht mehr zu einem Tetra-Fenster auf einem anderen virtuellen Desktop: Sie verwenden ein Fenster auf dem aktuellen Desktop oder öffnen dort ein neues
- Die Suche auf diesem Computer indiziert WebDAV-Laufwerke (etwa eine SharePoint-Bibliothek) nicht mehr von selbst, sodass sie nicht mehr getrennt werden; von Hand lassen sie sich weiterhin zur Suche hinzufügen
- Beim Schließen eines Fensters werden seine Grafik, Touchpad-Gesten und Screenreader-Unterstützung freigegeben, solange das Fenster noch existiert, in der von Windows erwarteten Reihenfolge; das war vermutlich der Grund, warum Tetra nach dem Schließen seines letzten Fensters manchmal nicht reagierte, und falls es wieder geschieht, sagt das Protokoll, bei welchem Schritt
- Strg+Mausrad- und Pinch-Zoom gehen nun zwischen Details und den Symbolgrößen über die Listenansicht, statt direkt zu kleinen Symbolen zu springen

## 0.4.0 (2026-12-20)

### Neue Funktionen

- Archive (zip, 7z, rar, tar und dergleichen) öffnen sich als Ordner: Ein Doppelklick geht hinein, sofern kein anderes Programm für den Typ voreingestellt ist, und „Als Ordner öffnen“ im Menü tut es immer (#515)
- `tetra.exe pack.zip` und ein Typ, der mit Tetra geöffnet wird, gehen in das Archiv hinein, und mit „Ordner in Tetra öffnen“ auch ein Archiv, das ein anderes Programm als Ordner öffnet (#1063)
- In einem zip zeigt die Detailansicht auch die komprimierte Größe und das Verhältnis jeder Datei, und in jedem Archiv markiert ein Schloss, was das Passwort braucht (#515)
- In einem Archiv zeigen die Eigenschaften die komprimierte Größe, die Methode und die Prüfsumme, und „Extrahieren“ in der Symbolleiste und im Menü entpackt alles daneben (#515)
- Ein zip lässt sich wie ein Ordner ändern: hinein einfügen, Dateien hinein- oder direkt auf sein Symbol ziehen, Einträge herausbewegen, umbenennen, löschen und neue Ordner anlegen, mit Strg+Z zum Rückgängigmachen. Das alte zip wird erst ersetzt, wenn das neue fertig ist (#515) (#1490)
- Einen FTP-Server als Netzwerkort hinzufügen: durchsuchen, Dateien hinein- und herauskopieren, Ordner erstellen, umbenennen und löschen, mit Namen in UTF-8 oder GBK; Tetra fragt, bevor Kennwort und Dateien unverschlüsselt gesendet werden (#1169)
- Dateien aus einem heruntergeladenen Archiv behalten die Download-Markierung, wie im Datei-Explorer, sodass Windows weiterhin nachfragt, bevor ein Programm daraus läuft
- Dateien und Ordner lassen sich jetzt auf per USB verbundene Telefone, E-Book-Reader und andere Geräte kopieren und verschieben, durch Einfügen oder Ziehen, wie im Explorer (#737, #913)
- Auf einem Telefon oder anderen Gerät lassen sich Dateien und Ordner löschen (endgültig, nach Rückfrage), umbenennen und zwischen seinen Ordnern verschieben, und neue Ordner anlegen, soweit das Gerät es zulässt (#737, #607)
- Ein Gerät, auf das nicht geschrieben werden kann, etwa ein iPhone, eine Kamera oder eine gesperrte Speicherkarte, nimmt einen Drop nicht mehr erst an, um dann zu scheitern: Die Menüs bieten nicht an, was es nicht kann, und ein Drop darauf sagt es sofort (#737)
- Eine Kopie auf ein Gerät ohne genug freien Speicher wird abgelehnt, bevor sie beginnt, eine verschobene Datei verlässt ihren Platz erst, wenn ihre Kopie vollständig ist, und eine mittendrin abgebrochene Datei (abgebrochen, Kabel gezogen, Bildschirm gesperrt) wird vom Gerät entfernt oder benannt, wenn das nicht geht (#737)

### Fehlerbehebungen

- Ein als Ordner geöffnetes Archiv hat in Tab, Favoriten, Start und Pfadleiste dasselbe Symbol wie in der Dateiliste
- Eine Datei in einem Archiv, die zwei Stellen im selben Moment anfordern, wird einmal herausgeholt, nicht zweimal
- Eine Kopie zwischen den Ordnern eines Telefons erscheint sofort, und eine Verschiebung, die ein Telefon ablehnt, sagt das, statt erledigt zu wirken
- Das Löschen eines mit Tetra auf einem Telefon erstellten Ordners oder einer Datei lässt das Telefon nicht mehr minutenlang nicht reagieren
- Eine FTP-Adresse mit Kennwort in der Adressleiste, etwa `ftp://user:password@host`, meldet sich damit an, wie im Explorer; das Kennwort gilt nur für diese Sitzung und erscheint nie in Pfad, Registerkarten oder Verlauf (#1169)
- Dateien auf einen Ordner oder ein Zip in der Favoritenleiste zu ziehen legt sie hinein; nur an seinen Rändern wird ein Ordner daneben zu den Favoriten hinzugefügt

## 0.3.0 (2026-12-19)

### Neue Funktionen

- Ein Ordner in einem gruppierten Ordner wird dadurch nicht mehr selbst gruppiert: Die Gruppierung gehört jetzt zu dem Ordner, in dem sie eingestellt wurde, während Ansicht und Sortierung weiter vererbt werden (#478)

### Fehlerbehebungen

- Die Suche nach Text, der mit Ziffern beginnt, etwa `1080p`, findet auch Namen mit einem Großbuchstaben danach, etwa `1080P` (#1364)
- Ein hochkant gefilmtes Video zeigt in der Vorschau jetzt die sichtbare Größe (1080 × 1920), nicht die quer gespeicherte
- Windows’ eigene Schaltflächen zum Minimieren, Maximieren und Schließen scheinen nicht mehr durch die von Tetra, wenn ein Werkzeug den Fensterrahmen ins Fenster erweitert
- Mit „Zum geöffneten Ordner erweitern“ öffnet sich der Baum unter „Dieser PC“ jetzt auch zum aktuellen Ordner, wenn er ein Favorit ist, und der Favorit bleibt die markierte Zeile (#1486)
- Große Ordner öffnen sich schneller: Ihre Dateien werden in größeren Stücken gelesen und schon aufgelistet, während das Fenster noch entsteht, sodass ein aus einem anderen Programm geöffneter Ordner oder einer, mit dem Tetra gestartet wurde, seine Dateien früher zeigt
- Die ersten Kontextmenüs nach einem Update, einem Neustart oder dem Beenden von Tetra brauchen nicht mehr länger, um Einträge anderer Programme zu zeigen: Das Gelernte bleibt erhalten (#726)
- Fenster der letzten Sitzung, die hinter einem anderen zurückkommen, werden von ihrem Inhalt gefüllt, ohne leeren Streifen rechts und unten (#1756)
- Nach einem Update oder Neustart kommen die Fenster der letzten Sitzung in ihrer Reihenfolge auf der Taskleiste und wie gestapelt zurück, das zuletzt benutzte vorn (#1730)
- Start, in einer Seite eines geteilten Tabs geöffnet, nimmt nur diese Seite ein, und der Ordner auf der anderen Seite bleibt sichtbar (#1031)
- Das Schließen einer Teilung, die durch Ziehen eines Tabs auf einen anderen entstand, gibt beide Tabs mit Anheftung und Name zurück; eine mit der Schaltfläche erstellte Teilung behält weiterhin nur die verwendete Seite (#1300)
- Registerkarten zeigen das eigene Symbol eines Ordners, wie die Favoriten in der Seitenleiste (#1176)
- Ein über „Weitere Optionen“ an den Schnellzugriff angehefteter Ordner erscheint sofort in der Seitenleiste, ohne das Fenster erneut zu aktivieren (#1735)
- Ein Laufwerk, das Windows nicht lesen kann, etwa ein beschädigter oder unformatierter Stick, wird mit den anderen Laufwerken aufgeführt, und beim Öffnen steht der Grund da, mit Erneut versuchen und Formatieren (#1516)
- Ein Update bringt eine gelöschte oder verschobene Verknüpfung auf dem Desktop oder im Startmenü nicht mehr zurück (#1712)
- Im Umbenennungsfeld unter einem Symbol, das lange Namen auf mehrere Zeilen umbricht, wählen Umschalt+Auf und Umschalt+Ab zeilenweise aus, und Pos1 und Ende gehen an den Zeilenanfang und das Zeilenende (#1593)
- Dateien, die aus der Remote-Liste eines FTP- oder SFTP-Programms gezogen werden, werden in den Ordner heruntergeladen, auf den sie fallen gelassen werden, statt dass das Programm sagt, es wisse nicht, wo sie abgelegt wurden (#699, #1373, #1615)
- Wenn die seitlichen Registerkarten scrollen, nimmt der leere Raum unter ihnen der letzten Registerkarte keinen Platz mehr (#1631)
- Der Problembericht verbirgt jetzt auch die Namen in einem zweiten Pfad in derselben Protokollzeile (#1646)
- Ein Telefon, das nach dem Abziehen und erneuten Anschließen in „Dieser PC“ fehlen konnte, wird wieder angezeigt (#1713)
- Ein Archiv wird jetzt als das geöffnet, was sein Inhalt sagt: Ein komprimiertes Tar mit dem Namen `.tar` oder ein Zip mit falscher Erweiterung schlägt nicht mehr als beschädigt fehl
- Laufen zwei Kopiervorgänge zugleich und endet der spätere zuerst, bleibt seine Fortschrittskarte nicht mehr mit „Fertig“ und Abbrechen in der Ecke; sie geht zum noch laufenden Kopiervorgang zurück
- Ein Mailanhang oder eine andere Datei, die aus einer Webseite im Browser gezogen wird, wird als diese Datei gespeichert statt als Link darauf und während des Downloads als abbrechbarer Kopiervorgang gezeigt
- Ein angehefteter Befehl eines anderen Programms, der für dieses Element nicht gilt, bleibt an seiner Stelle im Rechtsklickmenü, ausgegraut, statt zu verschwinden und die Zeilen darunter zu verschieben (#1431)
- In der Symbolreihe des Rechtsklickmenüs halten die Beschriftungen unter den Symbolen Abstand zu den Rändern und enden in Sprachen mit langen Wörtern mit „…“, statt sie zu berühren
- Beim Komprimieren von Dateien mit gleichem Namen und verschiedener Erweiterung, etwa `trip.docx` und `trip.pdf`, heißt das Zip nach ihnen statt nach ihrem Ordner
- Das Kopieren einer Datei von 256 MB oder mehr auf ein über Remotedesktop umgeleitetes Laufwerk funktioniert, statt mit „Der Parameter ist falsch“ zu scheitern (#1804)
- Das Öffnen von \\tsclient in einer Remotedesktop-Sitzung listet die von Ihrem eigenen Computer umgeleiteten Laufwerke auf, statt mit „Die Netzwerkadresse ist ungültig“ zu scheitern (#1804)
- Ein von einem anderen Programm ausgehängtes Laufwerk, etwa als Disk eingebundener Cloudspeicher oder ein ausgeworfenes Disk-Image, verschwindet aus Start, Seitenleiste und offenen Tabs, statt bis zum Neustart von Tetra zu bleiben (#1782)
- Das Gedrückthalten der Leertaste öffnet und schließt die Schnellansicht nicht mehr immer wieder: Nur der Tastendruck selbst tut es (#1801)
- In einer geteilten Ansicht zoomen Strg+Mausrad und Aufziehen über dem Teil der Schnellansicht, der über der anderen Seite liegt, jetzt die Vorschau statt der Dateiliste der anderen Seite dahinter (#1802)
- QuickInfos und Hinweise, die eine Taste nennen (Zurück, Vorwärts, Nach oben, Aktualisieren, Suche, Pfadfeld, Ansichtsschaltflächen, der Hinweis auf ausgeblendete Elemente in der Statusleiste und mehr), zeigen die Taste, die Sie dem Befehl gegeben haben, und lassen sie weg, wenn Sie sie gelöscht haben (#1778)
- Auf einem Windows ohne seine PDF-Komponente sagt die PDF-Vorschau das, statt zu behaupten, die Datei sei vielleicht geschützt oder beschädigt, und PDF-Miniaturen hören auf, sie anzufordern (#1729)
- Ein Windows-Ordner, den Ihr Konto nicht öffnen kann, sagt nicht mehr, dass auch der Explorer ihn nicht öffnen kann (#1718)
- Dateien, die auf eine Verknüpfung zu einem Ordner fallen gelassen werden, werden jetzt wie im Explorer in diesen Ordner verschoben oder kopiert, statt ihn nur zu öffnen (#1786)
- Der Laufwerksbuchstabe in „Netzwerkadresse hinzufügen“ wird in einem Dropdown gewählt statt in zwei Reihen von Schaltflächen
- Der Verknüpfungspfeil sieht auf jedem Element gleich aus: auf der Miniatur eines Bildes und auf symbolischen Links ist er jetzt auch der blaue Pfeil von Windows, wie auf den Verknüpfungen daneben
- Eine Registerkarte auf einem Laufwerk oder einer Netzwerkfreigabe zeigt das Symbol des Laufwerks statt eines Ordners, und ebenso die letzten Orte der Pfadleiste und die Menüs Zurück und Vorwärts
- Der Vorschaubereich zeigt neben dem Namen einer Verknüpfung ihr eigenes Symbol, keinen Globus
- Unter Windows 10 bietet die Auswahl einer App zum Öffnen einer Datei „Immer diese App verwenden“ (#1004), und „Ändern…“ in den Eigenschaften listet die Apps auf, statt auf die Einstellungen zu verweisen (#1019)
- Ist „Ordner in Tetra öffnen“ eingeschaltet, öffnet „In neuem Fenster öffnen“ des Explorers sofort ein neues Tetra-Fenster, ohne vorher ein Explorer-Fenster (#1528)
- In einem schmalen Fenster bleiben Namen und Beschreibungen in den Einstellungen lesbar, statt bei jedem Buchstaben zu brechen; die Liste oder Schaltfläche daneben wird kürzer (#1825)
- Nach Name gruppiert gehen Ordner jetzt mit den Dateien in die Gruppen ihrer Buchstaben; schalten Sie „Ordner als eigene Gruppe“ ein, um sie getrennt zu halten. Diese Wahl ist ausgegraut, wo sie keinen Unterschied macht (#1814)
- Ein aus dem Startmenü geöffneter Ordner kommt nach vorn; Start bleibt nicht mehr über Tetra offen (#1824)
- Ein symbolischer Link auf eine Datei zeigt das Symbol oder die Miniatur seines Ziels, mit dem Verknüpfungspfeil, statt eines leeren Blatts (#1854)
- Unter Windows 11 listet „Ändern…“ in den Eigenschaften wieder die Apps auf, statt nur auf die Einstellungen zu verweisen (#1865)
- QuickInfo und Hervorhebung einer Schaltfläche bleiben nicht mehr zurück, wenn der Zeiger geradewegs aus dem Fenster springt
- Ein Telefon trägt im Tab und in der Pfadleiste seinen eigenen Namen, und eines, das nicht antwortet, sagt, was zu tun ist
- Kann ein von Start aus geöffneter Ordner nicht geöffnet werden, bleibt Start stehen, statt einem anderen Ordner zu weichen
- Von einem Telefon oder einem Server kopierte Dateien lassen sich wieder einfügen, statt mit „Keine solche Schnittstelle unterstützt“ zu scheitern
- Ein Telefonordner mit Hunderten von Einträgen öffnet sich um ein Vielfaches schneller
- Das Einfügen Tausender in Tetra ausgeschnittener Dateien scheitert nicht mehr mit „Die Zwischenablage wird von einem anderen Programm verwendet“, und andere Programme warten nach einem solchen Kopieren oder Ausschneiden nicht mehr auf die Zwischenablage
- Das Umschalten eines Ordners auf Fotos oder Symbole nutzt die Standardgröße in Einstellungen › Durchsuchen, sofern der Ordner keine eigene Größe hat (#1737)
- In einem geteilten Tab öffnet Start in der Seitenleiste auf der Seite, auf der Sie sind, auch wenn die andere Seite schon Start zeigt (#1031)
- Das Löschen oder Verschieben eines großen Ordners ist schneller: Seine Größe wird nicht mehr immer wieder neu berechnet, während er sich leert
- Unter Windows 10 konnten beim Entpacken oder Auflisten eines komprimierten tar- oder RAR-Archivs Dateien unbemerkt fehlen, wenn der PC ausgelastet war
- Y bestätigt ein endgültiges Löschen wieder, eine neue Standard-Symbolgröße erreicht Bilderordner, „Neues Textdokument“ zeigt seine Taste, und Texte, die eine Taste nennen, zeigen die dem Befehl gegebene Taste. Eine Verknüpfung, die die Miniaturansicht ihres Ziels zeigt, trägt wieder den Verknüpfungspfeil.
- Tetra stürzt nicht mehr ab, wenn ein Programm, das den Bildschirm liest, nach einem gerade geschlossenen Fenster fragt, etwa nach dem Entpacken von Dateien
- Während ein Dialog über einem Bereich offen ist (Namenskonflikte, eine Bestätigung), erreichen Tasten des Bereichs wie Strg+L, F5 oder Strg+V den Bereich dahinter nicht mehr
- Wenn einige der zu löschenden Elemente nicht in den Papierkorb passen, fragt Tetra jetzt, bevor sich etwas bewegt; Abbrechen lässt alles an seinem Platz
- Kann eine Datei nicht in ein Zip gelesen werden, nennt die Meldung sie jetzt beim Namen, statt nur die übersprungenen zu zählen

## 0.2.8 (2026-12-18)

### Fehlerbehebungen

- Beim Hinzufügen eines Favoriten mit Strg+D werden Desktop, Downloads, Dokumente, Bilder, Musik und Videos nicht mehr von selbst zur Favoritenleiste hinzugefügt

## 0.2.7 (2026-12-17)

### Fehlerbehebungen

- Strg+D fügt jetzt wie in Chrome die Auswahl (oder den angezeigten Ordner) zu den Favoriten hinzu, statt zu löschen; Entf verschiebt weiterhin in den Papierkorb

## 0.2.6 (2026-12-17)

### Fehlerbehebungen

- Im Zahnradmenü öffnen Design, Akzentfarbe, Position der Registerkarten und Position der Favoritenleiste jetzt beim Verweilen des Zeigers ein Untermenü, statt beim Klick das Menü zu ersetzen
- Mit der Favoritenleiste rechts schiebt das Update-Abzeichen das Suchfeld der Einstellungen nicht mehr über das Ende der Titelleiste hinaus, wo sein Ende abgeschnitten wurde

## 0.2.5 (2026-12-17)

### Fehlerbehebungen

- Die Teilen-Schaltflächen (Bereich rechts / unten öffnen) sind aus der Symbolleiste verschwunden und sitzen jetzt fest rechts neben dem Suchfeld; im Symbolleisten-Editor erscheinen sie nicht mehr
- Git- und SVN-Abzeichen erscheinen jetzt bei jedem Element: Namen mit Nicht-ASCII-Zeichen (etwa Japanisch) und nicht versionierte SVN-Elemente hatten keines, und große Repositorys verloren ihre Abzeichen für unveränderte Elemente

## 0.2.4 (2026-12-17)

### Fehlerbehebungen

- Die Tab-Suche (Strg+Umschalt+A) listet jetzt alle offenen und kürzlich geschlossenen Tabs; die Liste scrollt, statt bei zehn aufzuhören

## 0.2.3 (2026-12-17)

### Fehlerbehebungen

- Das alte Programm, das nach einem Update neben Tetra liegen blieb (`tetra.exe.old`), wird jetzt gelöscht, sobald nichts mehr daraus läuft, statt bis zum nächsten Neustart zu bleiben
- Die Schaltfläche „Gruppieren nach“ in der Symbolleiste ist weg; die Gruppierung wird in den Sortieroptionen nach demselben Kriterium wie die Sortierung eingestellt
- Registerkarten oben werden jetzt nach Name und Schaltflächen bemessen, zwischen einer Mindest- und einer Höchstbreite

## 0.2.2 (2026-12-17)

### Neue Funktionen

- Strg+Umschalt+A sucht offene und zuletzt geschlossene Registerkarten: Tippen filtert, Eingabe wechselt zu einer offenen oder öffnet eine geschlossene wieder. In den Dateikorb legen hat kein Standardkürzel mehr. Eine Schaltfläche für die Registerkartensuche sitzt in beiden Anordnungen vor den Registerkarten
- Git- und SVN-Arbeitskopie-Status wird jetzt wie bei OneDrive als Abzeichen hinter den Elementnamen gezeigt: grüner Haken für unverändert, rote Markierung für geändert, blaues Plus für hinzugefügt, graues Fragezeichen für nicht versioniert. Ein Ordner zeigt den schlechtesten Status in seinem Inneren. Gelesen wird er vom git/svn-Befehl selbst, im Hintergrund und nur für lokale Ordner

### Fehlerbehebungen

- Die Oberflächenschrift ist wieder das mitgelieferte Pretendard JP: Eine gespeicherte Schrift mit diesem Namen fällt auf einem Rechner ohne die Schriftdatei nicht mehr auf die Systemschrift zurück, und die Einstellungen zeigen den Standard als „Standard (Pretendard JP)“
- Die eingebaute Werkzeugleiste ist jetzt Neuer Ordner, Neue Datei, Kopieren, Einfügen, Ausschneiden, Umbenennen, Löschen, Pfad kopieren, Terminal öffnen, Sortieren, Ansicht, Ordnerbaum, Vorschau und die Teilen-Schalter. Die Editor-Palette bietet auch Dateikorb öffnen, Ordnerüberwachung und Gruppieren; Neue Textdatei ist aus der Leiste verschwunden. Eine gesperrte senkrechte Registerkarte behält dieselbe Größe, und Hinzufügen zu oder Entfernen aus dem Schnellzugriff wird erst nach Windows' Änderung zurückgelesen
- Die Tetra-Marke oben links im Fenster ist etwas kleiner und trägt jetzt den Namen Tetra daneben, und die senkrechte Registerkartenspalte hat keinen Schalter mehr, der sie auf die Symbole verengt. Eine gespeicherte Schmalstellung wird ignoriert, die Spalte bleibt mit den Namen offen

## 0.2.1 (2026-12-16)

### Fehlerbehebungen

- Die Korrekturen aus Arke v0.13.1 und v0.13.2 sind enthalten: viele Behebungen zu Datenverlust, Abstürzen und Menüs, mehrere Ordner lassen sich aus ihrem Menü in Tabs oder Fenstern öffnen, und Screenreader lesen Listen Zeilen vollständiger. Mit der Favoritenleiste rechts sitzt das Update-Abzeichen nun links vom Suchfeld, statt die Fensterknöpfe zu verschieben
- Home zeigt nun auch die Bereiche Schnellzugriff und Dieser PC, wie die Favoritenleiste
- Ein gesperrter Tab bleibt jetzt nur noch offen: Er hält seinen Ordner nicht mehr fest, sodass der Wechsel in den übergeordneten Ordner, Zurück und Vorwärts und jede andere Navigation an Ort und Stelle geschehen statt in einem neuen Tab
- Im Schnellzugriff des Explorers angeheftete Ordner werden nicht mehr in die Favoriten kopiert, wo sie neben dem Bereich Schnellzugriff doppelt erschienen; vorhandene Kopien werden entfernt, Gruppen und selbst hinzugefügte Favoriten bleiben

## 0.2.0 (2026-12-15)

### Neue Funktionen

- Tetra enthält jetzt Arke 0.13.0: Gängige Dateitypen haben eigene Symbole, eine Listenansicht (Strg+Umschalt+5) bringt Hunderte von Dateien auf wenige Bildschirme, jeder Ordner merkt sich Ansicht, Sortierung, Gruppierung und Spalten, Netzwerk-Kopien sind viel schneller und jede Kopie kann pausiert werden, ein gesperrtes BitLocker-Laufwerk bietet „Entsperren“, ein Ordner ohne Berechtigung bietet „Dauerhaft Zugriff erhalten…“, WebDAV-Weiterleitungen auf einen anderen Server fragen zuerst und senden nie Ihre Anmeldeinformationen mit, und die Oberfläche gibt es jetzt auch auf Thai. Die eigenen Funktionen von Tetra (vier Bereiche, Lesezeichenleisten-Platzierung, Titelleiste über die volle Breite, Symbolleisten-Editor, Dateikorb, Stapelumbenennung, Tags) bleiben unverändert.
- Die Favoritenleiste enthält eine Netzwerkgruppe für Netzlaufwerke, Freigaben und gespeicherte Remoteorte. „Dieser PC“ listet den Benutzerordner, Cloudspeicher, lokale Laufwerke, WSL, Telefone und den Papierkorb auf. Ein Gruppenmenü kann jetzt doppelt so hoch werden.
- Ist ein „Öffnen“- oder „Speichern“-Dialogfeld einer anderen App im Vordergrund, listet Ctrl+Alt+G die in Tetra geöffneten Ordner auf. Nach Auswahl eines Ordners öffnet das Dialogfeld diesen. Die Taste wird nur dann registriert und bleibt daher überall sonst frei. Die Funktion lässt sich unter Einstellungen › Allgemein deaktivieren, die Taste unter Tastenkombinationen ändern.
- Programme, Verknüpfungen und Symboldateien auf der Favoritenleiste und unter „Favoriten verwalten“ zeigen ihr eigenes Windows-Symbol.
- Beim Zeigen auf einen Favoritenordner oder eine Favoritendatei wird jetzt darunter der absolute Pfad als Tooltip angezeigt, und ein Rechtsklick auf eine Zeile in der Favoritenverwaltung öffnet dasselbe Menü wie ihre …-Schaltfläche.
- Die Favoritenleiste unterscheidet Gruppen, Ordner und Dateien: Gruppen zeigen ein Kartenstapel-Symbol mit Dropdownpfeil, Ordner dasselbe gelbe Ordnersymbol wie die Dateiliste und Dateien dasselbe Symbol wie in der Dateiliste; das Gruppen-Dropdown verwendet dieselben Symbole.
- „Neue Gruppe“ und „Umbenennen“ auf der Favoritenleiste öffnen jetzt „Favoriten verwalten“ mit eingabebereitem Namensfeld, statt das eigene fehlerhafte Eingabefeld der Leiste zu verwenden. Die bisherige Bezeichnung „Lesezeichen“ wurde durchgängig in „Favoriten“ geändert, passend zum Windows-Explorer; die Favoritenleiste behält ihren Platz und ihre gespeicherten Gruppen.
- Eine Sternschaltfläche am Anfang der Favoritenleiste öffnet „Favoriten verwalten“.
- Favoriten sind jetzt eine einzige Liste: Ein Ordner, der über eine Registerkarte, das Ordnerfeld, die Eigenschaften oder das Favoriten-Popup hinzugefügt wird, landet immer am selben Ort, und Ihre bisherigen Home-Favoriten werden ohne Duplikate zusammengeführt. Home zeigt Favoriten in Abschnitten — zuerst die ohne Gruppe, dann jede Gruppe unter ihrem Namen — und eine in der Favoritenleiste geschlossene Gruppe ist auch in Home geschlossen.
- Neben den Bereichen kann eine Ordnerstruktur-Spalte angezeigt werden (Ctrl+Shift+E oder Einstellungen › Seitenleiste und Start). Wie der Navigationsbereich des Datei-Explorers folgt sie dem Ordner des aktiven Bereichs, öffnet die Ordner bis zu diesem und öffnet einen Ordner per Klick im aktiven Bereich. Die Breite lässt sich durch Ziehen am Rand ändern, ein Doppelklick auf den Rand stellt die Standardbreite wieder her.
- Ctrl+Alt+N erstellt eine neue Textdatei im gerade betrachteten Ordner und startet die Umbenennung, wobei der Name markiert und die Erweiterung unverändert bleibt. Derselbe Befehl befindet sich im Menü „Neu“ des Ordners und unter „Tastenkombinationen“, wo die Tasten geändert werden können.
- Nach einem Neustart wird die letzte Sitzung wiederhergestellt: Registerkarten, Bereichslayout, ausgewählte Registerkarte und ausgewählter Bereich, Farbe und Sperrung der Registerkarte sowie die Ansicht jedes Bereichs. Bei einem nicht mehr vorhandenen Ordner wird der nächstgelegene übergeordnete Ordner oder „Start“ geöffnet. Ist in einer älteren Einstellungsdatei noch „Start“, der bisherige Standard, festgelegt, wird einmalig auf die letzte Sitzung umgestellt. Standardmäßig wird ein Fenster verwendet: Ctrl+N, „In neuem Fenster öffnen“ und Ordner aus anderen Apps werden als Registerkarten geöffnet, und mehrere gespeicherte Fenster kehren als eines zurück. Mit „Mehrere Fenster zulassen“ in den Einstellungen erhält jedes sein eigenes Fenster.
- Beim ersten Start werden fünf Standard-Markierungen angelegt (Wichtig, Arbeit, Persönlich, Erledigt, Archiv), auch in einem vorhandenen Profil ohne Markierungen; gelöschte kommen nicht zurück. Das Suchfeld findet markierte Dateien mit `tag:name`, und ein Rechtsklick auf das Tetra-Zeichen in der Titelzeile zeigt kein leeres Menü mehr.
- Ein Tag kann über das Tag-Menü gelöscht werden, wodurch es von allen Dateien entfernt wird. Das Suchfeld akzeptiert `tag:name`, und die Spalte „Tags“ kann sortiert werden.
- Im Suchbereich lassen sich Markierungen als Chips auswählen, um Dateien mit allen gewählten zu finden (wie `tag:name` einzutippen). Unter Einstellungen › Allgemein › Einstellungsdaten lassen sich die Markierungen auf die fünf Standard-Markierungen zurücksetzen: Eine Standard-Markierung, die eine Datei schon hat, bleibt; alle anderen werden gelöscht.
- Der Symbolleisten-Editor zeigt die Reihe jetzt wie die Titelleiste — Symbole in einer Zeile — über einem Raster der Schaltflächen, die dazukommen können. Ziehen Sie ein Symbol auf die Leiste, um es hinzuzufügen, entlang der Leiste, um es zu verschieben (eine Markierung zeigt die Lücke, in der es landet), und von der Leiste weg, um es zu entfernen; ×- oder +-Schaltflächen gibt es nicht. Änderungen gelten erst mit „Fertig“, Esc verwirft sie. „Standard wiederherstellen“ fragt vorher nach.
- „Was ist neu“, das Installationsprogramm und die Beschreibung des Suchdiensts sind jetzt in allen zehn UI-Sprachen verfügbar: Versionshinweise werden ins Japanische und Koreanische übersetzt (die anderen Sprachen behalten bis zur Übersetzung englische Einträge unter ihren eigenen Überschriften bei), Setup bietet Japanisch, Koreanisch, Deutsch, Spanisch, Französisch, brasilianisches Portugiesisch und Russisch, und die Dienstbeschreibung von Tetra Index wird in der Sprache verfasst, die Tetra bei der Installation des Dienstes verwendet hat

### Fehlerbehebungen

- Die Überschrift der vertikalen Registerkarten zeigt das Tetra-Logo anstelle des Texts „Registerkarten“, und die Schaltflächen für Arbeitsbereiche und Registerkarten oben wurden in die Menüs und die obere Leiste verschoben. Ein neuer Umschalter in der Überschrift reduziert die vertikale Registerkartenspalte auf eine schmale Leiste mit Registerkartensymbolen (mit der aktiven Registerkarte, angehefteten Registerkarten und QuickInfos) und erweitert sie wieder; die Auswahl wird gespeichert. Die Registerkartenspalte behält außerdem die durch Ziehen festgelegte Breite bei.
- Der Fenstertitel endet jetzt mit „- Tetra“. Die Schaltfläche „Neue Datei“ in der Titelleiste verwendet jetzt ein Symbol für eine leere Datei anstelle eines Pluszeichens. Die Spalte „Typ“ ist standardmäßig ausgeblendet und Dateinamenerweiterungen werden standardmäßig angezeigt; vorhandene Einstellungsdateien erhalten diese neuen Standardwerte einmalig, anschließend bleiben Ihre Auswahlentscheidungen erhalten. Die ausgewählte vertikale Registerkarte hat links keine farbige Leiste mehr, und die Lesezeichenleiste hat keinen unteren Rahmen mehr.
- PDF-Vorschauen können Tetra beim Schließen nicht mehr zum Absturz bringen
- Beim Zeigen auf die Adressleiste wird der vollständige Pfad darunter angezeigt. Die Bereichsanzahl einer geteilten Registerkarte ist ein dezenter grauer Chip, und eine farbige Registerkarte wird bei Auswahl dunkler und erhält weißen Text. Neue Tags wählen eine Farbe aus einer Reihe von Farbfeldern und zeigen den Chip an, der daraus entsteht. Datumsangaben verwenden standardmäßig yyyy/MM/dd HH:mm. Die Leertaste öffnet Quick Look, und „Symbolleiste anpassen“ befindet sich im Menü der Titelleiste.
- Die Neuigkeiten liegen jetzt in allen zehn Sprachen vor: Die deutschen, spanischen, französischen, brasilianisch-portugiesischen und russischen Änderungsprotokolle sind vollständig übersetzt, statt auf Englisch zurückzufallen, und jede künftige Änderung muss vor einer Veröffentlichung in alle neun anderen Sprachen übersetzt werden. Das Aufnahmedatum eines Fotos in der Vorschau und unter „Eigenschaften“ folgt der Datumsreihenfolge der Sprache der Benutzeroberfläche, und Prozentangaben (Zoom, Skalierung der Benutzeroberfläche, Deckkraft des Hintergrunds) verwenden im Französischen das dort übliche Leerzeichen vor %.
- Tetra enthält jetzt Arke 0.12.3: Gespeicherte Kennwörter gelten pro Ort (Schema, Benutzer, Host und Port), und vorhandene nur an den Host gebundene Kennwörter werden übernommen; WebDAV-Weiterleitungen geben keine Anmeldeinformationen mehr preis; die Archivextraktion stoppt, bevor das Laufwerk voll ist; Updates prüfen vor der Installation erneut ihre Signatur; wird Tetra als Administrator neben dem normalen Desktop ausgeführt, erscheint ein Schild in der Titelzeile; und das Installationsprogramm startet Tetra über die Desktop-Shell neu. Die eigenen Funktionen von Tetra (vier Bereiche, Lesezeichenleiste, Symbolleisten-Editor, Dateikorb, Stapelumbenennung) bleiben unverändert.
- Korrekturen beim Umbenennen mehrerer Dateien: Der Schalter „Nummern hinzufügen“ funktioniert wieder mit dem Standardmuster `{name}`. Namen, die schon die richtige Nummer tragen, bleiben unverändert, statt neu nummeriert zu werden. `{name}.{ext}` hängt an Ordner oder Dateien ohne Erweiterung keinen Punkt mehr an, und eine unveränderte Datei wird nicht mehr als Duplikat markiert, wenn eine andere Datei ihren Namen übernehmen will.
- Das Fenster zum Umbenennen mehrerer Dateien ist um Schritt-Karten (Namensmuster mit anklickbaren Tokens und Voreinstellungen, Suchen und Ersetzen, Nummerierung, Optionen) und eine Vorschautabelle neu gestaltet, die Änderungen hervorhebt und den Status jeder Zeile als Abzeichen zeigt; „Nur Zeilen ohne Problem“ erscheint nur, wenn es ein Problem gibt.
- In „Favoriten verwalten“ schließt ein Klick auf eine leere Stelle jetzt das Kontextmenü der Zeile, wie in den anderen Menüs. Das Überlauf- und das Tabfarben-Menü der Titelleiste schließen auf dieselbe Weise.
- Die Favoritenleiste lässt sich jetzt neben der oberen Leiste auch als vertikale Baumspalte links (neben den vertikalen Tabs) oder rechts (am Fensterrand) platzieren. Die Position wählst du unter Einstellungen › Seitenleiste und Start; die Spalte ist in der Breite verstellbar, und ein- oder ausgeklappte Gruppen bleiben erhalten.
- Die Titelleiste erstreckt sich jetzt über die ganze Fensterbreite über den Seitenspalten: Steht der Favoritenbaum links, sitzt das Tetra-Logo über ihm; steht er rechts, sitzen das Einstellungs-Zahnrad und die Fensterknöpfe über ihm. Die vertikalen Tabs beginnen direkt unter der Titelleiste, auf Höhe der Oberkante des Inhalts daneben.
- Die Favoriten-Baumspalte rechts zeigt an ihrer Kante zu den Fenstern keine Linie mehr. Die Kante hat in Ruhe die Hintergrundfarbe der Spalte und leuchtet nur unter dem Zeiger oder beim Ziehen zur Größenänderung auf. Links bleibt die helle Haarlinie.
- Die Favoritenbaum-Spalte lässt sich nicht mehr schmaler als 148px ziehen, genau die Breite von Einstellungs-Zahnrad und Fensterknöpfen über einem rechten Baum.
- Die Favoriten-Baumspalte links oder rechts ist jetzt schmaler voreingestellt (180 statt 220 px). Eine selbst gezogene Breite bleibt erhalten.
- Im hellen Design ist der Hintergrund des Ordnerbereichs mit dem Mica-Material jetzt ein helleres Weiß, etwa so hell wie mit dem Material „Einfarbig“, statt des graueren Tons, der durch das Material schien.
- Alt+Z führt keine Programme mehr aus der Zwischenablage aus: Bei einem kopierten Programm, Skript oder einer Verknüpfung wird jetzt der zugehörige Ordner mit ausgewählter Datei geöffnet, statt es auszuführen. Die Integrations-API führt nur noch Navigations- und Ansichts Befehle aus einer Positivliste aus; Terminals (einschließlich Administratorteminal), das Öffnen der Auswahl, Zwischenablagebefehle, Umbenennen sowie das Schließen von Registerkarten oder Bereichen werden abgelehnt.
- Im dunklen Design zeigt ein nicht ausgewählter farbiger Tab seine Farbe jetzt deutlicher, und der aktuelle Tab ohne Farbe ist an einer helleren Umrandung und einem etwas helleren Hintergrund leichter zu erkennen.
- Debug-Builds können den Werkzeugleisten-Editor mit `ARKE_DEBUG_OPEN=toolbar-editor` beim Start öffnen, damit Screenshots und manuelle Prüfungen ihn ohne GUI-Bedienung erreichen. Release-Builds ignorieren die Variable.
- Der Papierkorb im Menü „Dieser PC“ der Favoritenleiste bietet jetzt „Papierkorb leeren“ im Kontextmenü und fragt vorher nach, wie die Papierkorb-Seite.
- Die Excel-Bereinigung überschreibt keine Arbeitsmappe mehr, die während der Bereinigung auf dem Datenträger geändert wurde, überschreibt niemals eine vorhandene Sicherung (stattdessen nummerierte Sicherungen) und erstellt einen gelöschten Ordner nicht neu. Der Dialogsprung prüft jetzt vor dem Eingeben des Pfads und vor dem Drücken der Eingabetaste, ob das Dateidialogfeld noch im Vordergrund ist und das Dateinamenfeld den Fokus hat, damit kein Pfad in einem anderen Programm landen kann.
- Bestätigungen zum endgültigen Löschen beginnen jetzt auf „Abbrechen“, sodass ein versehentliches Enter oder Leerzeichen nach Umschalt+Entf nichts löscht; zum Löschen muss man zur Schaltfläche wechseln oder Y drücken. Das Umschalten des externen Vorschauprogramms mit der Leertaste wird jetzt von allen Bereichen und Registerkarten geteilt, statt auseinanderzulaufen; in einer Arbeitsmappe wird das zuletzt gewählte Blatt gezeigt, auch wenn ein früheres später fertig lädt, und die Vorschau eines Ordners mit sehr vielen Elementen sammelt und sortiert nicht mehr alle.
- Ctrl+Alt+D öffnet jetzt ein kleines Favoriten-Popup, ähnlich dem Lesezeichen-Stern von Chrome: Favorit benennen, Gruppe auswählen (oder die oberste Ebene) oder direkt eine neue Gruppe erstellen. Ist der Ordner oder die Datei bereits ein Favorit, zeigt das Popup die Gruppe an; der Favorit kann verschoben oder entfernt werden. Ctrl+D löscht weiterhin, und Ctrl+Shift+D vergleicht weiterhin Ordner.
- Das Suchfeld in der Titelzeile ist im Ruhezustand halb so breit wie zuvor und öffnet sich weiterhin auf dieselbe Größe. „Zu Favoriten hinzufügen“ legt die Datei oder den Ordner auf der Favoritenleiste ab. Das Menü der Leiste zeigt nur Befehle an, die ausgeführt werden können, und beim ersten Erstellen einer neuen Gruppe wird der Schnellzugriff nicht mehr in eine Gruppe „Vorherige Favoriten“ kopiert.
- „Erste Schritte“ beim ersten Start übernimmt angeheftete Windows-Schnellzugriff-Elemente nicht mehr standardmäßig in die Favoriten: Sie bleiben aufgelistet, aber nicht angekreuzt, und die integrierte Gruppe „Schnellzugriff“ der Favoritenleiste zeigt sie an. Alte Favoriten werden als eine Gruppe „Vorherige Favoriten“ in die Favoritenleiste kopiert statt als einzelne Verknüpfungen.
- Ein neues Profil startet mit vertikalen Tabs und der Favoritenleiste oben, egal welche Voreinstellung auf der Willkommensseite gewählt wird. Diese Seite fragt jetzt gleich auf ihrem ersten Bildschirm, ob Tetra Ordner statt des Datei-Explorers öffnen soll; registriert wird erst, wenn der Nutzer es dort wählt.
- „Dieser PC“ und „Netzwerk“ auf der Favoritenleiste können nicht bearbeitet werden. Sie listen den Computer auf, und ein neues Laufwerk, ein Cloudordner, ein Telefon oder eine Freigabe erscheint automatisch.
- Der Ordnerbaum zeigt jetzt auch Ordner auf einem Dateiserver: Netzlaufwerke, zuletzt geöffnete Freigaben und gespeicherte Remote-Orte sind Wurzeln in der Baumspalte, und der Baum öffnet sich dort bis zum aktuellen Ordner wie auf einer lokalen Festplatte. Auch der Baum in der Seitenleiste folgt Netzwerkordnern unter „Netzwerk“.
- Der Symbolleisten-Editor bietet jetzt die Schaltfläche „Ordnerstruktur anzeigen“: In die Titelleiste gelegt, zeigt oder verbirgt sie die Spalte der Ordnerstruktur, derselbe Schalter wie Strg+Umschalt+E, und leuchtet, solange die Struktur sichtbar ist.
- Das Zahnradmenü der Einstellungen enthält jetzt neben den anderen Ein-/Ausblendschaltern einen Schalter „Ordnerstruktur anzeigen“, in dessen Zeile die Tastenkombination Ctrl+Shift+E angezeigt wird.
- Tetra prüft GitHub auf eine neuere Version und ersetzt sich selbst, wenn der veröffentlichte SHA-256-Prüfwert übereinstimmt. Builds von Vorabversionen wechseln zur nächsten Vorabversion.
- Fehlerdetails der Excel-Bereinigung, von Updateprüfungen und beim Entfernen von Tetra folgen jetzt der Anzeigesprache, statt immer auf Englisch zu erscheinen
- Datumsangaben, Zahlen und Tabellenzellen folgen jetzt der Sprache der Benutzeroberfläche: Vollständige Datumsangaben verwenden deren Reihenfolge (15.03.2024 auf Deutsch), Anzahlen und Dateigrößen deren Trennzeichen (1.234.567 und 1,5 KB), und Vorschauen von Arbeitsmappen schreiben Prozentwerte, Datumsangaben sowie TRUE/FALSE so, wie es Excel in der jeweiligen Sprache tut. Die Einstellungssuche findet Zeilen außerdem über Synonyme in jeder Sprache, und `dm:heute` / `dm:aujourd'hui` funktionieren als Datumsschlüsselwörter.
- Fehlermeldungen für Remoteverbindungen (SFTP/WebDAV/Telefon) und Archive sind jetzt vollständig übersetzt: Der darin genannte Grund bleibt nicht mehr auf Englisch, und einige Meldungen, in denen noch Arke stand, nennen jetzt Tetra.
- Der Suchindex für den gesamten PC wird neben den Einstellungen in `%APPDATA%\Tetra` gespeichert. Ein im lokalen Ordner verbliebener Index wird beim nächsten Start dorthin verschoben.
- Zuverlässigkeit des Suchindex: Treffen zu viele Änderungen gleichzeitig ein oder kann ein Ordner nicht vollständig aufgelistet werden, merkt sich Tetra jetzt über Neustarts hinweg, dass eine Neuerstellung erforderlich ist, statt zuzulassen, dass der Prüfpunkt über fehlende Änderungen hinwegspringt; eine unvollständige Ordnerauflistung markiert die nicht erfassten Dateien nicht mehr als gelöscht.
- Das Installationsprogramm führt das bereits auf dem PC vorhandene Tetra nicht mehr mit Administratorrechten aus: Es fordert es als der Benutzer, der Setup gestartet hat, zum Beenden auf, und eine Installation für alle Benutzer außerhalb von Program Files wird deinstalliert, ohne die vorhandene exe überhaupt auszuführen, sodass eine ersetzte exe über Setup oder den Deinstaller keine Administratorrechte erlangen kann.
- „Nach dem Schließen der Fenster weiterlaufen“ ist für neue Profile jetzt standardmäßig aus; Tetra öffnet auch ohne Hintergrundbetrieb schnell genug. Bestehende Einstellungen bleiben unverändert, und der Schalter ist weiterhin in den Einstellungen und auf der Seite beim ersten Start.
- Die Sprachauswahl (Begrüßungsseite und Einstellungen) listet jetzt direkt nach der Systemsprache Englisch, Japanisch, Koreanisch und Chinesisch auf.
- Der Layout-Editor ordnet „Start“, „Favoriten“, „Dieser PC“ und „Netzwerk“ nicht mehr an. Sie bleiben auf der Favoritenleiste. Bei oben angeordneten Registerkarten bringt das Öffnen des Editors die alte linke Spalte nicht mehr zurück.
- Die Stiftschaltfläche „Layout bearbeiten“ in der Navigationszeile jedes Bereichs ist standardmäßig ausgeblendet; der Layout-Editor lässt sich weiterhin über das Menü der Bereichsleiste („Layout bearbeiten…“) öffnen. Vorhandene Einstellungsdateien blenden den Stift einmalig aus und behalten danach Ihre Auswahl bei. Bei oben angeordneten Registerkarten wird die alte linke Seitenleiste (Start, Favoriten, Dieser PC, Netzwerk) nicht mehr angezeigt, sodass die Dateibereiche die volle Breite nutzen; vertikale Registerkarten bleiben unverändert.
- Durch Ziehen des Tetra-Zeichens in der Titelzeile, der Registerkartenüberschrift oder der Seitenleiste wird das Fenster verschoben.
- „Ordner in Tetra öffnen“ registriert Tetra bei einer benutzerbezogenen Installation nicht mehr computerweit und fordert dafür nie eine Administratorgenehmigung an: Diese Registrierung hätte für jedes Konto auf eine EXE-Datei verwiesen, die ein einzelner Benutzer ersetzen kann. Als Administrator ausgeführte Programme öffnen bei einer benutzerbezogenen Installation weiterhin den Datei-Explorer (die Einstellungen weisen darauf hin, eine Installation für alle Benutzer ändert dies); die Registrierung für alle Benutzer legt jetzt außerdem fest, wer die COM-Klasse von Tetra starten und aufrufen darf, statt dies den Standardeinstellungen des Computers zu überlassen.
- „Ordner in Tetra öffnen“ registriert sich jetzt wie Maguro: Tetra fügt für Ihr Konto einen eigenen Befehl für Ordner und Laufwerke hinzu und macht ihn zum Standard, statt die Ordnerbefehle der Shell zu überschreiben und an eine COM-Klasse zu delegieren. Eine ältere Registrierung wird automatisch übernommen, wobei zuerst der Zustand davor wiederhergestellt wird. Tetra startet auch keinen Prüfprozess mehr, und virtuelle Ordner wie die Systemsteuerung und „Dieser PC“ bleiben beim Datei-Explorer. Win+E funktioniert wie bisher, und die Registrierung für als Administrator ausgeführte Programme erfolgt weiterhin nur über die Schaltfläche „Beheben“.
- Ein neuer Tab (Ctrl+T oder die +-Schaltfläche) öffnet jetzt die Startseite mit Favoriten, Laufwerken und zuletzt verwendeten Dateien statt des Felds „Zu Ordner wechseln“. Das Feld und ein Tab im aktuellen Ordner bleiben unter Einstellungen › Tabs & Seitenleiste wählbar.
- Ein Bereich lässt sich jetzt leichter schließen: Am rechten Ende der Adressleiste jedes Ordnerbereichs sitzt fest ein ×. Bei mehreren Bereichen schließt es diesen Bereich; ist es der einzige Bereich der Registerkarte, schließt es die Registerkarte (eine gesperrte Registerkarte bleibt, wie bei Strg+W). „Bereich schließen“ ist aus dem Symbolleisten-Editor verschwunden, da die Schaltfläche nicht mehr angeordnet werden muss.
- Desktop, Downloads, Dokumente, Bilder, Musik und Videos unter Dieser PC in den Favoriten lassen sich jetzt über Ausblenden im Kontextmenü ausblenden. Ein ausgeblendeter Ordner bleibt in Favoriten verwalten blass sichtbar und kommt über Wieder anzeigen im Kontextmenü zurück.
- Dieser PC in den Favoriten listet jetzt standardmäßig Desktop, Downloads, Dokumente, Bilder, Musik und Videos neben Ihrem Benutzerordner auf, jeweils mit eigenem Symbol.
- „Ordner in Tetra öffnen“ registriert sich jetzt nur für Ihr Konto. Das Ein- oder Ausschalten der Einstellung fragt nie nach Administratorgenehmigung und schreibt nie maschinenweit; die Registrierung für als Administrator ausgeführte Programme erfolgt nur über die Schaltfläche „Beheben“ in den Einstellungen. Ist die Registrierung bereits vorhanden, schreibt Tetra seine COM-Klasse nicht mehr bei jedem Start neu und startet auch keinen Prüfprozess mehr, sodass Endpunktschutz wie Microsoft Defender deutlich weniger Registrierungs- und Prozessaktivität sieht.
- Die Hintergrund-Pipe von Tetra akzeptiert jetzt nur noch denselben Windows-Benutzer, und Tetra prüft vor dem Senden eines Ordners oder einer API-Anforderung, ob die Pipe tatsächlich zu Tetra gehört. Ist die gespeicherte Sicherung des vorherigen Ordner-Handlers beschädigt, hält Tetra jetzt an und zeigt einen Fehler an, statt sie stillschweigend als nicht vorhanden zu behandeln und den Datensatz des vorherigen Handlers zu verlieren.
- Härtung aus einer Plattformprüfung: Ein präpariertes oder beschädigtes NTFS-Volume kann den Speicher des Indexdiensts nicht mehr erschöpfen, und eine abgestürzte Verbindung blockiert ihn nicht mehr. Das Registrieren oder Wiederherstellen des Ordner-Handlers wird zwischen Tetra-Prozessen serialisiert, und nur Tetras eigene Release-Dateinamen zählen als Tetras Registrierung. Ein Ordner, dessen Öffnen Tetra nicht rechtzeitig beantwortet, geht an den Datei-Explorer zurück, statt verloren zu gehen. Das Installieren oder Entfernen des Hintergrunddiensts wird verweigert, solange eine DLL neben Tetra liegt, das keine mitliefert.
- Eine manipulierte Markdown- oder Office-Datei kann die Vorschau nicht mehr blockieren oder zum Absturz bringen: Tief verschachtelte Zitate und Listen werden jenseits einer Tiefenbegrenzung reduziert, und Dokumenttabellen werden auf eine begrenzte Spaltenzahl und Verschachtelungstiefe beschränkt. Das Einfügen eines sehr großen Zwischenablageinhalts in ein Textfeld stoppt jetzt an einer Längenbegrenzung, statt das Fenster einzufrieren, und die Schieberegler für Symbolgröße und Hintergrunddeckkraft melden Bildschirmlesern ihren numerischen Wert und können von diesen auch direkt angepasst werden.
- Härtung für Remote und Vorschau: Eine WebDAV-Liste, die nur tröpfchenweise eintrifft, läuft jetzt in einen Timeout, statt ihren Thread zu blockieren; das Umbenennen einer Datei über SFTP ersetzt keine inzwischen erstellte Datei mehr (wo der Server es unterstützt); hinter einem Telefon, das nicht mehr antwortet, stauen sich keine veralteten Anfragen mehr; und Office-Dokumente und EPUB-Bücher mit einem übergroßen internen Verzeichnis werden abgelehnt, bevor sie gelesen werden.
- Die Eingabe einer Adresse in einem Bereich einer geteilten Registerkarte ändert den Ordner dieses Bereichs, auch wenn die Registerkarte gesperrt ist. Der leere Bereich unter den Registerkarten schließt alle nicht gesperrten Registerkarten und bietet nicht mehr an, die Ordnerstruktur zu erweitern. Jede Registerkarte kann einen Namen erhalten, der bei einem Ordnerwechsel erhalten bleibt.
- Die Teilungspfeile der Titelleiste (Registerkarte rechts und unten duplizieren) verwenden jetzt Ihre Akzentfarbe, im Ruhezustand abgeschwächt und unter dem Zeiger in voller Stärke, damit sich die Bereichssteuerelemente vom Rest der Symbolleiste abheben. Beim Ändern der Hauptfarbe in den Einstellungen ändern sie sich mit.
- Im dunklen Design sind die Pfeile der Teilen-Schaltflächen jetzt fast schwarz auf der hellen Hauptfarbe statt weiß. Im hellen Design bleiben sie weiß.
- Die Teilen-Schaltflächen (Bereich rechts oder unten hinzufügen) sind jetzt mit der Hauptfarbe gefüllt und haben einen weißen Pfeil, sodass sie in der Titelleiste auffallen. Beim Darüberfahren werden sie etwas dunkler und am Bereichslimit bleiben sie grau.
- Die gefüllte Fläche der Teilen-Schaltflächen ist jetzt eingerückt, sodass sie nicht mehr größer wirken als die anderen Symbolleistenschaltflächen. Klickbereich und Abstände bleiben gleich.
- Auf einer ausgewählten farbigen Registerkarte übernehmen die Anzeige der Bereichsanzahl, die Sperrschaltfläche und die Schließen-Schaltfläche jetzt dieselbe weiße Vordergrundfarbe wie der Registerkartenname, damit sie auf der dunklen Füllung sichtbar bleiben.
- Beim Auswählen mehrerer Tags in der Suche werden jetzt Dateien mit einem beliebigen dieser Tags angezeigt, nicht nur Dateien mit allen Tags. Dasselbe gilt für mehrere `tag:`-Begriffe im Suchfeld.
- Das Branding ist jetzt durchgehend Tetra: Die Arke-Highlight-Bilder sind aus „Neuigkeiten“ entfernt, die thailändische Oberfläche sagt Tetra, und Linux-App-ID, Menüeintrag, Polkit-Aktion, Indexdienst, Pakete und `install.sh` gehören Tetra (kein Paket-Repository wird versprochen, da Tetra keines hat). Der Problembericht bietet keine Arke-Supportadresse mehr an, und Dokumentation und Installationsprogramm heißen Tetra. Der Hinweis auf Arke als Grundlage bleibt.
- Der Release-Download heißt jetzt einfach `Tetra.exe` (zusammen mit `Tetra.exe.sha256` und `Tetra.exe.minisig`), und die signierten Versionshinweise liegen als `notes.md` vor – ohne Version oder Architektur in den Dateinamen. Die Version steht im Release-Tag und in der Signatur, die der Updater prüft.
- Tetra hat ein neues Logo: Eine türkisfarbene Tetraederfaltung ersetzt das Vier-Bereiche-Raster im Fenster, auf der Taskleiste und im Installationsprogramm.
- Das Ziehen des Tetra-Logos in der Titelleiste bewegt das Fenster wieder, in jeder Platzierung der Favoriten. Mit der Favoritenleiste oben oder rechts ließ sich der ganze Logo-Bereich nicht ziehen, links das Logo-Bild selbst nicht.
- Absturz im Toolbar-Editor behoben: Eine Schaltfläche auf die leere Fläche hinter der letzten Karte zu ziehen, verschiebt sie jetzt ans Ende, statt die App zu schließen.
- Im Toolbar-Editor zeigt das Zeigen auf eine Schaltfläche in der Leiste oder eine Karte in der Palette nun den vollständigen Namen in einem Tooltip darunter.
- „Im Terminal öffnen (Administrator)“ zeigt jetzt überall, wo sein Symbol erscheint — im Werkzeugleisten-Editor, in der Titelleiste und in Menüs — den ganzen blau-goldenen UAC-Schild. Vorher wurde nur das blaue Viertel des Schilds gezeichnet, das wie ein Blitz aussah.
- Das Schildsymbol des Administrator-Terminals wird jetzt wie jedes andere Befehlssymbol in einer Farbe gezeichnet, statt in Blau und Gold herauszustechen.
- Das Schließen einer Registerkarte während eines Kopier-, Verschiebe- oder Löschvorgangs führt nicht mehr zum Verlust von „Rückgängig“: Der abgeschlossene Vorgang wird auch dann aufgezeichnet, wenn sein Bereich nicht mehr vorhanden ist, und ein Auftrag, dessen Ergebnis nie eintrifft, wird als unbekannt statt als abgeschlossen angezeigt. Bricht ein Rückgängig- oder Wiederholungsvorgang mittendrin ab oder schlägt er fehl, bleiben die übrigen Elemente rückgängig machbar, statt verworfen zu werden.
- Jede Symbolleistenschaltfläche kann verschoben oder entfernt werden. Tetras Akzentfarbe ist Türkis, und die Benutzeroberfläche verwendet die mitgelieferte Schriftart Pretendard JP. Das Einstellungsrad öffnet zunächst ein kurzes Menü; „Einstellungen…“ öffnet die Seite. Gespeicherte Arbeitsbereiche gibt es nicht mehr. Verschachtelte Gruppen im Favoriten-Manager bleiben einspaltig. Alt+Z wird wieder registriert, nachdem ein anderes Programm die Taste freigegeben hat.
- Eine ohne Updatesignatur veröffentlichte Version wird nicht mehr als Update angeboten, statt heruntergeladen und anschließend abgelehnt zu werden.
- Automatische Updateprüfungen finden jetzt höchstens einmal täglich statt — beim Start oder während Tetra weiterläuft, je nachdem, was nach Ablauf eines Tages zuerst eintritt —, statt etwa einmal pro Stunde. Die manuelle Prüfung funktioniert wie bisher jederzeit.
- Updates werden jetzt mit Tetras eigenem Signaturschlüssel überprüft: Ein heruntergeladenes Update wird nur mit einer gültigen minisign-Signatur des in Tetra integrierten Schlüssels installiert, die vor der Installation erneut geprüft wird, unabhängig davon, wie lange es zuvor bereits bereitlag. Direkte Downloads müssen von GitHub stammen, und der Download eines Updates wird bei Erreichen der von GitHub gemeldeten Größe abgebrochen (höchstens 512 MiB). Die README-Datei und die Hinweise zu Systemänderungen beschreiben die stündliche Updateprüfung jetzt korrekt; sie kann in den Einstellungen deaktiviert werden.
- Bei der Frage zum Öffnen von Ordnern auf der Willkommensseite trägt „Ordner in Tetra öffnen" jetzt ein „Empfohlen"-Abzeichen, sodass die empfohlene Wahl leicht zu erkennen ist. Registriert wird erst nach der Auswahl; der Datei-Explorer bleibt die gewählte Option.

## 0.1.4 (2026-12-14)

### Neue Funktionen

- Tags lassen sich im Suchbereich als Chips auswählen, um Dateien zu finden, die alle diese Tags haben (wie `tag:Name`). Unter Einstellungen › Allgemein › Einstellungsdaten lassen sich die Tags auf die fünf Standard-Tags zurücksetzen; ein Standard-Tag, das eine Datei bereits hat, bleibt erhalten, alle anderen Tags werden gelöscht.
- Ein Bereich lässt sich leichter schließen: Am rechten Ende der Adressleiste jedes Ordnerbereichs ist ein × fest angebracht. Bei mehreren Bereichen schließt es diesen Bereich, beim einzigen Bereich des Tabs den Tab. „Bereich schließen“ ist aus dem Toolbar-Editor verschwunden.
- Der Papierkorb im Menü „Dieser PC“ der Favoritenleiste bietet im Kontextmenü nun „Papierkorb leeren“ an und fragt vorher nach.

### Fehlerbehebungen

- Fünf Starter-Tags (Wichtig, Arbeit, Persönlich, Erledigt, Archiv) werden beim ersten Mal angelegt, auch für ein vorhandenes Profil ohne Tags; gelöschte kommen nicht zurück. Das Suchfeld findet markierte Dateien mit `tag:Name`, und ein Rechtsklick auf das Tetra-Zeichen in der Titelleiste zeigt kein leeres Menü mehr.
- Das Ziehen einer Toolbar-Schaltfläche ans leere Ende stürzt nicht mehr ab.

## 0.1.3 (2026-12-14)

### Fehlerbehebungen

- „Ordner in Tetra öffnen“ registriert sich jetzt wie Maguro: Tetra fügt für Ihr Konto einen eigenen Befehl für Ordner und Laufwerke hinzu und macht ihn zum Standard, statt die Ordnerbefehle der Shell zu überschreiben und an eine COM-Klasse zu delegieren. Eine ältere Registrierung wird automatisch übernommen, wobei zuerst der Zustand davor wiederhergestellt wird. Tetra startet auch keinen Prüfprozess mehr, und virtuelle Ordner wie die Systemsteuerung und „Dieser PC“ bleiben beim Datei-Explorer. Win+E funktioniert wie bisher, und die Registrierung für als Administrator ausgeführte Programme erfolgt weiterhin nur über die Schaltfläche „Beheben“.
- „Ordner in Tetra öffnen“ registriert sich jetzt nur für Ihr Konto. Das Ein- oder Ausschalten der Einstellung fragt nie nach Administratorgenehmigung und schreibt nie maschinenweit; die Registrierung für als Administrator ausgeführte Programme erfolgt nur über die Schaltfläche „Beheben“ in den Einstellungen. Ist die Registrierung bereits vorhanden, schreibt Tetra seine COM-Klasse nicht mehr bei jedem Start neu und startet auch keinen Prüfprozess mehr, sodass Endpunktschutz wie Microsoft Defender deutlich weniger Registrierungs- und Prozessaktivität sieht.
- Der Ordnerbaum zeigt jetzt auch Ordner auf einem Dateiserver: Netzlaufwerke, zuletzt geöffnete Freigaben und gespeicherte Remote-Orte sind Wurzeln in der Baumspalte, und der Baum öffnet sich dort bis zum aktuellen Ordner wie auf einer lokalen Festplatte. Auch der Baum in der Seitenleiste folgt Netzwerkordnern unter „Netzwerk“.

## 0.1.2 (2026-12-14)

### Fehlerbehebungen

- „Neuigkeiten“ jetzt in allen zehn Sprachen: Die Änderungsprotokolle auf Deutsch, Spanisch, Französisch, brasilianischem Portugiesisch und Russisch sind vollständig übersetzt, ohne Rückgriff auf die englische Fassung, und jede künftige Änderung muss vor einer Veröffentlichung in alle neun anderen Sprachen übersetzt werden
- Das Aufnahmedatum eines Fotos in der Vorschau und in den Eigenschaften richtet sich nach der Datumsreihenfolge der Sprache der Benutzeroberfläche, statt immer mit dem Jahr zu beginnen
- Prozentangaben — Zoom, Oberflächenskalierung, Hintergrunddeckkraft — verwenden im Französischen den landesüblichen Abstand vor %

## 0.1.1 (2026-12-13)

### Fehlerbehebungen

- Der Release-Download heißt jetzt einfach `Tetra.exe` (und `notes.md` für die Release-Notes), ohne Version oder Architektur im Dateinamen. Das automatische Update sucht ab diesem Release nach diesen festen Namen.
- Fehlerdetails sind in allen zehn Sprachen übersetzt: Excel-Aufräumen, Archiv-Entpacken, Remote-Fehler (SFTP/WebDAV) sowie Update-/Entfernungsmeldungen mischen kein Englisch mehr in andere Sprachen.
- What's new, der Installer und die Beschreibung des Indexdienstes sprechen jetzt alle zehn Sprachen, statt auf Englisch oder Chinesisch zurückzufallen.
- Daten, Zahlen und Suchschlüsselwörter folgen der UI-Sprache.

## 0.1.0 (2026-12-13)

Die erste stabile Version von Tetra. Tetra ist ein Windows-Datei-Explorer, der als Fork von [Koimsurai/Arke](https://github.com/Koimsurai/Arke) entwickelt wurde — vielen Dank an den Autor und die Mitwirkenden von Arke für die schnelle, solide Grundlage, auf der Tetra aufbaut. Die Versionsnummerierung für Tetra selbst beginnt wieder bei 0.1.0; die Beta-Builds davor wurden nach Arke nummeriert (0.13.0-beta.x).

### Neue Funktionen

- Bis zu vier Bereiche nebeneinander (1, 2 horizontal, 2 vertikal, 2x2, 3), jeweils mit eigenen Registerkarten
- Frei organisierbare Favoritengruppen sowie ein Favoriten-Popup im Stil von Browser-Lesezeichen über Ctrl+Alt+D
- Vertikale Registerkarten, Registerkartenfarben und Registerkartensperre über das Kontextmenü der Registerkarte
- Ordnerstrukturspalte (Ctrl+Shift+E), die dem aktiven Bereich folgt
- Dateikorb: Dateien von überall sammeln und per Drag & Drop auf sein Fenster ziehen
- Ordnervergleich (Ctrl+Shift+D) mit den Kennzeichnungen „Neuer“ / „Nur hier“
- Begrüßung beim ersten Start mit Sprachauswahl; die Sprachauswahlfelder führen Englisch, Japanisch, Koreanisch und Chinesisch zuerst auf
- Signierte automatische Updates: Tetra installiert nur Updates mit einer gültigen minisign-Signatur, die mit Tetras eigenem Updateschlüssel erstellt wurde; geprüft wird höchstens einmal täglich

**Updating from a beta**

Beta-Builds (0.13.0-beta.13 und früher) vertrauen einem anderen Signaturschlüssel und können daher nicht automatisch auf 0.1.0 aktualisiert werden. Die exe von der Release-Seite herunterladen und die aktuelle `tetra.exe` einmalig manuell ersetzen. Ab 0.1.0 funktioniert die automatische Aktualisierung wieder.

## 0.12.3 (2026-12-10)

### Fehlerbehebungen

- Von Arke aus nach dessen Selbstaktualisierung oder Installation geöffnete Programme schließen sich nicht mehr von selbst (Firefox schloss sich nach wenigen Sekunden): Das vom Installationsprogramm gestartete Arke startet jetzt wieder wie über das Startmenü (#414)
- Mit „Der letzte Ordner“ als Startort kehren angeheftete Registerkarten nach dem Schließen und erneuten Öffnen von Arke zurück (#1107)
- Beim Einfügen von außerhalb einer virtuellen Maschine kopierten Dateien wird gewartet, solange diese noch eintreffen, auch wenn die virtuelle Maschine sie zunächst unter einem anderen Namen schreibt (#678)
- Die Einstellung für das Datumsformat zeigt jetzt als Beispiel die Uhrzeit in der Schreibweise an, die dein PC für Datumsangaben verwendet, statt eines festen Datums
- Das Arke-Logo in der oberen linken Ecke und der Bereich darum dienen ebenfalls zum Verschieben des Fensters, sodass ein größtenteils über den rechten Rand hinausgeschobenes Fenster zurückgezogen werden kann (#1116)
- F2 unmittelbar nach dem Anklicken eines Favoriten in der Seitenleiste benennt den Favoriten wie im Datei-Explorer um, wenn in der Liste nichts ausgewählt ist (#1045)
- Bei Ausführung unter einem anderen Konto folgt das Arke-Design „System“ dem Desktop, auf dem es angezeigt wird; die Einstellungen weisen darauf hin, dass der Hintergrundmodus dann nicht gilt; die russische Starteinstellung ist korrekt lesbar und wird in jeder Sprache über mehr Suchbegriffe gefunden (#1118)
- Die Schriftartenliste in den Einstellungen hat eine Bildlaufleiste, wie die anderen langen Listen (#1136)
- Ctrl+Up, Ctrl+Down, Ctrl+Home und Ctrl+End (sowie Ctrl+Left und Ctrl+Right in Symbolansichten) bewegen den Cursor, ohne die Auswahl zu ändern, sodass nicht nebeneinanderliegende Elemente über die Tastatur mit Ctrl+Space ausgewählt werden können (#1160)
- Nach dem Öffnen von Arke mit Win+E öffnet das Loslassen der Windows-Taste keinen Launcher mehr, der so eingestellt ist, dass er sich mit der Windows-Taste allein öffnet, wie etwa Raycast (#1143)
- Das Löschen in den Papierkorb auf einem Laufwerk, dessen Papierkorb sehr viele Elemente enthält, bleibt nicht mehr bei „Wird vorbereitet“ hängen, während Arke den Papierkorb zählt: Der Löschvorgang läuft bis zum Abschluss der Zählung über Windows, „Abbrechen“ funktioniert währenddessen, und eine durch das Schließen von Arke unterbrochene Zählung wird beim nächsten Mal an dieser Stelle fortgesetzt (#1163)
- Das endgültige Löschen eines großen Ordners wie `node_modules` hält das Laufwerk nicht mehr so auf Trab, dass andere Programme blockieren: Arke löscht mit weniger Threads gleichzeitig, wenn mehr Threads nur in der Warteschlange des Laufwerks auflaufen würden, mit allen, wenn das Laufwerk mithält, und lässt Datenträgerzugriffe anderer Programme vorgehen (#1032)
- Arke hindert dich nicht mehr mit „Wird verwendet“ daran, einen Ordner zu verschieben, umzubenennen oder zu löschen, nur weil eine Registerkarte oder ein erweiterter Ordner noch einen Ordner darin anzeigt (#1131)
- Der erste Rechtsklick nach dem Start von Arke zeigt die Befehle eines Programms unter „Weitere Optionen“ nicht mehr doppelt an, einmal als Zeilen und erneut in einem eigenen Untermenü, wie es bei Bandizip der Fall war (#941)
- Eine Datei in einer Vorgängerversion einer Freigabe (einem `@GMT-`-Ordner aus Vorgängerversionen) wird in ihrem Programm geöffnet, statt für einen Ordner gehalten zu werden (#1125)
- Das Entpacken eines RAR-Archivs mit dem Windows-eigenen tar schlägt nicht mehr fehl, wenn tar nur Warnungen zu Einträgen ausgibt, die es unverändert weitergereicht hat; kann Arke den Datenstrom nicht lesen, nennt die Meldung die Fehlerstelle, statt die Warnungen von tar aufzulisten
- Start zeigt Benachrichtigungen über Aktionen an, die von dort ausgeführt wurden, etwa wenn ein Laufwerk nicht über seine Karte ausgeworfen werden konnte; zuvor blieben diese hinter Start verborgen
- Wenn ein Laufwerk nicht ausgeworfen werden kann, weil ein Programm es verwendet, bietet die Benachrichtigung „Wiederholen“ und „Mit Windows auswerfen“ an; Letzteres lässt Windows wie beim „Auswerfen“ im Datei-Explorer nachfragen, ob der Vorgang erzwungen werden soll
- Dateien, die aus einem anderen Programm hereingezogen werden, etwa aus einem ZIP-Ordner im Datei-Explorer, werden nicht mehr ignoriert, wenn sie direkt nach dem Tippen in Arke abgelegt werden (etwa nach dem Benennen eines neuen Ordners)
- Beim Öffnen einer Netzwerkfreigabe wird nicht mehr gemeldet, dass keine Verbindung möglich ist, wenn sie sich einwandfrei öffnen lässt, etwa auf einem PC, dessen Firewall oder Proxy Arkes eigene Schnellprüfung des Servers blockiert (#1161)
- Beim Bearbeiten des Layouts sieht die Ablage nicht mehr so aus, als ließe sie sich eigenständig ziehen: Sie wird zusammen mit Favoriten verschoben; zuvor blieb das Ziehen ohne Wirkung (#1027)
- Das gleichzeitige Umbenennen mehrerer Elemente erfolgt wie im Datei-Explorer: ohne Nummern, wenn keine zwei Elemente dieselbe Erweiterung haben, andernfalls mit Nummern, die innerhalb jeder Erweiterung gezählt werden (#1173)
- Bei einem heruntergeladenen Update wird die Signatur unmittelbar vor der Installation erneut geprüft, auch wenn es auf einen Neustart gewartet hat
- Der Hintergrund-Indizierungsdienst schließt bei seinen Liveänderungen dieselben Ordner aus wie bei seiner ersten Auflistung und sendet nur das eigene Profil, wenn er nicht ermitteln kann, wo sich die Profile befinden
- WebDAV-Speicherorte folgen Weiterleitungen eines Servers selbst, jedoch nur innerhalb desselben Servers und niemals von https zu http
- Gemerkte Kennwörter für SFTP- und WebDAV-Speicherorte werden für Schema, Benutzername, Server und Port des Speicherorts gespeichert, nicht nur für den Server. Ein zuvor gespeichertes Kennwort bleibt für den einzigen gespeicherten Speicherort auf seinem Server erhalten; andernfalls wird einmalig erneut danach gefragt
- Elemente, die ein SFTP- oder WebDAV-Server oder ein Telefon mit einem ungültigen Namen auflistet (leer, `..` oder mit `/` oder `\`), werden ausgelassen; das Löschen eines Ordners auf einem Server beschränkt sich ausschließlich auf den Ordner selbst
- Das Entpacken stoppt mit „Datenträger voll“, bevor auf dem Laufwerk kein Speicherplatz mehr verbliebe; ein Element, das mehr Daten enthält, als sein Archiv angibt, stoppt den Vorgang an dieser Stelle
- Durch Ziehen des Suchfelds in der Titelleiste wird das Fenster auch auf der Seite „Start“, im Papierkorb und in den Einstellungen verschoben, wie in einem Ordner
- Beim Maximieren des Fensters oder Ändern seiner Größe auf der Seite „Start“, im Papierkorb oder in den Einstellungen bleibt das Suchfeld in der Titelleiste zentriert, statt an seiner bisherigen Position zu verbleiben
- Was Arke soeben erstellt oder in den angezeigten Ordner kopiert oder verschoben hat, erscheint dort auch dann, wenn Windows die Änderung nicht meldet, und nicht erst nach F5 (#1130)
- In der gruppierten Symbolansicht wählt ein weit unten in einem langen Ordner aufgezogener Auswahlrahmen die Elemente unter ihm aus, nicht solche, die eine Zeile oder weiter darüber liegen (#1182)
- Beim Durchlaufen von Bildern in Quick Look mit den Pfeiltasten bleibt das aktuell angezeigte Bild sichtbar, bis das nächste bereit ist, ohne leeres oder schwarzes Aufblitzen dazwischen (#1184)
- Die Bibliotheken für die SFTP-Anmeldung wurden mit den neuesten Fehlerbehebungen aktualisiert
- Ist „Ordner in der Liste erweitern“ aktiviert, zeigen die Ordner innerhalb eines erweiterten Ordners in der Detailansicht ihre Größe an statt eines leeren Felds (#1193)

## 0.12.2 (2026-12-09)

### Fehlerbehebungen

- Die EXE-Datei ist etwa 3 MB kleiner
- Ein Befehl aus dem Windows-Menü wird weiterhin ausgeführt, wenn die Menüerweiterung eines anderen Programms bei geöffnetem Menü abgestürzt ist, statt zu melden, dass das Windows-Menü geschlossen wurde (#949)
- Beim Kopieren oder Verschieben einer Datei mit mehr als 4 GB auf ein FAT32-Laufwerk wird gemeldet, dass FAT32 sie nicht aufnehmen kann, statt eines Fehlercodes (#1015)
- Ist „Ordner in Arke öffnen“ aktiviert, öffnet `control fonts` die Seite „Schriftarten“ statt „Dokumente“ (#1003), und Orte, die Arke dem Datei-Explorer überlässt, etwa Ordner eines Telefons, kehren nicht mehr zu Arke zurück (#913)
- Bildschirmleseprogramme: Das Betätigen von „Entpacken“ ohne Kennwort führt zurück zum Kennwortfeld, und ein Fehler beim Entfernen von Arke wird vorgelesen
- „Weitere Optionen“ enthält bei einer Datei auch die App-Befehle, die Windows in seinem klassischen Menü auslässt, obwohl sie für alle Dateien bestimmt sind, etwa die Bitdefender-Überprüfung, die es nur bei Ordnern gab (#809), oder die von Kaspersky und QQ (#1047)
- Win+E sollte Arke auf mehr PCs öffnen, auf denen Windows die Tastenkombination direkt an den Datei-Explorer weiterleitet: Arke berücksichtigt nun auch den selbst erkannten Druck der Windows-Taste. Öffnet sich weiterhin der Datei-Explorer, gibt das Protokoll an, ob das E Arke erreicht hat (#34)
- Das Schließen des letzten Fensters oder das Beenden von Arke während eines Kopier- oder Verschiebevorgangs bricht diesen nicht mehr ab und hinterlässt keine beschädigte Datei: Arke schließt den Vorgang ab und wird dann beendet (#1078)
- Ist die Sprache auf „System“ eingestellt, folgt Arke der Windows-Anzeigesprache statt dem regionalen Format. Unterscheiden sich diese beiden auf dem PC, ändert sich Arkes Sprache; zum Beibehalten der bisherigen Sprache in den Einstellungen eine Sprache auswählen (#1076)
- Fehlt die Berechtigung zum Öffnen eines Ordners, wird dies gemeldet, statt eine Fehlernummer anzuzeigen (#1069)
- An SFTP-Speicherorten ist die Anmeldung mit einer RSA-Schlüsseldatei möglich (OpenSSH- oder unverschlüsseltes PEM-Format, 2048 Bit oder mehr) (#1030)
- Wird Arke mit dem Kennwort eines anderen Kontos als Administrator ausgeführt, läuft es weiterhin unter diesem Konto, statt unter dem aktuell angemeldeten Konto neu zu starten (#1036)
- Benutzerdefinierte Ordnersymbole und andere Symbole haben keinen weißen Rand mehr (#1093)
- Durch die Windows-Richtlinie (NoDrives) ausgeblendete Laufwerke werden auch in Arke ausgeblendet, wie im Datei-Explorer (#1088)
- Unterhalb der Registerkarten platzierte Abschnitte der Seitenleiste werden direkt unter diesen angezeigt, statt am unteren Fensterrand (#1091)
- „In Terminal öffnen“ öffnet Windows Terminal auch dann, wenn sein wt.exe-Alias deaktiviert ist, und verwendet ohne Windows Terminal PowerShell 7 vor Windows PowerShell (#1094)
- Das endgültige Löschen eines Ordners mit vielen Unterordnern wie `node_modules` ist auf einer SSD um ein Vielfaches schneller: 60,000 Dateien in 6,000 Ordnern benötigten auf einem Test-PC 3 s statt 21 s (#1032)
- Arke fragt Synchronisierungsclients wie Nutstore deutlich seltener nach den Dateien in einem Cloudordner, was diese ständig beschäftigen und andere Programme beim Öffnen von Dateien dort verlangsamen konnte (#1059)
- „Papierkorb leeren“ und „Alle wiederherstellen“ in der Seitenleiste fragen direkt an der aktuellen Stelle nach, statt zuerst den Papierkorb zu öffnen (#1057)
- „Immer auf diesem Gerät beibehalten“ und „Speicherplatz freigeben“ funktionieren bei Dateien mit sehr langen Pfaden (#1010) und werden bei einer Ablehnung durch das Synchronisierungsprogramm kurzzeitig wiederholt (#1035)
- Ein Kopiervorgang, den Windows noch abschließt, zeigt „Wird abgeschlossen …“ statt „100 % abgeschlossen“ (#1058)
- Das Kontextmenü lässt das Untermenü eines Programms weg, wenn alle seine Einträge bereits im Menü daneben stehen, wie bei Bandizip (#941)
- Beim Umbenennen einer Kachel in der Seitenleiste verschiebt sich ihr Symbol nicht mehr, und ein Klick auf eine andere Stelle übernimmt den neuen Namen (#1045)
- Favoriten werden beim Scrollen über der Seitenleiste nicht mehr abgeblendet (#1055)
- Ordner mit vielen Dateien auf Smartphones öffnen sich deutlich schneller, und Fotos und Videos auf Smartphones zeigen Miniaturansichten (#1009)
- Bilder und PDFs, für die Arke keine Miniaturansicht erstellen kann, verwenden die von Windows oder einem installierten Programm für Miniaturansichten erstellte (#751)
- Aus einem WeChat-Chat gezogene Dateien sind nicht mehr schreibgeschützt (#482)
- Der Pfeil auf Verknüpfungen ist bei mittleren und größeren Symbolen so klein wie im Datei-Explorer (#851)
- Das Ausschließen eines Ordners aus der Suche hält diese nicht mehr an: Der Index liefert während seiner Aktualisierung weiter Antworten, und die Liste der gerade aktiven Ordner in den Einstellungen bleibt an ihrem Platz
- Die Fortschrittsmeldung beim Kopieren oder Verschieben zeigt zuerst die verbleibende Zeit, damit diese nie abgeschnitten wird, und ein Klick darauf öffnet die Liste der Dateivorgänge
- Die Einstellungen für das Erscheinungsbild sind übersichtlicher: Der Name der Akzentfarbe steht neben dem Titel statt neben „Benutzerdefiniert“ (#957), und der Hintergrundfarbton, der zum Dateibereich passt, ist als solcher gekennzeichnet (#960)
- Bilder und Symbole, die größer als in ihrer Originalgröße dargestellt werden, haben keine feine Linie mehr an der Kante
- Einstellungen › Suche findet auszuschließende Ordner nach Namen: einen Teil des Namens eingeben und den Ordner auswählen oder einen Pfad einfügen
- Netzwerkorte, die auf einen gesamten Server verweisen, erscheinen in der Seitenleiste und zeigen beim Öffnen dessen Freigaben (#938)
- Beim Einfügen von Dateien, die außerhalb einer virtuellen Maschine kopiert wurden, wird gewartet, bis sie angekommen sind, statt dass der Vorgang fehlschlägt (#678)
- Ein Schild in der Titelleiste zeigt an, wenn Arke als Administrator ausgeführt wird, und erklärt, warum Ordner dann in eigenen Fenstern geöffnet werden (#955)
- Das Schließen von Arke hinterlässt keinen Fehler „Ungültiges Fensterhandle“ mehr im Protokoll (#934)
- Bei Chinesisch (vereinfacht) enthält der Name einer neuen Textdatei kein Leerzeichen mehr (#921)
- Das Kontextmenü einer Datei enthält den Windows-Eintrag „Zu Favoriten hinzufügen“ nicht mehr, der sie zu „Start“ im Datei-Explorer statt zu den Arke-Favoriten hinzufügt (#666)

## 0.12.1 (2026-12-08)

### Fehlerbehebungen

- Im Kontextmenü wird nichts mehr doppelt angezeigt: Die Windows-Einträge „Neu“ und „In Terminal öffnen“ werden aus „Weitere Optionen“ entfernt, da das Arke-Menü eigene Einträge hat, und eine Zeile, die ein Programm auf zwei Arten hinzufügt, wird nur einmal angezeigt. „Neu“ enthält jetzt auch die Typen, die Store-Apps hinzufügen, etwa das Bitmapbild von Paint, und „Neu › Verknüpfung“ öffnet den Windows-Assistenten, statt eine leere Verknüpfung zu hinterlassen (#702) (#853) (#941)
- Beim Schließen eines Fensters wird sein Speicher wieder freigegeben. Bisher blieben bei jedem über die Schließen-Schaltfläche oder mit Alt+F4 geschlossenen Fenster etwa 30 MB Arbeitsspeicher und 90 MB Grafikspeicher belegt, solange Arke im Infobereich lief (#986) (#658)
- Die Vorschau einer Textdatei mit sehr langen Zeilen, etwa einer JSON-Datei in einer einzigen Zeile, läuft flüssig (#951)
- Kleinere Korrekturen: Auf einen Ordner in den Suchergebnissen abgelegte Dateien landen in diesem Ordner; eine neben dem Original eingefügte Kopie wird ausgewählt; Esc bricht einen Ziehvorgang bei gedrückter Ctrl-Taste ab; Shift+Left und Shift+Right erweitern die Auswahl in den Symbolansichten (#990); beim Umbenennen bei ausgeblendeten Erweiterungen werden am Ende eingegebene Leerzeichen entfernt (#998); das Fenster kann bei geöffneter Rückfrage verschoben werden (#996); die Schaltflächen der Seitenleiste überschneiden sich nicht mehr mit den oberen Registerkarten (#985); die Einstellungen zeigen Win+E als deaktiviert an, solange Arke keine Ordner öffnet; ein langsamer Start öffnet kein zweites Fenster mehr (#933)
- Beim Löschen in den Papierkorb wird zuerst geprüft, ob der eigene Ordner darin wirklich Ihnen gehört und kein Link oder der eines anderen Benutzers ist; andernfalls übernimmt Windows das Löschen. Das ist auf einem von mehreren Personen genutzten PC wichtig
- Das Verschieben und Kopieren auf SFTP- und WebDAV-Server und von diesen ist sicherer: Dateien, deren Namen unter Windows gleich sind (A.txt und a.txt), erhalten alle einen eigenen Namen, eine Datei, die ersetzt wird, bleibt erhalten, bis die neue vollständig ist, und ein verschobener Ordner wird erst gelöscht, wenn alles darin kopiert wurde
- arke --restore-explorer funktioniert auch aus einer portablen Kopie, falls das Arke gelöscht wurde, das Ordner geöffnet hat
- Arke öffnet ein Fenster schneller, während es im Hintergrund läuft: Es schaltet auf volle Geschwindigkeit zurück, sobald ein Fenster angefordert wird (#933)
- Das Abbrechen eines Kopier- oder Verschiebevorgangs stoppt ihn sofort, auch mitten in einer großen Datei (#1005)
- Ein Netzwerkort, der eine Verknüpfung zu sich selbst enthält, wird geöffnet, statt zwischen zwei Ordnern hin- und herzuspringen (#1007)
- Das Protokoll verwendet die Zeit Ihres PCs statt UTC und erklärt, warum Win+E den Datei-Explorer geöffnet hat (#34)
- Dateien, die eine Sicherheitssoftware Arkes schnelles Kopieren nicht lesen lässt, werden stattdessen von Windows kopiert, bevor Arke Administratorrechte anfordert (#993)
- Die Einstellung „Schnelles Kopieren“ beschreibt, was sie bewirkt (#961)
- Bildschirmleseprogramme geben jede Auswahlmöglichkeit im Dialogfeld für bereits vergebene Namen aus und weisen darauf hin, dass „Weiter“ den Kopier- oder Verschiebevorgang startet
- Aufgeteilte Archive lassen sich öffnen: .7z.001- und .zip.001-Sätze sowie .zip mit .z01-Teilen

## 0.12.0 (2026-12-07)

### Highlights

- **Layout-Editor**: Im neuen Layout-Editor ziehen Sie die Schaltflächen der Bereichsleiste und die Abschnitte der Seitenleiste direkt im Fenster. Ausgeblendetes kann jederzeit wieder eingeblendet werden. (#521, #614, #646, #648) <!-- media: layout-editor -->
- **Fotoansicht**: Eine neue Fotoansicht (Ctrl+Shift+9) ordnet Bilder in engen Spalten entsprechend ihrer jeweiligen Form an, ohne sie zuzuschneiden. (#289) (#962) <!-- media: photo-wall -->
- **Neue Sprachen**: Arke ist jetzt auch auf Russisch, Französisch und Koreanisch verfügbar, entsprechend der Windows-Anzeigesprache oder Ihrer Auswahl in den Einstellungen. (#877) (#906) (#631) <!-- media: languages -->
- **Neue Einstellungen**: Die Einstellungen bestehen jetzt aus elf aufgeräumteren Seiten, auf denen Änderungen gekennzeichnet sind und sich jede mit einem ↺ zurücksetzen lässt. <!-- media: settings -->

### Neue Funktionen

- Die Integrations-API hat einen neuen Befehl `search`: Skripte und Launcher können mit der eigenen Suchsyntax von Arke den gesamten Computer durchsuchen und erhalten die passenden Pfade in der Reihenfolge zurück, in der die Suche unter „Dieser PC“ sie auflistet (#432).
- Das Kontextmenü einer Registerkarte enthält „Registerkarten rechts schließen“ (bei Registerkarten in der Seitenleiste „Registerkarten darunter schließen“) und „Doppelte Registerkarten schließen“. Letzteres schließt Registerkarten, die denselben Ordner wie eine frühere Registerkarte anzeigen, und behält jeweils die erste und die aktuelle Registerkarte bei; angeheftete Registerkarten bleiben bei beiden Befehlen geöffnet. Beim Schließen mehrerer Registerkarten hintereinander mit der Maus auf der Registerkartenleiste behalten die übrigen Registerkarten ihre Breite, bis der Zeiger die Leiste verlässt, sodass die Schließen-Schaltfläche der nächsten Registerkarte direkt unter dem Zeiger liegt. Einer angehefteten Registerkarte kann über ihr Kontextmenü (Umbenennen) ein eigener Name gegeben werden: Er wird anstelle des Ordnernamens angezeigt, bleibt mit der Anheftung erhalten, und ein leerer Name stellt den Ordnernamen wieder her. Beim Zeigen auf eine angeheftete Registerkarte wird ihr vollständiger Name angezeigt, und Bildschirmleseprogramme lesen sie als angeheftet. (#457) (#440) (#488) (#873)
- Die Standardansicht für neue Registerkarten in den Einstellungen bietet jetzt Extra große, große, mittelgroße und kleine Symbole sowie Details und Spalten (#477)
- Eine standardmäßig deaktivierte Spalte „Abmessungen“ für die Ansicht „Details“: Per Rechtsklick auf die Spaltenüberschrift (oder über die Einstellungen) lassen sich Breite und Höhe jedes Bilds anzeigen, z. B. „4000 × 3000“. Sie kann nach Pixelanzahl sortiert werden; die Größen werden im Hintergrund nur für die sichtbaren Zeilen aus den Headern der Bilder gelesen (#151)
- Ein neuer Schalter unter Einstellungen › Kontextmenü zeigt die von Windows und anderen Programmen hinzugefügten Einträge unter einer Trennlinie direkt im Hauptmenü an, statt unter „Weitere Optionen“. Arkes eigene Einträge erscheinen sofort; leere Zeilen halten die Plätze der übrigen Einträge frei, während diese eingelesen werden, damit das Menü nicht springt, und beim ersten Mal weist eine Leiste oben darauf hin, dass sie angeheftet werden können. „Weitere Optionen“ enthält jetzt auch Befehle, die Apps nur dem neuen Kontextmenü von Windows 11 hinzufügen, etwa „Scannen“ eines Antivirenprogramms, und wiederholt nicht mehr den Windows-Befehl „In Terminal öffnen“, den Arkes eigenes Menü bereits enthält. Für den Datei-Explorer blockierte Kontextmenübefehle (unter Shell Extensions\Blocked, wie von Kontextmenü-Tools) bleiben ebenfalls außen vor. Wie im Datei-Explorer werden Windows-Befehle, die nur bei gedrückter Shift-Taste erscheinen, z. B. „Eingabeaufforderung hier öffnen“, nur aufgeführt, wenn das Menü bei gedrückter Shift-Taste geöffnet wird (Rechtsklick oder Shift+Menu); Shift+F10 öffnet das übliche Menü. (#809) (#702) (#731)
- Das Vorschauprogramm für Space hat eine neue Einstellung „Meldung bei Auswahländerung“: Während seine Vorschau geöffnet ist, sendet der Wechsel zu einer anderen Datei diese Meldung an die Pipe des Programms (mit der neuen Datei als `{file}`), sodass die Vorschau der Auswahl folgt.
- In den Symbolansichten (mittelgroße Symbole und größer) zeigt ein Ordner mit Bildern jetzt wie im Datei-Explorer die ersten beiden davon in seinem Symbol. Es werden nur lokale Datenträger gelesen, und bei deaktivierter Option „Miniaturansichten anzeigen“ ändert sich nichts. (#324) (#705)
- Weitere Dateien zeigen eine Miniaturansicht: EPUB-Bücher zeigen ihr Cover, sehr große Bilder (z. B. ein 70 MB großes PNG) eine Miniaturansicht statt eines einfachen Symbols, und Dateien von Typen, für die Windows einen Miniaturansichten-Anbieter bereitstellt, z. B. makrofähige Word- und Excel-Dokumente, Visio-Zeichnungen und Schriftarten, zeigen ihre Miniaturansicht in den Symbolansichten wie im Datei-Explorer; eine Datei, für die Windows keine erstellt, behält ihr Symbol. (#748) (#824) (#777)
- Mit installiertem Hintergrunddienst findet die Suche in „Dieser PC“ Dateien und Ordner in OneDrive und Dropbox, einschließlich ausschließlich online verfügbarer Elemente, ohne etwas herunterzuladen. Die globale Suche führt einen Ordner bei Änderungen darin nicht mehr jedes Mal erneut auf: Ein riesiger Ordner, dem ein Programm ständig Dateien hinzufügt (Hunderttausende von Dateien), wird etwa einmal pro Minute statt alle paar Sekunden überprüft, was die ständige Datenträgeraktivität und die schwankende Speicherauslastung beendet; neue Dateien darin werden weiterhin sofort gefunden. Einstellungen › Suche zeigt jetzt einen Indexstatus: wie viele Elemente jedes Laufwerk enthält, wann es zuletzt geändert wurde und welche Ordner sich in der letzten Stunde am meisten geändert haben, die sich jeweils über eine Schaltfläche von der Suche ausschließen lassen. (#827) (#884)
- Arke ist jetzt auch auf Russisch, Französisch und Koreanisch verfügbar, entsprechend der Windows-Anzeigesprache oder der Auswahl in den Einstellungen. (#877) (#906) (#631)
- Im Layout-Editor wird die Dateiliste abgeblendet, jeder anordenbare Bereich erhält eine umrandete, beschriftete Fläche, jede Navigationsschaltfläche kann zwischen der oberen Zeile der Seitenleiste und der Bereichsleiste verschoben werden, und bei Registerkarten oben lässt sich anhand zweier Bilder wählen, ob die Registerkartenleiste in der Titelleiste erscheint. Ausgeblendete Elemente bleiben an ihrer Stelle abgeblendet und kommen per Klick zurück, und ein roter Papierkorb blendet aus, was darauf abgelegt wird, und zeigt an, was er nicht aufnehmen kann. Fertig übernimmt die Änderungen, Esc oder Abbrechen stellt alles wieder her, und Alle zurücksetzen setzt das gesamte Layout zurück. Öffnen über den Stift neben Aktualisieren, „Layout bearbeiten…“ im Menü einer Bereichsleisten-Schaltfläche oder „Layout bearbeiten“ in der Befehlspalette; auch per Tastatur bedienbar.
- Im neuen Layout-Editor lassen sich die Schaltflächen der Bereichsleiste und die Abschnitte der Seitenleiste direkt im Fenster ziehen. Alles Ausgeblendete lässt sich jederzeit wieder einblenden. (#521, #614, #646, #648)
- Im Layout-Editor zeigt die Bereichsleiste alle Schaltflächen an ihrem Platz; ihr Aussehen lässt sich ohne Auswahl, mit ausgewählten Dateien oder in der geteilten Ansicht in der Vorschau prüfen. Beide Bereiche einer geteilten Registerkarte werden angezeigt, gezogene Elemente behalten ihr Aussehen, während die übrigen zur Seite gleiten, und beim Zeigen auf ein Element wird sein Name direkt darunter eingeblendet. Auch ohne Editor: Rechtsklick auf eine Schaltfläche der Bereichsleiste bietet Nach links, Nach rechts und Ausblenden, Rechtsklick auf die Überschrift eines Seitenleistenabschnitts (einschließlich der Registerkarten) Nach oben und Nach unten; alternativ Shift+Alt mit Left oder Right bzw. Up oder Down darauf drücken. Unter die Registerkarten verschobene Abschnitte erhalten darunter eine eigene Liste. Zurück, Vorwärts und Aktualisieren lassen sich aus der oberen Zeile der Seitenleiste an den Anfang der Leiste jedes Bereichs verschieben, wo die Schaltflächen jedes Bereichs seinen eigenen Verlauf verwenden: Rechtsklick auf Zurück oder Vorwärts und „In Bereichsleiste verschieben“ wählen („In Seitenleiste verschieben“ holt sie zurück); Aktualisieren lässt sich über sein Kontextmenü ausblenden. Tastenkürzel und Menübefehle ausgeblendeter Schaltflächen funktionieren weiter; ausgeblendete Schaltflächen kommen über „Ausgeblendete Elemente anzeigen“ im Kontextmenü der Bereichsleiste zurück, ausgeblendete Abschnitte über denselben Eintrag in den Kontextmenüs der Seitenleiste. Dies ersetzt die Kontrollkästchen unter Einstellungen › Seitenleiste und Start, und „Bereichsleiste zurücksetzen“ und „Seitenleistenabschnitte zurücksetzen“ stellen sie mit Rückgängig wieder her. Einstellungen › Darstellung enthält Layout bearbeiten, Layout zurücksetzen (mit Rückgängig) sowie die aus den Symbolleisten und der Seitenleiste ausgeblendeten Elemente, jeweils mit einer Schaltfläche Anzeigen, und „Layout bearbeiten…“ steht auch im Kontextmenü des leeren Bereichs der Seitenleiste, des leeren Bereichs der Registerkartenleiste und der gesamten Bereichsleiste; Alle zurücksetzen in den Einstellungen behält die Anordnung bei. Bei Registerkarten oben und ausgeblendeten Seitenleistenabschnitten verschwindet die Seitenleiste: Einstellungen wandert in die Titelzeile und die Navigationsschaltflächen, einschließlich der von Start, in die Bereichsleiste. (#614, #646) (#521, #648) (#707)
- Beim Schreiben in der Dateiliste mit einer chinesischen, japanischen oder koreanischen Eingabemethode springt die Auswahl jetzt wie im Datei-Explorer zu einem passenden Element: Der zusammengesetzte Text erscheint in einem kleinen Feld unter dem ausgewählten Element, und der übernommene Text wählt das erste Element aus, dessen Name damit beginnt.
- Shift+Alt mit den Pfeiltasten verschiebt einen Favoriten unter Start oder in der Seitenleiste oder einen angehefteten Befehl unter Einstellungen › Kontextmenü dorthin, wohin die Pfeiltaste allein führen würde: um einen Platz bzw. bei den Karten auf Start um eine Zeile nach oben oder unten. Shift+Alt+Home oder End verschiebt ihn an die erste oder letzte Position. Der Tastaturfokus bleibt darauf, und Bildschirmleseprogramme geben die neue Position aus. Unter Einstellungen › Kontextmenü lassen sich die angehefteten Windows-Befehle und die Programme bei „Öffnen mit“ auch mit Tab erreichen und mit Delete entfernen, wie über ihre Schaltfläche Entfernen; der Tastaturfokus wechselt anschließend zur nächsten Zeile. (#836)
- Das Kontextmenü eines Ordners und die Befehlspalette enthalten jetzt „In geteiltem Bereich öffnen“, das den Ordner auf der anderen Seite der Registerkarte öffnet und die Registerkarte zuerst teilt, wenn sie noch nicht geteilt ist; der Befehl hat kein Tastenkürzel, bis ihm in den Einstellungen eines zugewiesen wird
- Beim Rechtsklick auf eine Datei ist „Öffnen mit“ jetzt wie im Datei-Explorer ein Untermenü: die von Windows für den Dateityp angebotenen Apps, die in den Einstellungen hinzugefügten Apps und dann „Andere App auswählen“. Die Zugriffstaste bleibt erhalten, und das eigene „Öffnen mit“ von Windows wird unter „Weitere Optionen anzeigen“ nicht mehr wiederholt. Das Menü „Neu“ eines Ordners listet dieselben Einträge wie der Datei-Explorer: Ordner, Verknüpfung (der Windows-Verknüpfungsassistent) und jeden Dateityp, den Programme hinzufügen, z. B. Word-Dokumente oder Excel-Arbeitsmappen; der Name der neuen Datei kann wie bisher beim Textdokument sofort bearbeitet werden. Die Menübuchstaben entsprechen denen des Datei-Explorers: Öffnen mit: H, Pfad kopieren: A, Zu Favoriten hinzufügen: Q, Öffnen oder im Windows-Datei-Explorer anzeigen: X überall sowie unter „Neu“ Ordner: F und Verknüpfung: S; Zu Ablage hinzufügen wechselte zu L. Wie im Datei-Explorer befindet sich die Zeile mit den Schaltflächen Ausschneiden, Kopieren, Umbenennen und Löschen oben, wenn sich das Menü nach unten öffnet, und unten, wenn es nach oben öffnen muss, sodass sie immer neben dem Zeiger liegt. Die Pins neben den oben im Menü angehefteten Befehlen erscheinen nur in der Zeile unter dem Zeiger oder dem Tastaturfokus, statt als Spalte von Pins im Menü. (#821) (#735) (#702) (#671) (#822)
- Einfügen mit einem Bild oder Text in der Zwischenablage (und keinen Dateien) erstellt jetzt eine neue Datei im Ordner: eine .png für ein Bild, eine UTF-8-.txt für Text, benannt nach Datum und Uhrzeit (#675)
- Die Adressleiste endet jetzt in einer ⌄-Schaltfläche (auch Alt+Down oder F4 bei der Eingabe eines Pfads), die die letzten 20 besuchten oder eingegebenen Ordner auflistet, neueste zuerst, jeden nur einmal, mit einer Zeile zum Löschen der Liste
- In der Fotos-Ansicht zeigt die obere Leiste den aktuellen Monat und öffnet eine Liste von Monaten zum Wechseln; beim Scrollen erscheinen die Jahre entlang der Bildlaufleiste, Ctrl+wheel ändert die Bildgröße, beim Umbenennen, Löschen oder Hinzufügen von Bildern wird nur ihre Spalte neu angeordnet, und Ansicht und Bildgröße werden pro Ordner gespeichert (#289)
- Eine neue Fotos-Ansicht (Ctrl+Shift+9) ordnet Bilder in engen Spalten in ihrer jeweiligen Form an, ohne Zuschnitt. (#289) (#962)
- Text im Vorschaubereich und in Quick Look lässt sich mit der Maus markieren (ziehen, Doppelklick auf ein Wort, Shift+click) und mit Ctrl+C oder einem Rechtsklick kopieren: Text- und Codedateien, Markdown und der Text von Word-Dokumenten und Folien. Die Markdown-Vorschau und Quick Look zeigen auch Bilder an, auf die eine Datei über einen Pfad innerhalb ihres eigenen Ordners verweist (`![](img/a.png)`, `<img src="a.png">`); bei Webbildern, Pfaden, die aus dem Ordner herausführen, sowie fehlenden oder übergroßen Bildern wird weiterhin ihre Beschreibung angezeigt. Der Vorschaubereich zeigt die Größe eines ausgewählten Ordners mit allem, was darin enthalten ist, im Hintergrund berechnet (währenddessen „Wird berechnet…“), auch wenn „Ordnergrößen berechnen“ deaktiviert ist; die Details darunter lassen sich mit der Schaltfläche neben „Info“ einklappen, sodass die Vorschau den gesamten Bereich ausfüllt. Arke merkt sich die Einstellung. (#273) (#554) (#180)
- Die Karte „Allgemein“ des Eigenschaftenfensters listet jetzt die Abmessungen eines Bilds und das Ziel eines symbolischen Links oder einer Junction auf; die beiden Kartenspalten werden ausgeglichen, damit unter der kürzeren kein Leerraum bleibt. Unter Eigenschaften lässt sich über „Ändern...“ neben „Öffnen mit“ jetzt wie im Datei-Explorer die Standard-App für den Dateityp auswählen, statt die Datei zu öffnen. (#830)
- Quick Look spielt jetzt Audiodateien wie Videos ab, mit einer Leiste für Wiedergabe und Pause, Position und Länge; die Fenstergröße lässt sich durch Ziehen an den Rändern ändern: Arke merkt sich die Größe, und ein Doppelklick auf einen Rand setzt diese Seite auf Automatik zurück. Left und Right wechseln jetzt in jeder Ansicht wie in Windows Photos immer zur vorherigen und nächsten Datei (Up und Down bewegen sich in der Symbolansicht weiterhin zeilenweise), und der Hinweis unten weist darauf hin; beim Wechsel zu einer anderen Datei mit den Pfeiltasten geben Bildschirmleseprogramme wie beim Öffnen von Quick Look auch deren Details (Typ, Größe) aus, nicht nur den Namen. Die Liste der Elemente, die Quick Look für einen Ordner anzeigt, lässt sich anklicken: Quick Look wird geschlossen, der Ordner geöffnet und das Element ausgewählt, wie bei der Liste im Vorschaubereich. Quick Look ist auch ein Befehl unter Einstellungen > Tastenkürzel, standardmäßig mit Space und Shift+Space; dort lassen sich die Tasten entfernen, damit Space Quick Look nicht mehr öffnet. (#546) (#795) (#508)
- Camera-Raw-Dateien (CR2, CR3, NEF, ARW, DNG, RAF, ORF, RW2 und mehr) zeigen die in ihnen enthaltene Vorschau als Miniaturansicht, im Vorschaubereich und in Quick Look, mit Kamera- und Belichtungsdaten, ohne installierten Raw-Codec (#333)
- Der Papierkorb funktioniert mehr wie ein Ordner: Seine Elemente zeigen wie Dateien anderswo Miniaturansichten und Dateisymbole, lassen sich durch Ziehen eines Auswahlrahmens aus dem leeren Bereich auswählen und können wie im Datei-Explorer in einen Ordner gezogen (in einer Registerkarte, der Seitenleiste oder auf dem Desktop) oder ausgeschnitten und dort eingefügt werden, um sie an diesem Ort wiederherzustellen. Er reagiert auf dieselben Tasten wie ein Ordner: Home, End, Page Up und Page Down bewegen sich durch die Elemente, Shift+Delete löscht endgültig (mit derselben Bestätigung), das Menü eines Elements hat Zugriffstasten (D für Endgültig löschen, auch mit Shift), und im Bestätigungsdialog wechseln Left und Right zwischen den Schaltflächen, Y oder N beantworten sie. Die Papierkorb-Zeile in der Seitenleiste hat „Papierkorb leeren“ und „Alle wiederherstellen“ in ihrem Kontextmenü; beide fragen zuerst nach, wie die Schaltflächen auf der Seite. Beim Leeren direkt nach dem Löschen von Dateien wird einen Moment auf Dateien gewartet, die das System noch festhält, statt „Zugriff verweigert“ zu melden; es wird angegeben, wie viele Elemente gelöscht wurden und wie viele nicht gelöscht werden konnten, und bei einer noch verwendeten Datei erscheint der Hinweis, es gleich noch einmal zu versuchen. (#372) (#812) (#739) (#795) (#844) (#679) (#899)
- Das Kontextmenü eines Suchergebnisses enthält „Dateipfad öffnen“ (in dieser Registerkarte, mit ausgewähltem Element) und „Dateipfad in neuer Registerkarte öffnen“; bei ausgewählten Ergebnissen aus mehreren Ordnern öffnet der Befehl für neue Registerkarten jeden Ordner in einer eigenen Registerkarte, bis zu 8 (#487) (#695)
- Einstellungen › Darstellung enthält drei Designkacheln (Hell, Dunkel, System), wobei „Dunkler Stil“ darunter auswählt, welches dunkle Design Dunkel und System verwenden, eine Reihe runder Akzentfarbfelder, wobei „Benutzerdefiniert“ den Farbtonstreifen und Farbcode öffnet, und eine Karte „Fensterhintergrund“ für Material und Tönung. Geänderte Einstellungen lassen sich auch über ihr Kontextmenü zurücksetzen, eine ganze Seite mit „Diese Seite zurücksetzen“ oder alles mit „Alle auf Standardwerte zurücksetzen“ unter Allgemein, das zuerst nachfragt und rückgängig gemacht werden kann; Favoriten, Kontextmenü, Tastenkürzel, Suchausschlüsse und die Zusammenarbeit von Arke mit Windows (Öffnen von Ordnern, Win+E, Startmenü, Start bei der Anmeldung, Ausführung im Hintergrund) bleiben erhalten.
- Die Einstellungen verteilen sich jetzt auf elf übersichtlichere Seiten, die geänderte Werte markieren und jeweils mit ↺ zurückgesetzt werden können.
- Es gibt jetzt den Befehl „Dateinamenerweiterungen ein- oder ausblenden“: in der Befehlspalette zu finden oder mit einem Tastenkürzel unter Einstellungen > Tastenkürzel zu versehen (standardmäßig keines). (#880)
- Ein Klick auf die Elementanzahl in der Statusleiste zeigt jetzt die Größe des Ordners: zuerst die Größe der darin enthaltenen Dateien, dann nach der Berechnung im Hintergrund die Gesamtgröße einschließlich Unterordnern. Erneut klicken, um sie auszublenden. (#775)
- Bei oben angeordneten Registerkarten kann die Registerkartenleiste in der Titelleiste liegen: Registerkarten, „+“ und die Schaltfläche „Arbeitsbereiche“ teilen sich die Zeile mit den Fensterschaltflächen, die Suche wandert in das Pfadfeld (dessen Lupe oder Ctrl+F verwandelt es in das Suchfeld), eine Liste „Alle Registerkarten“ erscheint, sobald die Registerkarten nicht mehr hineinpassen, und die Schaltfläche, mit der die Registerkarten zurück in die Seitenleiste verschoben werden, befindet sich in der Titelzeile. Zurück, Weiter und Aktualisieren können ebenfalls am Anfang der Titelleiste stehen. Dort behalten die Registerkarten ihre normale Breite, statt neben einer großen leeren Lücke zu schrumpfen, und bei Einstellungen, Start und Papierkorb erscheint das Suchfeld dort, wo bei einer Ordnerregisterkarte das Pfadfeld ist; bei den übrigen Seiten sitzt es dort, wo es bei einer Ordnerregisterkarte ist, und ist ebenso breit, sodass es beim Wechseln der Registerkarten an seinem Platz bleibt.
- Der Befehl „Nach oben“ öffnet im Stammverzeichnis eines Laufwerks (C:\) jetzt Start und setzt den Tastaturfokus auf dieses Laufwerk, sodass eine Sprachausgabe ansagt, wo man gelandet ist; die Schaltfläche „Nach oben“ ist dort nicht mehr deaktiviert. Neuer Befehl „Zu Start wechseln“ in der Befehlspalette, dem unter Einstellungen › Tastenkombinationen eine Tastenkombination zugewiesen werden kann. (#878)
- Der Einrichtungsassistent ist jetzt eine Willkommensseite, die erste Registerkarte beim allerersten Start von Arke, auf der bereits ausgewählt ist, was die meisten möchten: Eine einzige Schaltfläche „Erste Schritte“ übernimmt alles (die Bedienweise des Datei-Explorers, das Aussehen, Ihre Schnellzugriff-Ordner als Favoriten; an Windows ändert sich nichts, sofern Sie dies nicht auswählen), und die Registerkarte wird zu Start, während „Anpassen“ alle Auswahlmöglichkeiten auf derselben Seite zeigt, jetzt einschließlich der Position der Registerkarten. Einstellungen › Info und Updates › Willkommensseite öffnet sie erneut.
- Der Bereich „Neuigkeiten“ beginnt jetzt mit den Highlights einer Version als Karten, jede mit einem Bild, und fasst die übrigen neuen Funktionen und Fehlerbehebungen mit Angabe ihrer Anzahl darunter zusammen. Er öffnet sich nur nach einem Update mit Highlights von selbst (auch wenn die Version mit den Highlights übersprungen wurde); nach anderen Updates meldet ein Hinweis in der Ecke, dass Arke aktualisiert wurde, und öffnet ihn.
- Arbeitsbereiche lassen sich leichter finden: Das Kontextmenü einer Registerkarte und das Menü der Überschrift „Registerkarten“ enthalten „Registerkarten als Arbeitsbereich speichern…“ und listen die gespeicherten Arbeitsbereiche auf, die sich jeweils mit einem Klick öffnen lassen. Ein neuer Arbeitsbereich wird nach seinen Registerkarten benannt („Downloads + 2“) statt „Arbeitsbereich“ und kann weiterhin umbenannt werden; ein gespeicherter kann jetzt über „Mit aktuellen Registerkarten aktualisieren“ mit den geöffneten Registerkarten aktualisiert werden, neben „Umbenennen“ und „Löschen“ in seiner Zeile im Bereich „Arbeitsbereiche“, und die Benachrichtigung bietet „Rückgängig“ an, aber Arbeitsbereiche ändern sich weiterhin nie von selbst. Ein gespeicherter Arbeitsbereich merkt sich auch, welche Ordner in der Detailsliste erweitert waren („Ordner in der Liste erweitern“), und erweitert sie beim Öffnen wieder. (#445) (#760)

### Fehlerbehebungen

- Eine Datei, die vom Desktop in einen Ordner in Arke verschoben wird, hinterlässt ihr Symbol nicht mehr auf dem Desktop, und Datei-Explorer-Fenster und der Desktop werden jetzt sofort aktualisiert, nachdem Arke selbst Elemente verschiebt, kopiert, löscht, umbenennt oder erstellt (#831)
- Einstellungen › Info und Updates: „Neuigkeiten in dieser Version“ und „Neuigkeiten nach dem Update anzeigen“ befinden sich jetzt direkt unter der Updatekarte, und in der Beschreibung der letzteren Option steht, dass nur bei Versionen mit Highlights eine Registerkarte geöffnet wird; der Downloadpfad, die Einstellungsdatei und die Deinstallation sind einfache Zeilen unter „Netzwerk- und Dateispeicherorte“, und das Datum der letzten Überprüfung wird so formatiert, wie die Dateiliste Datumsangaben in Ihrer Sprache schreibt. Unter Einstellungen › Durchsuchen ist „Statusleiste unter der Liste“ eine eigene Zeile statt einer Zeile unter „Kontrollkästchen anzeigen“.
- Die Akzentfarbe „Windows“ entspricht jetzt der in den Windows-Einstellungen angezeigten Farbe statt einem dunkleren Mix davon und ändert sich mit, wenn sie sich mit dem Hintergrundbild ändert. (#958)
- Die Tasten Browser Back und Browser Forward sowie die Zurück- und Vorwärtsgesten von Maus- und Gestensoftware navigieren jetzt wie Alt+Left und Alt+Right zurück und vorwärts (#472)
- Das Einfügen aus dem Verlauf eines Zwischenablagen-Managers (z. B. Ditto oder CopyQ) funktioniert jetzt in Arke: Das Element wird in das fokussierte Textfeld oder die Dateiliste eingefügt, statt dass nichts geschieht.
- In der Spaltenansicht lässt sich jetzt aus einem leeren Bereich der aktuellen Spalte ein Auswahlrechteck ziehen, um mehrere Elemente auszuwählen. (#797)
- Wird Ctrl gedrückt gehalten und dann eines von mehreren ausgewählten Elementen gezogen, werden wie im Datei-Explorer alle kopiert, nicht nur das unter dem Zeiger.
- Das Kopieren von Dateien ist jetzt sichtbar: Die kopierten Elemente blinken kurz auf. Ausgeschnittene Elemente bleiben auch in der linken Spalte der Spaltenansicht abgeblendet, nachdem Sie daneben einen Ordner geöffnet haben
- „In name\ extrahieren“ fügt keinen zweiten Ordner mehr hinzu, wenn das Archiv bereits ein einzelner Ordner ist: Sein Inhalt landet direkt in „name\“. RAR-Sätze, die nach der WinRAR-Regel „letzte Nummer + 1“ benannt sind (z. B. `name.1.rar` und `name.2.rar`), werden jetzt mit allen ihren Volumes entpackt, und unter Windows 10 meldet das Entpacken eines RAR-, 7z- oder xz / bzip2 / zstd-Tar-Archivs, dass Windows 10 das Format nicht unterstützt, statt anzudeuten, die Datei sei möglicherweise beschädigt; „Mit Standard-App öffnen“ daneben übergibt die Datei an das Programm, das Windows dafür vorgesehen hat. (#450) (#858)
- Eine Datei, deren Typ Windows mit Arke öffnet (eine .7z-Datei, für die das Öffnen mit Arke festgelegt ist), wird jetzt mit einem Hinweis in ihrem Ordner ausgewählt angezeigt, statt dass Arke Fenster um Fenster öffnet, bis es hängt; und eine Anforderung, die innerhalb weniger Sekunden immer wieder zwischen Arke und dem Datei-Explorer hin- und herwechselt, wird ignoriert
- Eine kürzlich verwendete Datei unter Start hat jetzt wie im Datei-Explorer „Aus zuletzt verwendeten Dateien entfernen“ in ihrem Kontextmenü: Die Datei wird sofort aus der Liste entfernt. (#696)
- Die Symbolansicht zentriert ihr Raster jetzt: Der Abstand links neben der ersten Symbolspalte entspricht dem rechts neben der letzten, statt etwa 5 px links und 30 px rechts. (#854)
- Das Kandidatenfenster der Eingabemethode erscheint unter dem Suchfeld und dem Feld „Neue Registerkarte“, wenn die Eingabe in einem leeren Feld beginnt, statt in einer Ecke des Bildschirms. (#876)
- Desktop, Downloads, Dokumente, Bilder, Musik und Videos zeigen in der Dateiliste ihre eigenen Symbole, auch nachdem sie auf ein anderes Laufwerk verschoben wurden, statt eines einfachen Ordners (#915)
- Problemberichte enthalten jetzt das Protokoll von vor dem letzten Neustart von Arke und wesentlich mehr aktuelle Zeilen, sodass auch das enthalten ist, was wenige Minuten zuvor passiert ist. Bei älteren Windows-10-Builds erhält das Protokoll nicht mehr für jedes geöffnete oder geschlossene Fenster eine Fehlerzeile, und Fehlerzeilen aus der Fensterebene nennen jetzt die Datei, aus der sie stammen.
- Ein Fenster, das beim letzten Schließen von Arke maximiert war, öffnet sich jetzt sofort maximiert, ohne zuerst in der Standardgröße zu erscheinen (#244)
- Wenn „Element auswählen, wenn der Zeiger darauf ruht“ aktiviert ist, ändert das Bewegen des Zeigers über ein anderes Element bei geöffnetem Kontextmenü die Auswahl nicht mehr, sodass „Löschen“ und die anderen Befehle des Menüs auf das Element angewendet werden, das Sie mit der rechten Maustaste angeklickt haben. (#935)
- Im dunklen Design haben Menüs und Dropdowns keinen schwarzen Rand und harten Schatten mehr, sondern einen weichen Schatten wie Dialoge, und bei eingestellter Hintergrundtönung übernehmen auch Menüs, Dropdowns, QuickInfos und Dialoge die Tönung (#798)
- Netzwerkorte werden nicht mehr doppelt aufgeführt, und ein entfernter Ort bleibt entfernt, wenn Sie ihn erneut besuchen, bis Sie ihn in die Adressleiste eingeben. (#250)
- Die Eingabe einer Systemsteuerungsseite in der Schreibweise des Datei-Explorers (z. B. `Control Panel\Hardware and Sound`), eines `shell:`-Ordners oder eines `::{CLSID}`-Objekts in die Adressleiste öffnet das Ziel jetzt im Datei-Explorer; bei einer Seite, die Windows dort nicht aufführt, wird gemeldet, dass sie nicht gefunden wurde, und Ordner werden weiterhin in Arke geöffnet (#504)
- Die Seitenleiste, die über der eingeklappten geöffnet wurde, schließt sich jetzt, wenn der Zeiger das Fenster verlässt, statt geöffnet zu bleiben. (#841)
- Ein in der Warteschlange wartender Vorgang zeigt jetzt seine Position an, z. B. „In Warteschlange (2 von 5)“. (#741)
- F2 benennt einen Favoriten, ein Laufwerk oder einen Netzwerkort in der Seitenleiste um, und ein Favorit unter Start kann auch bei reduzierter Seitenleiste und eingeklappten Favoriten umbenannt werden. (#795)
- Wenn „Dateinamenerweiterungen anzeigen“ deaktiviert ist, zeigt das Umbenennen einer Datei jetzt wie im Datei-Explorer nur ihren Namen ohne Erweiterung an, und die Erweiterung bleibt erhalten. Ein Klick auf ein anderes Element während des Umbenennens belässt die Auswahl auf dem angeklickten Element; bisher sprang sie zurück auf das umbenannte. (#663) (#874)
- In der Detailansicht und der Spaltenansicht lässt sich jetzt wie im Datei-Explorer durch Ziehen aus dem leeren Bereich einer nicht ausgewählten Zeile (nach dem Namen, zwischen Spalten, neben der Größe) ein Auswahlrechteck aufziehen; ausgewählte Elemente werden weiterhin verschoben oder kopiert, wenn sie von einer beliebigen Stelle ihrer Zeile aus gezogen werden, und bei jedem Element geschieht dies über sein Symbol oder seinen Text. (#917) (#871) (#973)
- Ein Klick in persischen, arabischen oder hebräischen Text im Umbenennungsfeld, im Eigenschaftenfenster sowie in den Such- und Adressfeldern setzt die Einfügemarke jetzt an die angeklickte Stelle, und die Einfügemarke wird dort gezeichnet, wo sie sich tatsächlich befindet (#868)
- Sprachausgaben lesen Dateinamen so, wie die Liste sie anzeigt: ohne Erweiterung, solange Erweiterungen ausgeblendet sind. (#880)
- Wenn NVDA beim Öffnen eines Arke-Fensters bereits läuft, folgt es jetzt von Anfang an dem Tastaturfokus in diesem Fenster und liest jedes Element vor, während Sie sich durch die Dateiliste oder Quick Look bewegen. Zuvor hat NVDA das Fenster manchmal einen Moment betrachtet, bevor Arkes Unterstützung für Sprachausgaben bereit war, und blieb dann bei Tastaturbewegungen stumm.
- Das Ziehen des Suchfelds bewegt jetzt tatsächlich das Fenster, wie der Rest der Titelleiste; in 0.11 blieb das Fenster an Ort und Stelle.
- Ein Klick in das leere Suchfeld startet jetzt wie Ctrl+F mit dem unter Einstellungen › Suche gewählten Suchbereich; die Einstellung heißt jetzt „Standardsuchbereich“. (#896) (#833)
- Die Suche in den Unterordnern und auf dem gesamten PC ignoriert wie der Datei-Explorer die Groß-/Kleinschreibung: „Heronite“ findet jetzt auch heronite.zip
- Ctrl+Alt+Space fügt das Element unter dem Cursor wie Ctrl+Space der Auswahl hinzu oder entfernt es daraus: Verwenden Sie es dort, wo Ctrl+Space die chinesische Eingabemethode ein- und ausschaltet. (#944)
- Verknüpfungen (`.lnk`- und `.url`-Dateien) zeigen jetzt wie im Datei-Explorer bei jeder Symbolgröße den kleinen Verknüpfungspfeil auf ihrem Symbol
- Beim Aufzeichnen einer Tastenkombination wie Ctrl+Shift+- werden jetzt die gedrückten Tasten statt des umgeschalteten Symbols (Ctrl+_) angezeigt und angesagt, und früher gespeicherte Tastenkombinationen werden auf dieselbe Weise angezeigt (#883)
- In einer geteilten Registerkarte lässt sich die aktive Seite leichter unterscheiden: Neben ihrer Akzentkante ist ihr Hintergrund leicht mit der Akzentfarbe getönt
- Das Zoomen auf einem Präzisionstouchpad ändert jetzt die Symbolgröße, wie Ctrl+Mausrad. (#825)
- Ein in Arke gelöschter oder verschobener Ordner wird jetzt sofort aus der Ordnerstruktur in der Seitenleiste entfernt; Ordner, die andere Programme im angezeigten Ordner erstellen oder löschen, werden ebenfalls hinzugefügt oder entfernt. Die übrigen Ordner in der Struktur werden beim erneuten Erweitern aktualisiert. (#914)
- Ziffern haben in der Oberfläche jetzt alle dieselbe Breite, sodass Namen und Zahlen wie „202611“ und „202622“ wie im Datei-Explorer bündig ausgerichtet sind.
- Der Hinweis „In den Papierkorb verschoben“ (und andere Hinweise) schließt sich jetzt nach der üblichen Zeit immer von selbst, auch wenn mehrmals hintereinander gelöscht wird; die automatische Schließung wartet nur, solange der Zeiger darauf zeigt. (#887)
- Bei aktivierten automatischen Updates wird ein gefundenes Update jetzt als eine einzige Karte angezeigt, die sich an Ort und Stelle ändert („0.12.0 gefunden, wird im Hintergrund heruntergeladen: 43%“, dann „Jetzt neu starten“), anstatt zuerst kurz „Verfügbar“ mit Schaltflächen einzublenden. Das Aktivieren automatischer Updates löst sofort eine Prüfung aus; ein Update, das heruntergeladen wird, während Arke ohne geöffnetes Fenster im Hintergrund läuft, wird sofort installiert, sodass das nächste Fenster die neue Version zeigt; eine Testversion, die neuer als die stabile Version ist, gibt an, wann sie wechselt; und in den Einstellungen wird angezeigt, wann Arke zuletzt geprüft hat. Beim Aktualisieren von Arke muss der Hintergrunddienst für die Suche außerdem nicht mehr jedes Mal manuell aktualisiert werden; in den Einstellungen wird sein Update nur angeboten, wenn der installierte Dienst zu alt ist, um mit dieser Version zusammenzuarbeiten.
- Win+E öffnet weiterhin Arke, während Arke im Hintergrund läuft, auf PCs, auf denen Windows Win+E direkt an den Datei-Explorer sendet; zuvor konnte Win+E nach einer Weile wieder den Datei-Explorer öffnen, bis Arke neu gestartet wurde (#34)

## 0.11.2 (2026-12-04)

### Fehlerbehebungen

- Im Eigenschaftenfenster wechseln Tab und Shift+Tab zwischen den Steuerelementen, Space schaltet die Kontrollkästchen „Schreibgeschützt“ und „Versteckt“ um, und Bildschirmleser lesen sie als Kontrollkästchen mit ihrem Zustand, einschließlich „teilweise“ (#795)
  
Wenn ein Dateivorgang fehlschlägt, während der Tastaturfokus in der Dateiliste liegt, z. B. beim Löschen einer Datei, die gerade verwendet wird, wechselt der Tastaturfokus zur Schaltfläche „Wiederholen“ oder „Schließen“ der Fehlermeldung, und Bildschirmleser lesen die Meldung; Esc kehrt zur Liste zurück, und F6 erreicht eine eingeblendete Fehlermeldung (#795)
- Die Menüs von Start, der Seitenleiste und den Registerkarten haben jetzt Zugriffstasten, die wie im Menü der Dateiliste unterstrichen und Bildschirmlesern mitgeteilt werden, und das Drücken eines Buchstabens führt den zugehörigen Eintrag aus. Auch die Schaltfläche „Öffnen mit“ von Quick Look hat eine Tastenkombination, Ctrl+Shift+Enter, und die Schaltflächen nennen ihre Tastenkombinationen. Tab springt im Bereich „Ansichtsoptionen“ von der letzten Auswahl zurück zur ersten (#795)
- Bildschirmleser können die Tastenkombination (z. B. Alt+Enter) und die Zugriffstaste jedes Kontextmenüeintrags lesen, wie in den Menüs des Datei-Explorers (#795)
- Die Menüs der Karten auf Start, der Registerkarten, der Seitenleistenzeilen und des Verlaufs von Zurück und Weiter erhalten beim Öffnen den Tastaturfokus: Die Pfeiltasten, Home, End, Enter und Esc funktionieren darin, Bildschirmleser lesen jeden Eintrag, und beim Schließen des Menüs kehrt der Tastaturfokus an seine vorherige Position zurück (#795)
- Bildschirmleser lesen jetzt Quick Look (mit Typ und Größe des Elements), während es geöffnet ist, und das Eigenschaftenfenster, sobald es geöffnet wird, anstatt stumm zu bleiben (#795)
- Bildschirmleser und Tastatur: Enter auf einem Element im Papierkorb öffnet dessen Menü („Wiederherstellen“, „Ursprünglichen Speicherort öffnen“, „Endgültig löschen“); auf der Seite, die angezeigt wird, wenn ein Ordner nicht geöffnet werden kann, liegt der Tastaturfokus auf „Wiederholen“ oder „Anmelden“, und Tab und die Pfeiltasten wechseln zwischen den Schaltflächen; beim Anmelden wird die Meldung nicht mehr erneut über dem Anmeldedialog vorgelesen; schlägt eine Wiederherstellung oder endgültige Löschung im Papierkorb fehl, wird der Tastaturfokus auf die zugehörige Meldung gesetzt (#795)
- Der NVDA-Befehl „Statusleiste vorlesen“ (NVDA+End) liest jetzt die Anzahl der Elemente und die Auswahl im aktuellen Ordner vor (#795)
- Wenn Arke für alle Benutzer installiert und „Ordner in Arke öffnen“ aktiviert ist, öffnen als Administrator ausgeführte Programme (z. B. „Dateipfad öffnen“ im Task-Manager) Ordner in Arke, anstatt mit „Klasse nicht registriert“ zu scheitern; Arke läuft weiterhin unter dem eigenen Benutzerkonto, nicht als Administrator (#451)
- Als Administrator ausgeführte Programme (z. B. „Dateipfad öffnen“ im Task-Manager) öffnen Ordner jetzt bei jeder Arke-Installation in Arke, nicht nur bei einer Installation für alle Benutzer: Beim Aktivieren von „Ordner in Arke öffnen“ wird einmalig eine Administratorgenehmigung angefordert, und Arke läuft weiterhin unter dem eigenen Benutzerkonto. Wird sie abgelehnt, verwenden nur diese Programme weiterhin den Datei-Explorer, und die Einstellungen bieten „Korrigieren“ an, um erneut zu fragen; beim Deaktivieren der Einstellung wird die Registrierung wieder entfernt (#451, #629)
- Nach „Mit Datei-Explorer brennen“ auf einem leeren Rohling bleiben die Fenster, die der Datei-Explorer während des Brennens auf diesem Laufwerk öffnet, im Datei-Explorer, anstatt erneut in Arke geöffnet zu werden (#470)
- Ein von einem Cloudanbieter wie Synology Drive synchronisierter Ordner behält in den Favoriten und unter Dieser PC seinen eigenen Namen, anstatt den Namen des Anbieters anzuzeigen. (#801)
- Das „In Ordner anzeigen“ anderer Programme schlägt nach dem Verschieben oder Löschen der Arke-Installation, über die sie gestartet wurden, nicht mehr wiederholt mit „Klasse nicht registriert“ fehl: Bei aktiviertem „Ordner in Arke öffnen“ erneuert Arke bei jedem Start die Registrierung, die sie verwenden (#750, #793)
- Im Dialog „Einige Namen sind bereits vergeben“ liegt der Tastaturfokus zunächst auf „Weiter“, Tab erreicht jede Schaltfläche, einschließlich „Beide behalten“, „Ersetzen“ und „Überspringen“ für jedes Element, und Enter und Space betätigen sie, sodass Benutzer von Bildschirmlesern darauf antworten können (#795)
- Start, Papierkorb und Einstellungen in der Seitenleiste lassen sich wie ein Ordner öffnen: Ctrl+Klick öffnet die Seite in einer neuen Registerkarte im Hintergrund, Ctrl+Shift+Klick oder Ctrl+Mittelklick in einer neuen Registerkarte im Vordergrund, und Ctrl+Klick schließt geöffnete Einstellungen nicht mehr. (#591, #787)
- Jedes Steuerelement der Dialoge „Netzlaufwerk“ und „Arbeitsbereiche“ kann mit Tab erreicht werden: Ihre Textfelder sind Tabstopps, Tab bleibt nicht mehr im Arbeitsbereichsnamen hängen, und die Optionszeilen (Verbindungstyp, Laufwerksbuchstabe, Anmeldemethode) sind jeweils ein Tabstopp, in dem die Pfeiltasten eine Option auswählen. Der Bestätigungsdialog des Papierkorbs erhält beim Öffnen den Tastaturfokus, sodass Enter, Esc und Tab sofort darin funktionieren (#795)
- Bei kompakter Dichte wird der Belegungsbalken des letzten Laufwerks unter Dieser PC in der Seitenleiste nicht mehr abgeschnitten. (#673)
- Die benutzerdefinierten Ordnersymbole der Favoriten bleiben in der Seitenleiste scharf, während die Start- oder Einstellungsseite geöffnet ist. (#761)
- Beim Umbenennen eines Favoriten in der Seitenleiste können wieder Leerzeichen eingegeben werden (#807)
- Beim Filtern eines Ordners im Suchfeld wird die Groß-/Kleinschreibung ignoriert: Die Eingabe von „Heronite“ findet jetzt heronite#2.0.0.zip
- Favoriten auf der Startseite zeigen das benutzerdefinierte Symbol eines Ordners an, wie in der Seitenleiste
- „Umbenennen“ im Menü eines Favoriten auf Start funktioniert auch bei eingeklappter Seitenleiste, und F2 benennt einen Favoriten auf Start um. Beim Einklappen der Seitenleiste mit Ctrl+B wechselt der Tastaturfokus, wenn er sich darin befindet, zum Ordner, anstatt verloren zu gehen (#795)
- Beim Tippen in das Suchfeld auf Start werden die Suchoptionen darunter jetzt geschlossen, wie in einem Ordner, anstatt weiterhin die Ergebnisse zu verdecken
- Der Tastaturfokus bleibt nicht mehr im Nichts zurück, wo Tab und die Tastenkombinationen nicht mehr funktionieren und ein Bildschirmleser verstummt: Esc kehrt aus dem Menü einer Seitenleistenzeile zur Zeile zurück; Zurück und Weiter zwischen einem Ordner und Start oder dem Papierkorb setzen den Tastaturfokus auf den angezeigten Inhalt; eine Schaltfläche, die während der Ausführung abgeblendet wird („Korrigieren“, „Weiter“ an der Administratoraufforderung), behält den Tastaturfokus; „Stopp“ und „Zulassen“ im Eigenschaftenfenster belassen ihn im Fenster; „Zurück“ zum ersten Schritt des Einrichtungsleitfadens setzt ihn auf den Leitfaden. Wird er dennoch anderweitig entfernt, wechselt er zum nächstgelegenen verbleibenden Element. Bei eingeklappter Seitenleiste erreicht Tab auf Start und im Papierkorb auch das Suchfeld der Seite (#795)
- Die Schaltflächen am unteren Rand des Kontextmenüs („Ausschneiden“, „Kopieren“, „Umbenennen“, „Löschen“) können mit den Pfeiltasten erreicht und von Bildschirmlesern gelesen werden: Down führt vom letzten Eintrag zu ihnen, Left und Right wechseln zwischen ihnen und Enter betätigt eine davon. Up führt vom ersten Eintrag weiterhin zu „Weitere Optionen“ (#795)
- Ein Rechtsklick außerhalb eines geöffneten Menüs, auch direkt neben seinem Rand, schließt es jetzt und öffnet das Menü für das Objekt unter dem Zeiger, wie im Datei-Explorer (#600)
- Wenn das Einlesen eines Rechtsklickmenüs länger als 5 Sekunden dauert, gibt das Protokoll jetzt an, bei welchem Schritt es hängt und welche Erweiterungen beteiligt sind. Eine Elementart, deren Menü aufgegeben wurde, wird nicht mehr im Voraus eingelesen, sodass eine nicht mehr reagierende Erweiterung nicht auch das nächste Menü aufhält (#726)
- Die Menüs von Start, der Seitenleiste und den Registerkarten bleiben beim alleinigen Drücken von Ctrl, Shift oder Alt geöffnet, wie das Menü der Dateiliste, sodass sie durch Drücken von Ctrl zum Stummschalten eines Bildschirmlesers nicht mehr geschlossen werden (#795)
- F6 durchläuft auf Start und im Papierkorb nur die sichtbaren Elemente der Seite, anstatt den Tastaturfokus in der ausgeblendeten Ordneransicht zu belassen, und Bildschirmleser lesen den Ordner, der mit den Pfeiltasten in den Vorschlägen der Pfadleiste markiert ist (#795)
- Im Eigenschaftenfenster bleibt der Tastaturfokus auf der SHA-256-Zeile, während sich „Berechnen“ in „Abbrechen“ und dann in „Kopieren“ ändert, und Tab funktioniert weiterhin, nachdem eine Schaltfläche wie „Zulassen“ verschwindet (#795)
- Bei eingeklappter Seitenleiste zeigen Favoriten das benutzerdefinierte Symbol ihres Ordners an, wie in der vollständigen Seitenleiste (#808)
- Im Papierkorb öffnen die Menütaste, Shift+Menu und Shift+F10 das Menü des Elements mit Tastaturfokus, und die Pfeiltasten, Enter und Esc funktionieren in diesem Menü, das Bildschirmleser jetzt lesen (#795)
- Ein Rechtsklick an einer beliebigen Stelle in einem Textfeld (Suche, Umbenennen, Adressleiste) behält den markierten Text bei, sodass „Ausschneiden“ und „Kopieren“ im Menü auf ihn angewendet werden, wie im Datei-Explorer (#693)
- Beim Ziehen von Dateien mit der rechten Maustaste innerhalb von Arke oder hinaus zum Datei-Explorer erscheint beim Loslassen das Menü mit den Optionen „Kopieren“, „Verschieben“ und „Verknüpfung erstellen“, auch im Ausgangsordner und in einem Ordner einer anderen Registerkarte (#667)
- Ausgewählter arabischer oder hebräischer Text wird jetzt im Suchfeld, im Feld zum Umbenennen und in der Adressleiste vollständig markiert, auch bei „Alles auswählen“ (#692)
- Wenn als Suchbereich „Mit Unterordnern“ oder „Dieser PC“ eingestellt ist, zeigt die Liste bei leerem Suchfeld keine leeren Suchergebnisse mehr an: Sie behält die Dateien des Ordners bei, bis du etwas eingibst, wie im Datei-Explorer, sodass Tab vom Suchfeld aus weiterhin zu den Dateien wechselt (#795)
- Tab wechselt aus dem Suchfeld direkt zur Dateiliste, wie im Datei-Explorer, statt bei den Suchoptionen darunter stehen zu bleiben. Diese lassen sich mit Alt+Down oder Enter im leeren Suchfeld öffnen (#795)
- Shift+Menütaste öffnet das Kontextmenü mit den zusätzlichen Befehlen, die Windows nur mit Shift anzeigt, wie bei Shift+Rechtsklick (#795)
- Shift+F10 und die Menütaste öffnen für die Seitenleistenzeile mit dem Tastaturfokus dasselbe Menü wie ein Rechtsklick (#795)
- Die Andocklayouts von Windows 11 werden beim Zeigen auf die Schaltfläche „Maximieren“ angezeigt; ein Doppelklick auf die Titelleiste maximiert das Fenster oder stellt es jetzt gleich beim ersten Versuch wieder her, auch wenn der Zeiger gerade erst dorthin bewegt wurde
- In einer geteilten Registerkarte wird in der Spaltenansicht neben der eigenen Vorschauspalte einer Seite kein leerer Vorschaubereich mehr angezeigt (#806)
- Beim Aufheben der Teilung bleibt die Seite, auf der du dich befindest, erhalten, und die andere wird geschlossen, statt sie in eine neue Registerkarte umzuwandeln; so häufen sich durch Teilen und Aufheben der Teilung keine Registerkarten mehr an. Ctrl+Shift+T stellt die geschlossene Seite als Registerkarte wieder her. (#796)
- Quick Look spielt Breitbildvideos in hoher Auflösung (z. B. einen Film mit 3840x1608) fensterfüllend ab, statt sie klein in der Mitte mit Schwarz ringsum anzuzeigen
- Ziehen an einer Fensterkante ändert jetzt immer die Fenstergröße; ein Druck auf die Kante wird nicht mehr an das Element unter dem Zeiger weitergegeben (#658)
- In einem WSL-Ordner werden Löschen (auch mit Shift+Delete), Verschieben, Umbenennen oder Erstellen von Elementen in Arke jetzt sofort in der Liste sichtbar, statt erst nach einer manuellen Aktualisierung. (#804)

## 0.11.1 (2026-12-03)

### Fehlerbehebungen

- Bei aktiviertem „Ordner in Arke öffnen“ öffnet Arke einen in Win+R eingegebenen Server ohne weiteren Pfad wie `\\192.168.1.5` und listet seine Freigaben auf, statt den Datei-Explorer zu öffnen (#676)
- In der Symbolansicht werden die Kontrollkästchen der Elemente über den Miniaturbildern gezeichnet, statt von diesen verdeckt zu werden (#746)
- In der Spaltenansicht können Elemente der übergeordneten Spalte wie alle anderen gezogen werden; nähert sich ein Ziehvorgang dem oberen oder unteren Rand der Spalte, wird ein Bildlauf durchgeführt (#525)
- Bestätigungsdialoge funktionieren jetzt wie im Datei-Explorer über die Tastatur: Beim Öffnen liegt der Fokus auf der Bestätigungsschaltfläche, Left, Right und Tab bewegen ihn mit sichtbarem Fokusrechteck zwischen den Schaltflächen, und Space oder Enter betätigen die Schaltfläche mit dem Tastaturfokus, sodass das Wechseln zu „Abbrechen“ und Drücken von Space nichts mehr löscht (#564)
- Beim Ziehen von Dateien ohne gedrückte Taste werden sie auf demselben Laufwerk verschoben und auf ein anderes kopiert, wie im Datei-Explorer; über eine Einstellung lässt sich das Verhalten auf „Immer kopieren“ umstellen
- Die Balken der Laufwerkauslastung auf der Startseite und in der Seitenleiste verwenden wieder die Akzentfarbe, sodass eine neue Akzentfarbe sofort auf der Startseite sichtbar wird; ein fast volles Laufwerk wird weiterhin rot angezeigt (#716)
- Das Menü nach einem Ziehen mit der rechten Maustaste zeigt die Einträge, die andere Programme für den Zielordner hinzufügen, z. B. „Hier entpacken“ von 7-Zip (#719)
- Auf ein Programm (.exe, .bat oder .cmd oder eine Verknüpfung) abgelegte Dateien werden wie im Datei-Explorer mit diesem geöffnet (#458)
- Beim Fortsetzen als Administrator wird bei denselben bereits vergebenen Namen nicht erneut nachgefragt: Die zuvor getroffene Auswahl, z. B. „Ersetzen“, bleibt erhalten, solange die Dateien unverändert sind (#586)
- Wegen fehlender Berechtigung verweigerte Elemente (z. B. in Program Files) werden jetzt auf der Karte des jeweiligen Vorgangs abgefragt: „Fortsetzen“ fordert Administratorrechte an und schließt sie ab, „Überspringen“ belässt sie unverändert. Beim Umbenennen oder bei einem neuen Ordner wird stattdessen in einem Dialog nachgefragt. Ein Nein bei der Systemaufforderung ändert nichts, und Arke fragt erneut nach (#586)
- Aus einem anderen Programm in „Favoriten“ gezogene Ordner werden beim Ablegen überprüft, sodass ein temporärer Ordner, z. B. ein aus 7-Zip gezogener, nicht mehr angeheftet wird
- Ein Favorit, der aus der Seitenleiste gezogen und auf einem Ordner abgelegt wird, bleibt in „Favoriten“, statt entfernt zu werden
- Beim Wechseln über „Zurück“ oder „Nach oben“ bleibt der Ordner, aus dem du kommst, ausgewählt und im sichtbaren Bereich, wenn Ordnergrößen aktiviert sind und die Liste nach Größe sortiert ist (#161)
- Ein Ordner, der auf einer Verknüpfung zu einem gleichnamigen Ordner (einer Junction oder einem Symlink) eingefügt wird, wird mit diesem zusammengeführt; nur für darin enthaltene gleichnamige Dateien wird nachgefragt, statt nur „Beide beibehalten“ oder „Überspringen“ anzubieten (#713)
- Eine Registerkarte folgt jetzt ihrem Ordner, wenn dieser oder ein übergeordneter Ordner in den Eigenschaften oder im Datei-Explorer umbenannt wird, statt mit „Pfad nicht gefunden“ auf dem alten Pfad zu bleiben (#690)
- Eine Datei auf einer Freigabe, deren Pfad länger als 260 Zeichen ist, wird als sie selbst geöffnet, und „Öffnen mit“ zeigt wie im Datei-Explorer ihre tatsächliche Erweiterung an (#712)
- Bei Monitoren mit unterschiedlicher Skalierung öffnet sich das Fenster „Eigenschaften“ auf dem Monitor des Fensters, aus dem es geöffnet wurde, in seiner üblichen Größe; ein auf einem anderen Monitor wiederhergestelltes Fenster behält seine gespeicherte Größe (#466)
- „Weitere Optionen“ öffnet sich schneller und schlägt nicht mehr fehl, wenn du während des Ladens erneut rechtsklickst: Ein neues Menü wartet nicht hinter einem bereits geschlossenen, der Menüprozess im Standby wird mit den Arten von Elementen vorgewärmt, die du mit einem Rechtsklick auswählst, und Untermenüs, die länger zum Füllen brauchen, wie „Öffnen mit“, werden direkt nach den übrigen Inhalten gefüllt, statt deren Aufbau aufzuhalten (#726)
- Netzwerkverknüpfungen aus dem Datei-Explorer erscheinen in der Seitenleiste, und eine Ordnerverknüpfung öffnet direkt ihr Ziel, statt eines Ordners, der target.lnk enthält (#744)
- Word-, Excel- und PowerPoint-Dokumente zeigen in den Symbolansichten wie im Datei-Explorer ein Miniaturbild an, wenn Windows eines dafür hat (das im Dokument enthaltene Bild oder eines, das von der installierten Office-Suite erstellt wurde)
- Beim Öffnen mehrerer ausgewählter Dateien (über „Öffnen“ im Menü oder Enter) werden sie wie im Datei-Explorer auf einmal an ihr Programm übergeben, sodass drei Videos als eine Wiedergabeliste in einem Player-Fenster statt in drei Fenstern geöffnet werden (#747)
- Wird ein Ordner oder eine Datei direkt nach dem Umbenennen geöffnet, z. B. mit Enter direkt nach dem Benennen eines neuen Ordners, geschieht dies unter dem neuen Namen, statt manchmal mit „Pfad nicht gefunden“ zu scheitern
- Das Fenster „Eigenschaften“ passt sich der Skalierung der Benutzeroberfläche an
- „Geschlossene Registerkarte wieder öffnen“ ist immer im Menü einer Registerkarte vorhanden, ausgegraut, wenn keine Registerkarte geschlossen wurde, und auch im Fenstermenü für den leeren Bereich der Titelleiste enthalten (#668)
- Beim Ziehen von Dateien mit der rechten Maustaste aus einem anderen Programm, z. B. dem Datei-Explorer, in Arke erscheint beim Loslassen das Menü, um Kopieren, Verschieben oder „Verknüpfung erstellen“ auszuwählen (#667)
- Die Taste „Diesen PC durchsuchen“ setzt den Cursor ohne geöffnetes Fenster auch dann in das Suchfeld, wenn neue Fenster mit der Startseite geöffnet werden, statt die Startseite über der Suche zu öffnen (#708)
- Beim Wechsel zwischen Versionen, z. B. der finalen Version und einem Release Candidate, werden deine Einstellungen nicht mehr zurückgesetzt, und dieser Version unbekannte Einstellungen bleiben erhalten
- Symbole von Programm-, Verknüpfungs- und Symboldateien sind in der Symbolansicht scharf, auch bei skalierter Anzeige (#748)
- Die Suche nach Tastenkombinationen findet einen Befehl über jede seiner Tastenkombinationen, z. B. „Nächste Registerkarte“ über Ctrl+PageDown, nicht nur über die erste
- „In Ordner anzeigen“ aus einem anderen Programm holt jetzt ein minimiertes Arke-Fenster in den Vordergrund, wenn der Ordner bereits geöffnet ist (#669)
- Start oben in der Seitenleiste und Einstellungen unten sind jetzt mit den Abschnittsüberschriften und Registerkarten bündig, statt 4 Pixel weiter links zu stehen (#686)
- Videoaufnahmen mit der Endung `.ts` (MPEG-Transportströme) werden jetzt wie Videos behandelt: Ein Einzelbild dient als Miniaturansicht und wird im Vorschaubereich und in den Eigenschaften angezeigt; sie werden außerdem in Quick Look abgespielt. TypeScript-Dateien mit derselben Endung werden weiterhin als Code angezeigt
- Die Einstellung für automatische Updates gibt jetzt an, dass Arke etwa einmal pro Stunde nach Updates sucht, was es auch tatsächlich tut, und nicht einmal pro Tag
- Bildschirmleseprogramme lesen den Updatestatus unter Einstellungen › Info, etwa „Arke ist auf dem neuesten Stand“: zusammen mit dem Namen der Karte „Updates“ und bei jeder Änderung; Tab setzt den Fokus jetzt darauf (#322)
- Das Löschen eines gespeicherten Arbeitsbereichs kann über die eingeblendete Benachrichtigung rückgängig gemacht werden
- Arke führt wsl.exe nicht mehr aus, um WSL-Distributionen in der Seitenleiste aufzuführen, sondern liest sie aus der Registrierung; der Aufruf war von einigen Antivirenprogrammen beanstandet worden und konnte Sekunden dauern (#734)

## 0.11.0 (2026-12-01)

### Neue Funktionen

- Acrylic ist ein neues Hintergrundmaterial unter Windows 11: Die Seitenleiste und die obere Leiste zeigen den Desktop und die dahinterliegenden Fenster weichgezeichnet. Auswahl unter Einstellungen › Darstellung › Hintergrundmaterial
- Musikdateien zeigen das enthaltene Cover als Miniaturansicht und in der Vorschau; Titel ohne Cover behalten ihr Symbol (#449)
- Beim Aufzeichnen einer Tastenkombination in den Einstellungen löscht die Rücktaste sie jetzt, sodass ein Befehl ohne zugewiesene Taste bleiben kann; Zurücksetzen stellt den Standard wieder her (#604)
- Beim Kopieren oder Verschieben auf bereits vergebene Namen fragt jetzt der eigene Dialog von Arke statt des Windows-Dialogs nach: Jeder Eintrag wird mit beiden Größen und Datumsangaben aufgeführt (die neuere markiert), jeweils mit eigenen Optionen „Beide beibehalten“, „Ersetzen“ oder „Überspringen“ sowie Schaltflächen für alle. Ordner mit demselben Namen werden zusammengeführt und auch bei den darin enthaltenen Dateien wird nachgefragt; Elemente, die inzwischen auftauchen, werden nie ersetzt
- Wenn Kopieren, Verschieben, Löschen, Umbenennen oder das Erstellen eines Ordners Administratorrechte erfordert (z. B. in Program Files oder im Stammverzeichnis von C:), bieten die Benachrichtigung und das Vorgangscenter „Als Administrator fortfahren“ an: Windows fordert die Berechtigung an und Arke erledigt den Rest mit eigener Fortschrittsanzeige und eigener Abbrechen-Schaltfläche, wobei zuerst nach bereits vergebenen Namen gefragt wird (#586, #575)
- Ctrl+Mittelklick öffnet einen Ordner in einer neuen Registerkarte und wechselt zu ihr (#591)
- Ordner, die im Datei-Explorer (über ihre desktop.ini) ein benutzerdefiniertes Symbol erhalten haben, zeigen es auch in Arke in jeder Größe gestochen scharf an: Bei großen Symbolen füllt ein 256 px großes Symbol die Kachel wie ein Cover. Die Favoriten-Kacheln in der Seitenleiste zeigen es ebenfalls (#274)
- Einstellungen › Suche legt fest, wo Ctrl+F sucht: in diesem Ordner, seinen Unterordnern oder auf diesem PC (#513)
- Dateien aus Photoshop (PSD, PSB) und Illustrator (AI) zeigen die in ihnen gespeicherte Miniaturansicht in der Symbolansicht und in der Vorschau an, ohne dass ein Miniaturansichten-Add-on installiert ist; eine Datei, die ohne Miniaturansicht gespeichert wurde, behält ihr Symbol (#365)
- Die Eigenschaften eines ganzen Laufwerks ermitteln dessen Belegung sofort aus dem Suchindex, wenn der Suchdienst das Laufwerk für „Diesen PC durchsuchen“ erfasst: Die Build-Ordner, die der Index überspringt, werden bei seinem Aufbau mitgezählt, sodass sie nicht mehr durchlaufen werden; ein seitdem geänderter wird nur einmal durchlaufen
- Eine Taste holt Arke aus jedem Programm in den Vordergrund und setzt den Cursor in „Diesen PC durchsuchen“: Festlegung unter Einstellungen › Tastenkombinationen, standardmäßig ist keine festgelegt (#293)
- Die Vorschau führt wie die Details im Datei-Explorer Auflösung, Länge und Bitrate eines Videos sowie Länge und Bitrate einer Musikdatei auf; Quick Look zeigt Auflösung und Länge neben der Größe (#574)
- Die Schaltflächen neben der Pfadleiste richten sich jetzt nur noch nach der Fensterbreite, nicht nach der Ordnertiefe: Die Pfadleiste behält ihren Anteil an der Zeile, und ein zu langer Pfad wird zu „…“ eingekürzt (Klick auf das leere Ende der Leiste zeigt ihn vollständig an) (#528)
- Chinesische Namen können über ihr Pinyin gefunden werden, vollständig oder über die Anfangsbuchstaben: Die Eingabe von baogao oder bg findet 报告.docx und 報告.docx, in vereinfachter und traditioneller Schrift, beim Filtern eines Ordners, beim Durchsuchen von Unterordnern und beim Durchsuchen dieses PC (#217)
- Portabler Modus: Eine Datei namens `portable` oder einen `data`-Ordner neben arke.exe ablegen, und Arke speichert seine Einstellungen, den Index, das Protokoll und die Miniaturansichten dort und schreibt sonst nichts unter Windows (#345)
- Der Papierkorb hat ein Suchfeld in der Titelleiste: Ctrl+F filtert den Papierkorb nach Namen oder nach dem Ordner, aus dem ein Element gelöscht wurde (#559)
- Texte auf Arabisch, Hebräisch, Persisch und in anderen Rechts-nach-links-Schriften werden in Dateinamen, der Pfadleiste, Vorschauen und überall sonst in der richtigen Reihenfolge statt in umgekehrter angezeigt; lange Namen werden in der Symbolansicht in Leserichtung auf zwei Zeilen umbrochen, und ein gekürzter Name endet mit den Auslassungspunkten links, wo das Lesen endet (#277)
- Das Ziehen am Suchfeld bewegt das Fenster wie beim Rest der Titelleiste
- Das Suchfeld zeigt die gesetzten Filter (Typ, Größe, Datum) jetzt als Token vor dem eingegebenen Text an, mit dem Suchbereich rechts davon, sodass der blaue Chip in der Symbolleiste des Ordners entfällt; die Rücktaste am Anfang des Felds entfernt das letzte Token, und ein schmales Feld zeigt sie als Anzahl an
- Die Elementanzahl und die Auswahl (Anzahl und Größe) werden jetzt in einer dünnen Statusleiste unter der Liste angezeigt, wodurch in der Zeile darüber mehr Platz für den Pfad bleibt; Einstellungen › Dateien und Ordner kann sie ausblenden (#528)
- Bei aktiviertem „Diesen PC durchsuchen“ stammen die Ergebnisse beim Durchsuchen der Unterordner eines Ordners auf einem lokalen Laufwerk einschließlich der Dateiinhalte aus dessen Index, statt dass jeder Ordner durchlaufen wird, sodass ein großer Ordner viel schneller durchsucht wird und nur online verfügbare Cloud-Dateien weiterhin nie heruntergeladen werden; vom Index übersprungene Ordner werden weiterhin durchsucht, und Ergebnisse von „Diesen PC durchsuchen“ zeigen dieselben Attribute wie die Ordnerauflistung (#563)
- Quick Look spielt Videos ab: Die Wiedergabe startet mit Ton, mit Wiedergabe und Pause (K), Spulen (← und → um 5 Sekunden oder über den Balken), Lautstärke und Vollbild (F oder Doppelklick; Esc beendet ihn). Die Steuerelemente liegen über dem Bild und werden während der Wiedergabe ausgeblendet. Videos werden auf der Grafikkarte in einem separaten Prozess decodiert, sodass ein abstürzender oder hängender Codec Arke nie zum Absturz bringt; ein Video, das dort nicht abgespielt werden kann, zeigt wie bisher sein erstes Einzelbild und „Öffnen“ (#37)
- Miniaturansichten von Videos tragen in der Symbolansicht eine kleine Wiedergabemarkierung, sodass Videos leicht von Fotos zu unterscheiden sind (#481)

### Fehlerbehebungen

- Bildschirmleseprogramme: Die Laufwerke, Ordner und zuletzt verwendeten Elemente von Start werden jetzt als Schaltflächen statt als Links angekündigt (#322) Dropdowns ändern ihren Wert mit Up, Down, Home und End im geschlossenen Zustand wie ein Windows-Kombinationsfeld; Alt+Down oder F4 öffnet die Liste (#322) Tab erreicht den Suchbereich und die Schaltflächen der Bereichszeile mit je einem Stopp; die Pfeiltasten bewegen den Fokus darin (#322)
- Werden Dateien bei aktiviertem schnellen Drag-and-Drop aus Bandizip gezogen, werden sie wie im Datei-Explorer in den Ordner extrahiert, auf dem sie abgelegt werden (#553)
- Beim Öffnen eines Laufwerks mit einem leeren Rohling wird jetzt gemeldet, dass der Datenträger leer ist, und angeboten, ihn mit dem Datei-Explorer zu brennen, statt viele Sekunden zu warten, um nichts aufzuführen (#470)
- Das Durchsuchen dieses PC nach einem einzelnen Buchstaben ist wieder schneller: Eine Abfrage, die zu fast jedem Namen passt, nimmt nicht mehr zuerst den Umweg über die eindeutigen Namen
- Cloud-Ordner, deren Synchronisierungsprogramm nur online verfügbare Dateien erst hinzufügt, sobald ein Fenster den Ordner anzeigt, werden beim Öffnen zuverlässiger gefüllt, und F5 fragt darin das Synchronisierungsprogramm erneut nach seinen Dateien (#319)
- Die Schaltfläche „Vorschau“ schaltet jetzt auch die Vorschauspalte der Spaltenansicht ein und aus; im ausgeschalteten Zustand bleiben nur die Spalten für den übergeordneten und den aktuellen Ordner (#649)
- Im Dialog zum endgültigen Löschen bestätigt Y und N bricht ab, wie im Datei-Explorer (#603)
- Einstellungen › Kontextmenü benennt jeden Eintrag in jeder Sprache so wie das Menü selbst (#655)
- Das Kopieren oder Verschieben auf ein Laufwerk, das einige Dateieigenschaften nicht beibehalten kann (ein exFAT-USB-Laufwerk), schlägt nicht mehr fehl: Arke fragt wie der Datei-Explorer, ob diese Elemente ohne diese Eigenschaften kopiert oder übersprungen werden sollen (#613)
- Ctrl+D verschiebt die ausgewählten Elemente wie im Datei-Explorer in den Papierkorb
- Wenn das Löschen vieler Elemente fehlschlägt, nennt die Meldung jetzt die Zahl der Fehlschläge, den häufigsten Grund und die bekannten Namen statt einer langen Folge von Hash-Dateinamen (#575)
- Die Bestätigungsschaltfläche des Dialogfelds sieht gedrückt aus, solange die Leertaste darauf gedrückt gehalten wird (#564)
- Ein CD- oder DVD-Laufwerk oder ein eingebundenes Datenträgerabbild bietet im Menü nicht mehr „Formatieren“ und „Datenträgerbereinigung“ an, wie im Datei-Explorer
- Dateien, die über der Pfadleiste, der Schaltfläche „Zurück“ oder einem Ordner in der Seitenleiste gehalten werden, bis sich dieser öffnet, können jetzt auf einer leeren Fläche des geöffneten Ordners abgelegt werden; zuvor blieb das Ablegen wirkungslos (#596)
- Bei einem CD-, DVD- oder virtuellen optischen Laufwerk wirft „Auswerfen“ jetzt wie im Datei-Explorer den Datenträger bzw. das Abbild aus, statt mit „wird verwendet“ zu scheitern (#637, #643)
- Vom Desktop oder aus einem anderen Programm hereingezogene Dateien richten sich jetzt wie im Datei-Explorer nach den gedrückten Tasten: Shift verschiebt, Ctrl kopiert, Ctrl+Shift erstellt Verknüpfungen, und der Cursor zeigt die jeweilige Aktion an (#609, #639)
- Wenn ein Vorgang bei vielen Elementen fehlschlägt, können die Fehlermeldung und das Vorgangscenter die vollständige Liste der fehlgeschlagenen Elemente mit dem jeweiligen Grund anzeigen (#575)
- Der schnelle Papierkorb bleibt nicht mehr bis zum Neustart von Arke deaktiviert, wenn der erste Löschvorgang in einen leeren Papierkorb erfolgt: Dieser läuft über Windows, der nächste ist wieder schnell
- Die Überschrift „Favoriten“ in der Seitenleiste befindet sich jetzt über den Favoriten-Kacheln, sodass diese nicht mehr wie ein Teil von „Start“ wirken; außerdem werden die Kacheln beim Einklappen von „Favoriten“ mit ausgeblendet (#648)
- Das Öffnen eines Ordners mit normalen Schrägstrichen, z. B. `arke /e/notes` aus Git Bash, öffnet diesen Ordner jetzt in Arke statt am Standardspeicherort des Datei-Explorers (#550)
- Die Ablage kann wie die anderen Abschnitte aus der Seitenleiste ausgeblendet werden: Rechtsklick auf ihre Zeile › Ausblenden; ein Rechtsklick auf eine leere Stelle der Seitenleiste blendet sie wieder ein. Die enthaltenen Elemente bleiben erhalten
- Start zeigt den Block „Netzwerkorte“ nicht mehr an, wenn der Abschnitt „Netzwerk“ in der Seitenleiste ausgeblendet ist (#584)
- Start hat jetzt ebenfalls die Pfadleiste: Ctrl+L drücken oder darauf klicken, einen Pfad eingeben oder einfügen und mit Enter in derselben Registerkarte dorthin wechseln; Esc führt zurück zu Start (#479)
- Ein Klick auf „Start“ in der Seitenleiste schließt bei angezeigter Start-Registerkarte diese nicht mehr, sodass „+“ weiterhin Registerkarten am Ende hinzufügt (#581)
- Start hat jetzt ebenfalls ein Suchfeld: Ctrl+F durchsucht dort in derselben Registerkarte den Bereich „Dieser PC“, statt zum Ordner unter „Start“ zu springen (#559)
- Die Belegungsbalken der Laufwerke unter „Start“ sind wie in der Seitenleiste grau und werden nur rot, wenn ein Laufwerk fast voll ist
- Bei Sprachen mit langen Bezeichnungen wie Spanisch überlappen die Bezeichnungen des Informationsbereichs ihre Werte nicht mehr (#597)
- Die Kategorie für Favoriten in der Sprungliste der Taskleiste heißt jetzt „Favoriten“ und hat damit nicht mehr denselben Namen wie die eigene Windows-Kategorie „Angeheftet“ (#551)
- Das Einfügen Tausender Dateien mit vielen bereits vergebenen Namen fragt nur einmal nach und läuft bis zum Ende durch; eine Rückfrage eines Kopiervorgangs in einer Registerkarte im Hintergrund bringt diese in den Vordergrund, statt ungesehen zu warten (#642)
- Weitere Fenster nach dem ersten öffnen sich jetzt zentriert in der gespeicherten Fenstergröße statt in der Standardgröße (#583)
- Unter Einstellungen › Info › Lizenzen wird jetzt auch Material von Drittanbietern aufgeführt, das kein Code ist, etwa die Unicode-CLDR-Daten, die die Pinyin-Suche ausliest
- Lange Pfade: Namen mit bis zu 255 Zeichen können eingegeben oder eingefügt werden (längere Einfügungen werden wie im Datei-Explorer passend gekürzt), und Elemente mit Pfaden über 260 Zeichen können auf einem Laufwerk oder einer Netzwerkfreigabe mit ihren echten Namen und Erweiterungen umbenannt, durch „Rückgängig“ wiederhergestellt, kopiert und geöffnet werden; ein Ordner in dieser Tiefe aktualisiert sich bei Änderungen an seinem Inhalt automatisch (#645)
- Ein Rechtsklick am Rand eines geöffneten Menüs schließt dieses nicht mehr (#600)
- Ein Kontextmenü, das geöffnet wird, während sich der Zeiger über „Weitere Optionen“ befindet, öffnet das zugehörige Untermenü nicht mehr von selbst; dies geschieht erst, wenn der Zeiger bewegt wird (#601)
- Ein Mittelklick auf „Einstellungen“, „Papierkorb“ oder „Start“ öffnet die Seite in einer neuen Registerkarte hinter der aktuellen (#599)
- Beim Öffnen einer neuen Registerkarte blitzen nicht mehr kurz eine leere Seitenleiste und eine leere Startseite auf (#588)
- Neue Registerkarten verhalten sich wie in einem Browser: Eine neue Registerkarte, Ctrl+T und Registerkarten aus der Seitenleiste landen am Ende; Ordner, die aus dem Inhalt einer Registerkarte in neuen Registerkarten geöffnet werden, werden direkt dahinter in der Reihenfolge ihres Öffnens angeordnet (#656)
- Die Ziehkarte bleibt nicht mehr auf dem Bildschirm, wenn ein Ordner dort abgelegt wird, wo nichts geschieht, etwa auf sich selbst (#578)
- Ein OneDrive-Ordner zeigt jetzt die Synchronisierungspfeile an, solange eine darin enthaltene Datei noch hochgeladen wird, statt eines grünen Häkchens (#619)
- Laufwerkskarten zeigen den freien Speicherplatz und den Belegungsbalken eines Datenträgers in einem optischen Laufwerk an, und ein leeres Laufwerk wird weiterhin sofort aufgelistet (#647)
- „In Terminal öffnen“ und „Registerkarte duplizieren“ sind jetzt in der Befehlspalette enthalten, sodass ihnen unter Einstellungen › Tastenkombinationen ein Tastenkürzel zugewiesen werden kann (#632)
- Eine lange Ordnerliste unter einem Pfeil der Pfadleiste hat jetzt eine Bildlaufleiste (#558)
- Die Pfadleiste wird jetzt immer als Feld dargestellt, wie das Suchfeld, damit sie sich von den benachbarten Schaltflächen abhebt (#646)
- Ctrl+W schließt wie Esc das Eigenschaftenfenster (#566)
- Das während einer Umbenennung geöffnete Dialogfeld zum endgültigen Löschen nimmt Leertaste und Enter selbst entgegen, statt dass die Leertaste Quick Look öffnet (#565)
- Im Dialogfeld zum endgültigen Löschen wird jetzt beim Loslassen der Leertaste bestätigt, wie bei einer Schaltfläche in Windows (#564)
- Ein großer Papierkorb bleibt nicht mehr bei „Wird geladen“ hängen: Die ersten Elemente werden sofort angezeigt, die übrigen folgen, sobald sie eingelesen werden (#660)
- Das Aktualisieren (F5 oder die Schaltfläche „Aktualisieren“) zeigt jetzt an, dass es stattgefunden hat: Die Liste blendet sich nach dem erneuten Einlesen des Ordners wieder ein, wie das kurze Aufblitzen im Datei-Explorer; bei deaktivierten Animationen leuchtet stattdessen kurz die Schaltfläche „Aktualisieren“ auf (#612)
- Ctrl+Shift+T stellt eine geschlossene Registerkarte „Start“, „Einstellungen“ oder „Papierkorb“ als entsprechende Seite wieder her, und ein Mittelklick auf „Start“ öffnet diese wie bei „Einstellungen“ in einer neuen Registerkarte (#599, #657, #660)
- Wenn Arke nach dem Schließen des letzten Fensters im Infobereich weiterläuft, gibt es den Grafikspeicher und die inaktiven Miniaturansichten-Threads frei, die das Fenster hinterlassen hat, und verbraucht so weniger Arbeitsspeicher, solange kein Fenster geöffnet ist (#658)
- Beim Wiederherstellen der letzten Registerkarten erscheinen die Registerkarten „Einstellungen“ und „Papierkorb“ wieder an ihrem Platz (#598)
- In den Suchergebnissen lässt sich die Spalte „Ort“ durch Ziehen an ihrem Rand in der Größe ändern, bei langen Ortsangaben bleiben Anfang und Ende des Pfads sichtbar, und eine schmale Spalte „Änderungsdatum“ schneidet das Datum ab, statt in die nächste Spalte hineinzuragen (#624, #625, #626)
- Werden Suchergebnisse in einer Registerkarte angezeigt, zeigen die Registerkarte, der Fenstertitel und die Adressleiste jetzt „Suchergebnisse in …“ an, statt weiterhin den Ordner zu nennen (#562)
- In der Zwei-Bereiche-Ansicht kann der Teiler jetzt auch an seiner rechten Seite gezogen werden, statt im rechten Bereich ein Auswahlrechteck aufzuziehen (#567)
- In der geteilten Ansicht wird die Spalte „Typ“ jetzt in ausreichend breiten Bereichen angezeigt, statt immer weggelassen zu werden
- Über das Startmenü geöffnete Ordner (Dokumente, Downloads und dergleichen) bringen Arke jetzt in den Vordergrund, statt nur seine Taskleistenschaltfläche aufblinken zu lassen (#573)
- Registerkarten der oberen Leiste zeigen beim Daraufzeigen den vollständigen Ordnerpfad an, wie Registerkarten in der Seitenleiste (#577)
- Wird Arke über eines seiner Fenster an die Taskleiste angeheftet, öffnet ein Klick darauf ein Fenster; blieb Arke im Hintergrund aktiv, startete die angeheftete Verknüpfung es im Hintergrund, und es erschien nichts. Zuvor erstellte Anheftungen, auch eine solche, werden einmalig aktualisiert und bleiben mit den Fenstern von Arke in derselben Taskleistenschaltfläche gruppiert (#589)
- Bereits angezeigte Miniaturansichten erscheinen schneller wieder: Der Datenträgercache speichert sie in wenigen großen Dateien statt in Zehntausenden kleiner Dateien, die das Antivirenprogramm nicht mehr einzeln prüft. Der alte Cacheordner wird einmalig gelöscht, sodass die Miniaturansichten beim Öffnen der Ordner neu erstellt werden
- Auf einem Touchscreen scrollt das Ziehen mit einem Finger jetzt die Dateiliste, die nach einer Wischbewegung mit Schwung weitergleitet, statt ein Auswahlrechteck aufzuziehen; zum Verschieben von Dateien vor dem Ziehen gedrückt halten, wie im Datei-Explorer (#378)
- Beim Tippen in der Dateiliste springt die Auswahl jetzt auch anhand von Pinyin zu chinesischen Namen: `wd` oder `wendang` wählt 文档 aus (#659)
- Schaltflächen, Tastenkappen und Textfelder sehen überall gleich aus und verhalten sich gleich: einheitliche Schaltflächenstile mit gedrücktem Zustand und Tastaturfokusring, Tasten als Tastenkappen in den Anzeigeoptionen, der Palette und Quick Look sowie ein einheitliches Erscheinungsbild der Textfelder
- Aufgeräumtere Bedienelemente: „Hierher kopieren“, „Hierher verschieben“ und „Leeren“ der Ablage sind jetzt echte Schaltflächen mit Symbolen, Tastenkombinationen werden als schlichte Tastenkappen angezeigt, die Einträge des Kontextmenüs lassen sich so flüssig neu anordnen wie die Favoriten, das Feld für den Downloadpfad zeigt seinen vollständigen Hinweis an, und ausgewählte Segmente sitzen abgerundet in ihrer Schiene
- Flüssigere, gleichmäßigere Seitenleiste: Registerkarten und Favoritenkarten auf Start lassen sich wie die Favoritenkacheln ziehen (das gezogene Element hinterlässt eine leere Stelle und gleitet beim Loslassen an seinen neuen Platz), die Hervorhebung des aktuellen Ordners und der aktiven Registerkarte wechselt zum neuen Element, statt zu springen, die Start-Zeile ist an den Registerkarten und der danebenliegenden Pfadleiste ausgerichtet, und die Hintergrundtönung kann Seitenleiste und obere Leiste weiß oder dunkel wie die Dateiliste einfärben (#576, #574)
- Ohne den Suchdienst findet „Diesen PC durchsuchen“ nach einem Neustart von Arke auch Dateien, die während der Ausführung von Arke hinzugefügt wurden, statt erst nach einer Neuerstellung des Index
- Win+E bringt ein minimiertes Arke jetzt zuverlässig in den Vordergrund, statt es manchmal hinter dem anderen Programm zu belassen (#573)
- Auf einem zweiten Monitor mit anderer Anzeigeskalierung geöffnete Fenster wie „Eigenschaften“ behalten die ihnen zugewiesene Größe, statt doppelt skaliert zu werden (#466)
- Dateien in WSL können auf ein Windows-Laufwerk kopiert werden, auch wenn ihre Namen mit einem Punkt oder Leerzeichen enden; Linux-Links und andere Spezialdateien, die Windows nicht lesen kann, werden als fehlgeschlagen aufgeführt, statt den Kopiervorgang aufzuhalten (#594)
- Im Datei-Explorer innerhalb eines ZIP-Ordners kopierte Dateien lassen sich jetzt in Arke einfügen

## 0.10.3 (2026-11-29)

### Fehlerbehebungen

- Ein über der Registerkartenleiste losgelassener Favorit kehrt zurück, statt entfernt zu werden (#548)
- Aus dem Datei-Explorer auf den Rand eines Favoriten gezogene Dateien werden jetzt in diesen verschoben, statt wirkungslos zu bleiben (#556)
- Beim Aktivieren von „Ordner in Arke öffnen“ wird nicht mehr kurzzeitig ein Registrierungseintrag geschrieben, den einige Antivirenprogramme als Angriff kennzeichnen (#540)
- Markdown-Vorschauen zeigen HTML-Tags nicht mehr als Text an: Bilder zeigen ihre Beschreibung, umschließende Tags werden ausgeblendet, und langer Text in einer zentrierten Tabellenspalte wird umbrochen, statt in die nächste Spalte zu laufen (#547)
- Das Fenster „Eigenschaften“ beginnt mit der Zählung eines Ordners oder Laufwerks, sobald es das Element eingelesen hat, statt auf das Bild und den Programmnamen zu warten, sodass die Größe früher erscheint und das Fenster reaktionsfähig bleibt
- Bei den Eigenschaften eines Laufwerks werden die Ordner, die der Suchindex überspringt (Build-Ordner), jetzt parallel gezählt, und die Summen wachsen sichtbar, statt scheinbar stillzustehen
- Sprachausgaben können Arke umfassender nutzen: Jede Version auf der Seite „Neuigkeiten“ gibt an, ob sie erweitert ist, und ihre Hinweise können gelesen werden, der Einrichtungsassistent erhält beim Öffnen den Fokus (Tab bleibt darin, Esc schließt ihn und der Fokus kehrt zurück), und die Menüs „Sortieren“ und „Anzeigeoptionen“ öffnen sich bei Tastaturbedienung auf der mit einem Häkchen versehenen Option, mit den Pfeiltasten zum Wechseln, der Eingabetaste oder Leertaste zum Auswählen und Esc zum Schließen (#322)
- Ein Untermenü des Kontextmenüs schließt sich jetzt, wenn der Zeiger auf den Symbolschaltflächen unter den Zeilen ruht (#549)

## 0.10.2 (2026-11-28)

### Fehlerbehebungen

- In der Spaltenansicht listet die erste Spalte im Stammverzeichnis eines Laufwerks jetzt die Laufwerke des Computers auf, statt leer zu bleiben (#523)
- In der Spaltenansicht wird die übergeordnete Spalte jetzt aktualisiert, wenn Dateien in sie kopiert oder verschoben werden oder sich andernorts ändern, und F5 aktualisiert sie (#524, #430)
- Die Liste der Tastenkombinationen nennt Ctrl+Shift+F jetzt „Unterordner durchsuchen“, damit die Tastenkombination anhand ihrer Funktion gefunden werden kann (#514)
- Die Anmeldung bei einer ohne Benutzernamen eingegebenen WebDAV- oder SFTP-Adresse öffnet jetzt den Ordner, statt erneut zur Anmeldung aufzufordern
- Der Rand der Seitenleiste und die anderen Teiler leuchten auf, sobald sich der Zeiger irgendwo über ihnen befindet, und beenden das Ziehen, wenn die Maustaste irgendwo losgelassen wird
- Start zeigt die Favoritenkarten nicht mehr an, wenn der Abschnitt „Favoriten“ in der Seitenleiste ausgeblendet ist (#539)
- Das Öffnen einer neuen Start-Registerkarte verwandelt die aktuelle Start-Registerkarte nicht mehr in den Benutzerordner; mehrere Registerkarten können gleichzeitig Start anzeigen (#530)
- Die Symbolschaltflächen unten im Kontextmenü zeigen bei chinesischer und japanischer Sprache nach ihren Namen keinen Buchstaben wie „(N)“ mehr an; während Zugriffstasten angezeigt werden, erscheint der Buchstabe klein neben dem Symbol der Schaltfläche (#422)
- Ordner auf einigen Netzlaufwerken (NAS) werden nicht mehr ständig neu geladen, was die Adressleiste flackern ließ (#536)
- Aus Arke geöffnete Dateien erscheinen jetzt wie beim Datei-Explorer unter den zuletzt verwendeten Elementen von Windows und in der Taskleisten-Sprungliste der Anwendung, mit der sie geöffnet wurden (#532)
- Auch die Ansichtswerkzeuge der Bereichszeile weichen der Pfadleiste: Wird die Zeile schmaler, schrumpft der Ansichtsumschalter zur Schaltfläche „Anzeigeoptionen“, dann wandert „Sortieren“ in „⋯“ (aktuelle Spalte und Richtung sind mit einem Häkchen versehen), die Elementanzahl entfällt, und in der geteilten Ansicht wandern „Synchronisiertes Durchsuchen“ und „Vergleichen“ in „⋯“ (mit Häkchen, solange sie aktiviert sind), all dies, bevor die Auswahlschaltflächen weichen, und lange bevor die Pfadleiste eine Ebene verliert (#474, #528)
- Das Laufwerk flackert in der Pfadleiste nicht mehr, während seine Ebenen beim Schmalerwerden des Bereichs zu „…“ eingeklappt werden (#538)
- Beim Kopieren oder Ausschneiden von Dateien von einem Telefon oder einem anderen Remotespeicherort wird nicht mehr zuerst alles heruntergeladen: Beim Einfügen werden sie mit Fortschrittsanzeige und ohne Größenbeschränkung gestreamt, auch in den Datei-Explorer. Zurückgebliebene temporäre Kopien werden bereinigt (#529)
- Bei schmaler Bereichszeile wurde zuerst die Auswahlzusammenfassung gekürzt; danach wurden ihre Schaltflächen einzeln, beginnend mit der am seltensten verwendeten, in „⋯“ verschoben, statt alle auf einmal; die Pfadleiste behielt ihre Ebenen, bis nur noch „⋯“ übrig war (#528, #388)
- Bei vielen Registerkarten oben wurden diese nicht mehr so weit verkleinert, dass ihre Titel nur noch aus ein oder zwei Buchstaben bestanden: Sobald eine lesbare Mindestbreite erreicht war, ließen sich die Registerkarten scrollen, mit Pfeilschaltflächen an beiden Enden der Leiste; inaktive Registerkarten behielten zudem keinen Leerraum mehr für eine ausgeblendete Schließen-Schaltfläche (#533, #541)
- Automatische Updates suchten etwa stündlich statt einmal täglich nach einer neuen Version, sodass eine Veröffentlichung, die am selben Tag auf eine andere folgte, innerhalb einer Stunde angezeigt wurde

## 0.10.1 (2026-11-27)

### Fehlerbehebungen

- Beim Öffnen durch einfachen Klick ließen sich die Eigenschaften eines Elements wie im Datei-Explorer mit Alt+Klick (oder Alt+Doppelklick) öffnen (#493)
- Zurück und Vorwärts durchliefen nun auch Start und den Papierkorb wie jeden anderen Ordner (#490)
- Ein Cloudordner (z. B. WPS Cloud), den sein Synchronisierungsprogramm erst einige Sekunden nach dem Öffnen füllte, zeigte die Dateien nun beim Eintreffen an, statt leer zu bleiben, bis man den Ordner verließ und erneut öffnete (#319)
- Solange der Dialog bei Namenskonflikten geöffnet war, zeigte die Benachrichtigung nicht mehr an, dass das Verschieben oder Kopieren abgeschlossen war; die endgültige Anzahl berücksichtigte nun die getroffene Auswahl
- Die Favoriten-Kacheln gehörten nun zu Favoriten: Das Ausblenden von Start blendete sie nicht mehr aus, und das Ausblenden von Favoriten blendete die Kacheln zusammen mit der Liste aus. Wurde Start nur ausgeblendet, um die Kacheln zu entfernen, musste stattdessen Favoriten ausgeblendet werden (#463)
- „Ordner: Vor Dateien“ setzte Ordner bei absteigender Sortierung wieder hinter die Dateien, wie im Datei-Explorer. Die neue Option „Immer zuerst“ hielt sie in beiden Sortierrichtungen oben; wer das Verhalten von 0.10 bevorzugte, konnte sie in den Einstellungen auswählen (#499, #435, #386)
- Menüs, die höher als der Bildschirm waren, passten sich nun der Bildschirmhöhe an und ließen sich scrollen, sodass jeder Eintrag erreichbar war; die Schaltflächen Ausschneiden, Kopieren, Umbenennen und Löschen blieben sichtbar, und Pos1 und Ende sprangen zum ersten bzw. letzten Eintrag
- Die Zurück- und Vorwärts-Schaltflächen der Maus reagierten nun wie im Datei-Explorer und in Browsern erst beim Loslassen statt beim Drücken (#497)
- Das Eigenschaftenfenster öffnete sich auf demselben Monitor wie das Fenster, aus dem es geöffnet wurde (#466)
- Ein Klick auf Löschen bei gedrückter Umschalttaste löschte nach einer Rückfrage endgültig; die Leertaste bestätigte den Dialog „Endgültig löschen?“, beides wie im Datei-Explorer (#517, #422)

## 0.10.0 (2026-11-27)

### Neue Funktionen

- Beim Komprimieren mehrerer Elemente erhielt das Archiv den Namen ihres Ordners, und das neue Archiv war ausgewählt und zum Umbenennen bereit (#409)
- Kopier- und Verschiebevorgänge sowie die Leertaste ließen sich an beliebige, in den Einstellungen angegebene Programme übergeben (ein externes Kopierprogramm und ein Vorschauprogramm, jeweils eine Befehlszeile mit Platzhaltern wie `{sources}`, `{dest}` und `{file}`). Sie ersetzten die Schalter für TeraCopy und QuickLook, die automatisch konvertiert wurden. „Öffnen mit“ führte VS Code, Zed und Cursor nicht mehr automatisch auf; beliebige Programme konnten dort selbst hinzugefügt werden
- Beim Auswählen mehrerer Archive und der Wahl von „Extrahieren“ wurde jedes Archiv in einen eigenen Ordner extrahiert; eine Extraktion oder Komprimierung, die während eines anderen Vorgangs gestartet wurde, wartete im Vorgangscenter, bis sie an der Reihe war (und konnte dort abgebrochen werden), statt abgelehnt zu werden; ZIP-Archive mit vielen Dateien ließen sich auf SSDs schneller extrahieren (#407)
- Das Rechtsklickmenü verfügte über Zugriffstasten: Der unterstrichene Buchstabe eines Eintrags wählte diesen aus, und Einträge mit demselben Buchstaben kamen abwechselnd an die Reihe (#422)
- Ein Doppelklick auf den Speicherort eines Suchergebnisses öffnete den zugehörigen Ordner mit ausgewähltem Element; ein Doppelklick auf eine andere Stelle der Zeile öffnete weiterhin das Element (#398)
- Suchergebnisse ließen sich wie die Elemente eines Ordners mehrfach auswählen, mit Ctrl+A, Ctrl- oder Shift+Klick, Shift+Pfeiltasten oder durch Aufziehen eines Auswahlrahmens; Kopieren, Ausschneiden, Löschen, Ziehen, das Kontextmenü und „Zur Ablage hinzufügen“ berücksichtigten alle ausgewählten Ergebnisse, auch aus verschiedenen Ordnern (#413)
- Ein Rechtsklick auf die Überschrift eines Seitenleistenabschnitts öffnete das Menü zur Auswahl der angezeigten Abschnitte, sodass ein ausgeblendeter Abschnitt auch dann wieder eingeblendet werden konnte, wenn die Seitenleiste keinen leeren Bereich hatte (#465)
- Die Einstellungen verfügten über ein Suchfeld: Durch Eintippen ließ sich eine Einstellung auf einer beliebigen Seite in der eigenen Sprache oder auf Englisch finden und per Auswahl direkt ansteuern (Ctrl+F) (#400)
- Ein Einrichtungsassistent beim ersten Start: Auswahl des bisherigen Dateimanagers (Datei-Explorer, Total/Double Commander, Directory Opus/XYplorer oder Finder), um Arke entsprechend einzurichten, Wahl des Erscheinungsbilds, Entscheidung, ob Arke Ordner öffnen sollte, und Übernahme der Anheftungen aus dem Schnellzugriff. Er ließ sich über Einstellungen › Info und die Befehlspalette erneut öffnen
- Neue Installationen erweiterten die Baumstruktur der Seitenleiste nicht mehr automatisch bis zum aktuellen Ordner; über einen Rechtsklick auf einen leeren Bereich der Seitenleiste ließ sich „Bis zum geöffneten Ordner erweitern“ ein- oder ausschalten (#416)
- Die Liste der Orte in der Seitenleiste erhielt bei Platzmangel dieselbe Bildlaufleiste wie die Registerkartenliste; durch Ziehen oder Anklicken ließ sich präzise scrollen (#427)
- Mit Tab und Shift+Tab ließ sich durch die Dateilisten, die Seitenleiste, die Pfadleiste, die Symbolflächen-Schaltflächen und das Suchfeld navigieren, sodass der andere Bereich einer geteilten Ansicht nur einen Tab-Druck entfernt war (#322)

### Fehlerbehebungen

- Wurde Arke von einem anderen Programm als Administrator gestartet, startete Arke nun als Benutzer neu, statt mit erhöhten Rechten weiterzulaufen
- Die Zurück- und Vorwärts-Schaltflächen nannten nun den Zielordner, und die Registerkarten in der Seitenleiste zeigten beim Darüberfahren den vollständigen Pfad ihres Ordners an
- Chinesische, japanische und koreanische Schriftzeichen wurden in den Zeichenformen der Oberflächensprache dargestellt: Windows wählte dafür die Fallbackschriftart anstelle einer festen Liste
- Cloudordner wie WPS Cloud zeigten ihre ausschließlich online verfügbaren Dateien sofort beim Öffnen an, und synchronisierte Dateien trugen nicht mehr eine rote Markierung „nicht synchronisiert“ (#319)
- In der Spaltenansicht ließen sich Elemente durch Ziehen auf einen Ordner oder den leeren Bereich der übergeordneten Spalte nun dorthin verschieben oder kopieren; wurde ein Ziehvorgang über „…“ in der Pfadleiste angehalten, wurden deren Ebenen als Ablageziele angezeigt (#430)
- Die kompakte Listendichte war nun so platzsparend wie die Kompaktansicht des Datei-Explorers, und auch die Ordner, Orte und Registerkarten der Seitenleiste übernahmen diese Dichte (#438)
- Die Suche in Dateien (`content:`) wurde schneller
- Ctrl+F im Suchfeld wechselte nach Ctrl+K oder Ctrl+Shift+F wieder zur Suche in diesem Ordner (#388)
- Ctrl+Shift+V fügte nun wie Ctrl+V in der Adressleiste, im Suchfeld, im Umbenennungsfeld und in anderen Textfeldern ein (#428)
- In der Detailansicht blieben Kopfzeile und Zeilen beim horizontalen Scrollen nun aufeinander ausgerichtet, auch nach dem Scrollen über das Ende hinaus oder wenn die Spalten wieder passten; Bildlaufleisten wurden vollständig dargestellt, wenn die Windows-Einstellung „Bildlaufleisten immer anzeigen“ aktiviert war (unter Windows 10 immer) (#454)
- Mehrfaches schnelles Klicken führte nach einem Doppelklick nicht mehr dazu, dass jeder weitere Klick etwas öffnete (#425)
- Das Ziehen einer Datei begann nun nach derselben Strecke wie im Datei-Explorer (Systemeinstellung für Ziehvorgänge, üblicherweise 4 px), sodass ein leicht verwackelter Klick sie nicht mehr versehentlich verschob
- Das externe Vorschauprogramm konnte auch über eine Named Pipe angesprochen werden, sodass ein bereits laufendes Programm Vorschauen sofort anzeigte; eine Befehlszeile nach `||` startete es, falls es nicht lief. QuickLook-Einstellungen aus 0.9 wurden entsprechend konvertiert
- Beim Wechsel mit F6 in die Seitenleiste landete der Fokus auf der Zeile des aktuellen Ordners oder des nächstgelegenen Ordners darüber, ohne die Baumstruktur zu öffnen (#416)
- Bei „Ordner vor Dateien“ blieben Ordner nun auch bei absteigender Sortierung oben (#435, #386)
- Karten auf der Startseite öffnen sich per Doppelklick oder, wenn „Öffnen durch einfaches Klicken“ aktiviert ist, per einfachem Klick, wie die zuletzt verwendeten Dateien (#426)
- Die Startseite lässt sich über die Tastatur bedienen: Tab zeigt einen Fokusrahmen auf einer Karte, die Pfeiltasten wechseln zwischen den Karten, Enter öffnet eine Karte und Shift+F10 ihr Menü, und Bildschirmleseprogramme lesen die Karte mit dem Fokusrahmen vor (#322)
- Tab bleibt auf der Startseite nicht mehr hängen: Die Taste durchläuft die Abschnitte der Seite und wechselt dann zu den anderen Bereichen des Fensters; auch auf der Seite „Papierkorb“ wechselt sie weiter (#322)
- Der Suchindex für den gesamten PC wird nach der Aktualisierung einmalig neu aufgebaut (die Ergebnisse weisen darauf hin, dass sie bis dahin unvollständig sein können); er benötigt jetzt etwa ein Fünftel weniger Arbeitsspeicher, und die erste Suche nach dem Start von Arke muss weniger auf den Datenträger warten
- Im hellen Design verlieren Menüs, QuickInfos, Dialoge, Flyouts und Hinweise ihre gezeichnete Kontur: Ein weicher Schatten direkt an der Kante hebt sie stattdessen ab, sodass sie erhaben statt umrandet wirken (#403)
- Die Dateiliste beginnt mit etwas mehr Abstand zur Seitenleiste, und die Hervorhebung einer Zeile behält einen kleinen Abstand zur nächsten, wie im Datei-Explorer, sodass eine neben der Seitenleiste begonnene Rechteckauswahl keine Datei mehr erfasst (#448)
- Im Kontextmenü wird „In Terminal öffnen“ wie im Datei-Explorer mit T ausgewählt, und Shift zusammen mit der Zugriffstaste von „Löschen“ löscht nach einer Rückfrage endgültig, wie Shift+Delete (#422)
- Kontextmenüeinträge von Erweiterungen, die nur bei den Menüflags des Datei-Explorers erscheinen, wie die von FastCopy, werden jetzt angezeigt (#439)
- „Neue Registerkarte“ ist jetzt ein „+“ in der Überschrift „Registerkarten“ der Seitenleiste und gibt ihre Zeile für die Registerkarten frei (#301)
- Das Vorgangscenter ist aufgeräumter: Seine Kopfzeile ist an der Liste ausgerichtet und bietet immer „Warteschlange anhalten“ und „Abgeschlossene entfernen“, eine Linie trennt die einzelnen Vorgänge, Symbole und Schaltflächen sind innerhalb ihres Vorgangs zentriert, und ein langer Dateiname wird anstelle der Elementanzahl gekürzt; der Fortschrittshinweis unten zeigt seinen Text einzeilig an; Dialoge, Flyouts, Hinweise und Ziehvorschauen erhalten einen weicheren, natürlicheren Schatten (#403)
- Arke schließt sich bei Windows-Installationen, bei denen einige Systemkomponenten entfernt wurden (z. B. die Cloud Files-API), nach dem Start nicht mehr sofort; diese Funktionen werden lediglich deaktiviert (#462)
- Bilder werden wieder in Windows Photo Viewer geöffnet, anstatt bei „Wird geladen“ hängen zu bleiben (#412)
- Die Vorschau und der Detailbereich folgen einer Datei, die erneut gespeichert wird, unabhängig davon, ob das Programm sie an Ort und Stelle schreibt oder ersetzt (#434)
- Der Vorschaubereich und Quick Look zeigen große Text- und Protokolldateien schneller an: Nur die Zeilen auf dem Bildschirm werden für die Anzeige aufbereitet, und beim Scrollen über die ersten 64 KB hinaus wird auch der Rest der Datei durchlaufen
- Das endgültige Löschen vieler Dateien (Shift+Delete, Papierkorb leeren) ist schneller
- USB-Laufwerke, SD-Karten und RAM-Datenträger erhalten jetzt wie interne Laufwerke Miniaturansichten und Ordnergrößen
- Der Hinweistext des Suchfelds beginnt jetzt immer mit „Suchen“, unabhängig davon, welcher Bereich ausgewählt ist: der Ordner, seine Unterordner oder dieser PC (#388)
- Bei ausgewählten Elementen fasst die Leiste des Bereichs ihre Schaltflächen unter „⋯“ zusammen, bevor sie die Pfadleiste einengen, sodass die übergeordneten Ordner erreichbar bleiben (#388)
- Dateisymbole von Windows werden in der angezeigten Größe gezeichnet, sodass dünne Linien am linken Rand nicht mehr abgeschnitten werden (#455)
- Beim Verfolgen des aktuellen Ordners wird in der Seitenleiste nur die Struktur von „Dieser PC“ geöffnet: Die Zeile eines Favoriten behält ihren Zustand, ein Favorit, der der aktuelle Ordner ist, wird als Zeile ausgewählt, und ein Favorit und derselbe Ordner unter „Dieser PC“ werden unabhängig voneinander auf- und zugeklappt; die Seitenleiste scrollt auch innerhalb eines Favoriten zur Zeile des Ordners (#424)
- Die Linie zwischen den Orten und den Registerkarten der Seitenleiste rückt jetzt direkt unter die Orte nach oben, wenn diese weniger Platz einnehmen (ein reduzierter Abschnitt, ein ausgeblendetes Netzwerk), anstatt eine Lücke zu hinterlassen (#453)
- Im Modus „Elemente durch einfaches Klicken öffnen“ öffnet jetzt jeder Klick das jeweilige Element, sodass man mit schnellen Klicks wie im Datei-Explorer mehrere Ordnerebenen nach unten wechseln kann (#425)
- Einstellungen › Info hat eine Schaltfläche „Arke auf GitHub mit einem Stern markieren“, und „Neuerungen“ endet mit einer kurzen Zeile dazu; beide öffnen lediglich die GitHub-Seite von Arke. „Neuerungen“ kann auch über die Tastatur bedient werden: Tab und Shift+Tab wechseln zwischen den Versionen und Links, Space und Enter aktivieren sie
- Netzwerkordner (`\\server\share`, zugeordnete Laufwerke), die aus anderen Programmen geöffnet werden, gelangen jetzt direkt zu Arke, ohne dass zuerst ein Fenster des Datei-Explorers erscheint; kann Arke einen nicht öffnen, wird er stattdessen im Datei-Explorer geöffnet (#285)
- Der Inhaltsbereich rückt mit kleineren Ecken näher an die Fensterränder, wie die Seite in Edge; die Listendichte „Kompakt“ verringert den Abstand noch weiter, während „Komfortabel“ die alten Abstände beibehält (#429)
- Die Spalte „Typ“ verwendet die Namen, die Windows für Dateitypen vorsieht, sodass Anzeige und Sortierung wie im Datei-Explorer erfolgen und benutzerdefinierte Namen angezeigt werden
- Das Ziehen eines Links aus der Adressleiste eines Browsers oder anderer virtueller Dateien in einen Ordner auf einem anderen Laufwerk erstellt jetzt die Datei, anstatt mit einem Threadmodusfehler zu scheitern (#461)
- Ein USB-Laufwerk oder ein externer Datenträger wird nur noch einmal unter „Dieser PC“ aufgeführt und nicht mehr zusätzlich als tragbares Gerät (#437)
- Eine aus einem ZIP-Ordner oder einem anderen Programm gezogene Datei zeigt während der Vorbereitung ihre Größe nicht mehr als Anzahl von Elementen an, und der Vorgang wird mit einem statt zwei Elementen abgeschlossen (#456)
- Das Kopieren oder Einfügen großer Dateien aus Fernsteuerungsprogrammen wie NetEase UU Remote bleibt bei der Vorbereitung der Elemente nicht mehr hängen, und „Abbrechen“ stoppt einen solchen Kopiervorgang jetzt sofort (#456)
- Unter Windows 10 hat das Fenster wieder seinen oberen Rahmen (#420)

## 0.9.2 (2026-11-25)

### Fehlerbehebungen

- Ordner von Cloudlaufwerken, deren Synchronisierungs-App nur online verfügbare Dateien erst hinzufügt, sobald ein Ordner im Datei-Explorer geöffnet wird (wie WPS Cloud), zeigen diese Dateien jetzt auch in Arke an, ohne den Ordner zuvor im Datei-Explorer zu öffnen (#319)
- Wenn „Ordner in Arke öffnen“ aktiviert ist, werden aus anderen Programmen geöffnete Ordner direkt an die laufende Arke-Instanz übergeben, anstatt Arke erneut zu starten, sodass „Dateipfad öffnen“ auch in Programmen funktioniert, die das Starten anderer Programme blockieren, wie WPS Office (#340)
- Der Abschnitt „Netzwerk“ der Seitenleiste kann wie „Favoriten“ und „Dieser PC“ ausgeblendet werden: Rechtsklick auf seine Überschrift; ein Rechtsklick auf den leeren Bereich der Seitenleiste blendet ihn wieder ein. Zugeordnete Netzlaufwerke erscheinen dann wie im Datei-Explorer unter „Dieser PC“ (#387)
- Der Fortschrittshinweis unten zeigt beim Verschieben von Dateien wie das Vorgangscenter eine Schere anstelle des Kopiersymbols an (#403)
- Ordner, die über eine Junction wie Scoops `current` erreicht werden, öffnen sich in einer Arke-Instanz, die das Installationsprogramm nach der Installation oder Aktualisierung gestartet hat, und in den von ihr geöffneten Terminals, anstatt mit Fehler 448 zu scheitern. Dateien, deren App mit Scoop installiert wurde, öffnen sich in dieser App, anstatt nach der zu verwendenden App zu fragen (#406, #392)
- Die Suche in Unterordnern oder auf „Dieser PC“ listet nur Namen auf, die den Text in der eingegebenen Form enthalten; Namen, die lediglich einige Buchstaben gemeinsam haben, sind unter einer geschlossenen Zeile „Ähnliche Ergebnisse“ zusammengefasst und werden sofort angezeigt, wenn nichts genau übereinstimmt. Mit `'` beginnen, um nur exakte Übereinstimmungen anzuzeigen (#396)
- Die Linie zwischen den Orten und den Registerkarten in der Seitenleiste ist immer sichtbar, sodass sie gefunden und gezogen werden kann; ein Klick darauf ohne Ziehen fixiert die Höhe der Orte nicht mehr
- Wenn „Ordner in Arke öffnen“ aktiviert ist, wird ein Ordner, den ein anderes Programm mit `explorer.exe <folder>` öffnet (oder eine Datei, die es mit `/select,` übergibt, oder der Papierkorb), in Arke geöffnet, ohne dass zuerst ein Fenster des Datei-Explorers erscheint (#285)
- Beim Auswählen von Text durch Ziehen in einem Textfeld wird die Auswahl auch dann erweitert, wenn der Zeiger das Feld verlässt (#410)

## 0.9.1 (2026-11-25)

### Fehlerbehebungen

- Im dunklen Design werden die dunklen Symbole, die Windows seinen Menüeinträgen unter „Weitere Optionen anzeigen“ zuweist (z. B. „Teilen“), in der Textfarbe dargestellt, damit sie sichtbar sind (#394)
- Eine Verknüpfung, deren Ziel Zeichen enthält, die nicht gültigem Unicode entsprechen, zeigt dieses Ziel an und öffnet es, anstatt einen verstümmelten Pfad anzuzeigen, der nicht vorhanden ist
- Arke startet, wenn es einen Ordner öffnen soll, dessen Name unter Windows zulässig ist, aber nicht gültigem Unicode entspricht, anstatt sich sofort zu schließen
- Wird ein Laufwerk entfernt, während in einer Registerkarte der Papierkorb angezeigt wird, werden keine Elemente dieses Laufwerks mehr mit der Registerkarte in Ihren Benutzerordner übernommen
- Das Löschen in einen Papierkorb mit vielen Elementen dauert nicht mehr mehrere zehn Sekunden, und bei vollem Papierkorb machen die ältesten Elemente Platz, wie im Datei-Explorer (#379)
- Bildschirmleseprogramme wie NVDA können Arke vorlesen: Dateiliste, Seitenleiste, Adressleiste, Einstellungen und Kontextmenü werden beim Wechseln des Fokus angesagt, anstatt gar nichts (#322)
- Ein Klick in das Suchfeld während der Eingabe setzt die Einfügemarke an diese Stelle, anstatt den gesamten Text zu markieren (#390)
- Die Einstellungen können mit der Tastatur bedient werden: Tab und Shift+Tab durchlaufen die Steuerelemente, wobei ein Ring die aktuelle Position anzeigt, Space und Enter betätigen sie, die Pfeiltasten wählen eine Design-, Akzent- oder Tönungskachel aus und bewegen den Deckkraftregler, Up und Down wechseln die Kategorie und F6 wechselt zwischen den Kategorien und der Seite (#322)
- Einstellungen, gespeicherte Arbeitsbereiche, die Ablage, Ordneransichten und der Suchverlauf werden auf den Datenträger geschrieben, bevor sie die alte Datei ersetzen, sodass ein Stromausfall direkt nach einer Änderung sie nicht mehr leer zurücklassen kann
- Ein Bildschirmleseprogramm gibt jeden Ordner in der Struktur der Seitenleiste mit seiner tatsächlichen Hierarchieebene statt „Ebene 1“ aus und sagt nicht mehr bei jeder zweiten Zeile „nicht ausgewählt“ (#322)
- Launcher und Skripte können den `state` von Arke ohne die ausgewählten Elemente abfragen (`"selection": false`), sodass Tools, die nur die geöffneten Ordner benötigen, reaktionsschnell bleiben, wenn Tausende von Dateien ausgewählt sind
- Lange Fehlermeldungen werden nicht mehr abgeschnitten: Wenn der Text nicht neben seinen Schaltflächen Platz findet, wandern die Schaltflächen darunter und die Meldung nutzt die volle Breite der Benachrichtigung
- Die Schaltflächen der Symbolleiste können mit der Tastatur bedient werden: F6 stoppt nun nach der Pfadleiste bei der Symbolleiste, Left und Right wechseln zwischen ihren Schaltflächen, wobei ein Ring die aktuelle Position anzeigt, Space und Enter betätigen sie und Esc kehrt zur Dateiliste zurück; Bildschirmleseprogramme sagen die jeweils fokussierte Schaltfläche an (#322)

## 0.9.0 (2026-11-24)

### Neue Funktionen

- Ctrl+N öffnet ein neues Fenster mit dem aktuellen Ordner (#314)
- Die Sortierung funktioniert wie im Datei-Explorer: Bei „Ordner zuerst“ stellt eine absteigende Sortierung (nach Name, Datum, Größe usw.) die Ordner hinter die Dateien, sodass beim Sortieren nach Datum die neuesten Dateien zuerst kommen; beim Sortieren nach Typ bleiben die Ordner vorn (#177)
- Der Ordner „Downloads“ wird wie im Datei-Explorer nach „Änderungsdatum“ sortiert geöffnet, neueste zuerst, bis Sie dort eine andere Sortierung wählen (#248)
- Bei der Gruppierung nach Datum werden Ordner wie Dateien in den Abschnitt ihres Datums einsortiert, bei „Neueste zuerst“ nach den Dateien und bei „Älteste zuerst“ davor, wie im Datei-Explorer (#286)
- Angeheftete Registerkarten sind beim nächsten Start von Arke wieder da, unabhängig davon, worauf „Neue Fenster öffnen mit“ eingestellt ist (#298)
- Beim Umbenennen speichert Tab den Namen und startet das Umbenennen des nächsten Elements, Shift+Tab das des vorherigen (#310)
- Die Seitenleiste ist für Bildschirmleseprogramme und über die Tastatur erreichbar: F6 (Shift+F6 zurück) wechselt zwischen Dateiliste, Seitenleiste, Pfadleiste und Suchfeld; in der Seitenleiste bewegen die Pfeiltasten den Fokus zwischen den Zeilen, Right und Left erweitern und reduzieren sie und Enter öffnet. Bildschirmleseprogramme können Seitenleistenzeilen öffnen und erweitern, auch wenn sie aus dem sichtbaren Bereich gescrollt wurden (#322)
- Zip- und 7z-Dateien, die mit 7-Zip, WinRAR, Bandizip und anderen erstellt wurden, lassen sich auch dann entpacken, wenn sie eine andere als die übliche Komprimierungsmethode verwenden: Deflate64, BZip2, LZMA, XZ, zstd und PPMd in Zip sowie BZip2 und Deflate in 7z. Ist eine Datei auf eine Weise komprimiert, die Arke noch nicht lesen kann, bietet Arke an, sie mit der Standard-App zu öffnen (#341)
- Beim Entpacken einer kennwortgeschützten Zip- oder 7z-Datei wird das Kennwort abgefragt und bei falscher Eingabe erneut danach gefragt; ZipCrypto und AES werden unterstützt (#346)
- `arke.exe --search <text>` öffnet ein Fenster, das den gesamten Computer nach dem Text durchsucht (#188)
- Das Kopieren vieler kleiner Dateien zwischen lokalen SSDs ist viel schneller: Arke kopiert mehrere gleichzeitig, statt jede einzeln an Windows zu übergeben. Die Option „Schnelles Kopieren“ in den Einstellungen deaktiviert diese Funktion
- Gruppen lassen sich über den Pfeil in ihrer Kopfzeile (oder per Doppelklick) reduzieren und erweitern; Tastaturnavigation, „Alles auswählen“ und mit Umschalt ausgewählte Bereiche überspringen reduzierte Elemente (#287)
- Start, Favoriten und Dieser PC lassen sich in der Seitenleiste ausblenden: Rechtsklick auf den Titel › Ausblenden; ein Rechtsklick auf eine leere Stelle in der Seitenleiste blendet sie wieder ein. Die Registerkarten erhalten den Platz, auch in der reduzierten Seitenleiste (#323)
- Ordner, deren Name aus ihrer desktop.ini stammt, etwa Desktop, Dokumente und Downloads im Benutzerordner unter einem nicht englischsprachigen Windows, zeigen diesen Namen wie im Datei-Explorer an, auch wenn ein älteres Programm die desktop.ini in der Legacycodierung der jeweiligen Sprache geschrieben hat: Sortierung, Filterung und Sprungnavigation der Liste verwenden diesen Namen, und beim Umbenennen ändert sich dieser Anzeigename, während der Ordner seinen eigenen Namen behält (#370)
- Das Kontextmenü ist kürzer: „Neuer Ordner“ und „Neue Datei“ befinden sich in einem Untermenü „Neu“, das Menü eines Ordners hat neben „Ausschneiden“ und „Kopieren“ eine Schaltfläche „Neuer Ordner“, und „In neuen Ordner verschieben“ lässt sich unter Einstellungen › Kontextmenü deaktivieren (#190)
- Die Einträge des Kontextmenüs lassen sich durch Ziehen unter Einstellungen › Kontextmenü neu anordnen, auch die angehefteten Windows-Befehle, wobei die Vorschau der Bewegung folgt; „Zurücksetzen“ stellt die Reihenfolge sowie die deaktivierten Einträge wieder her (#263)
- Ein ganzes Untermenü unter „Weitere Optionen“, etwa „Senden an“ oder das eigene Untermenü einer App, lässt sich mit der Schaltfläche zum Anheften an das Hauptmenü anheften und wird dort als Untermenü angezeigt (#88)
- Ein › vor dem Laufwerk in der Adressleiste listet Start, Dokumente, jedes Laufwerk mit seinem freien Speicherplatz und die von dir geöffneten Netzwerkfreigaben auf, sodass du von der Adressleiste aus zu einem anderen Laufwerk springen kannst (#354)
- Ein Rechtsklick auf einen Ordner in der Adressleiste zeigt dasselbe Menü wie in der Seitenleiste; bei einem Laufwerk enthält es die Laufwerkseinträge und „Eigenschaften“ (#257)
- Per USB verbundene Telefone und andere Geräte werden unter „Dieser PC“ angezeigt: sie durchsuchen, Dateien auf den PC kopieren und öffnen. Arke liest vorerst nur von ihnen, sodass auf dem Telefon nichts verändert wird (#292)
- Sprachausgaben können mehr von Arke nutzen: Menüs, Dropdowns und erweiterbare Karten lassen sich mit der Eingabetaste öffnen (Sortieren, Anzeigeoptionen, Ordnerlisten der Adressleiste, jede Einstellung mit einer Liste, „Weitere Optionen“), die Menütaste öffnet das Kontextmenü, bei Einstellungen werden Beschreibungen vorgelesen und Überschriften verwendet, die Einstellungen des Kontextmenüs und Tastenkombinationen haben Namen, und in den Eigenschaften werden die Details vorgelesen (#322)
- Suchergebnisse in Unterordnern und auf dem gesamten PC lassen sich durch Klicken auf die Spaltenüberschriften Name, Ort, Änderungsdatum oder Größe sortieren; ein dritter Klick stellt die Sortierung nach Relevanz wieder her (#55, #217)
- Eine Schaltfläche „Sortieren“ neben dem Ansichtsumschalter und „Sortieren nach“ im Kontextmenü einer leeren Fläche sortieren die Liste in jeder Ansicht auf- oder absteigend nach Name, Datum, Typ, Größe und mehr (#179)
- Die vertikalen Registerkarten erhalten eine Bildlaufleiste, wenn sie nicht passen, und die aktive Registerkarte wird in den sichtbaren Bereich gescrollt (#323)
- Updates sind signiert: Arke installiert nur mit seinem eigenen Schlüssel signierte Downloads und zeigt nur ebenso signierte Updatehinweise an. Wo GitHub langsam oder blockiert ist, leitet Einstellungen › Info › Updates › Downloadroute Updateprüfungen und Downloads über einen selbst gewählten Mirror oder HTTP-Proxy und meldet, wenn GitHub direkt verwendet werden musste (#249)
- Die Registerkarten zeigen den Namen des gespeicherten Arbeitsbereichs, aus dem das Fenster geöffnet oder unter dem es zuletzt gespeichert wurde, neben der Überschrift „Registerkarten“ oder, bei Registerkarten oben, vor der Schaltfläche „Arbeitsbereiche“ (#269)

### Fehlerbehebungen

- Wenn „Elemente durch einfachen Klick öffnen“ aktiviert ist, deaktiviert ein neuer Schalter darunter die Auswahl des Elements, auf dem der Zeiger ruht, wie es der Datei-Explorer unter Windows 11 tut; Finger oder Stift wählen nicht mehr durch Zeigen aus (#46)
- Alt+Doppelklick auf ein Element öffnet seine Eigenschaften wie im Datei-Explorer (#337)
- `--api run` bringt Arke bei Befehlen, die den Fokus verschieben, in den Vordergrund, etwa bei den Suchfeldern und der Befehlspalette
- Solange ein Bestätigungsdialog geöffnet ist, kann nichts dahinter mehr angeklickt, mit dem Zeiger überfahren oder gescrollt werden, und er deckt das gesamte Fenster ab (#368)
- Die Favoriten-Kacheln in der Seitenleiste werden je nach Breite der Seitenleiste zu viert, zu dritt oder zu zweit pro Zeile angeordnet, damit jede Platz für einen lesbaren Namen hat, statt ab mehr als sechs Kacheln vier pro Zeile (#371)
- Zuletzt verwendete Dateien unter Start folgen jetzt „Einfacher Klick zum Öffnen“: Ein Klick wählt aus, ein Doppelklick öffnet (#308)
- Beim ersten Öffnen von „Weitere Optionen“ weist eine Zeile am Ende darauf hin, dass sich ein Befehl über den Pin daneben im Hauptmenü anheften lässt
- Ein Laufwerk oder bekannter Ordner in der Favoritenliste wird wie auf den Kacheln mit seinem Namen und Symbol angezeigt („Lokaler Datenträger (C:)“ statt „C:\“) (#371)
- Ein angehefteter Befehl „Als Administrator ausführen“ erscheint nicht mehr kurz bei Dateien, für die er nicht gilt, etwa Zip-Dateien, bevor er wieder verschwindet: Ein angehefteter Befehl wird beim Öffnen des Menüs nur für die Elementtypen dargestellt, bei denen er zuvor zu sehen war (#325)
- Der Papierkorb kann, nachdem er aus den Favoriten entfernt wurde, durch Rechtsklick auf eine leere Stelle in der Seitenleiste wieder hinzugefügt werden (#308)
- Der Papierkorb wird nicht mehr geschlossen, wenn das Laufwerk des zugrunde liegenden Ordners entfernt wird; nur der Ordner im Hintergrund wechselt in den Benutzerordner
- Die Sortierung von Namen und der Spalte „Typ“ entspricht der des Datei-Explorers in der jeweiligen Sprache, einschließlich japanischer, chinesischer und anderer Schriftsysteme, Symbolen und Zeichen mit voller Breite (#331)
- Die Einstellungskarte „Registerkartenposition“ heißt jetzt „Registerkarten und Seitenleiste“

## 0.8.1 (2026-11-23)

### Fehlerbehebungen

- „Senden an“ wird von Arke aus dem zugehörigen Ordner aufgelistet: Angeheftete „Senden an“-Befehle erscheinen sofort und gehen nie verloren, „Weitere Optionen anzeigen“ öffnet sich schneller und sein „Senden an“-Untermenü ist immer vollständig; eine nur teilweise gelesene Quelle lässt einen angehefteten Befehl nicht mehr verschwinden (#278)
- Bereits bekannte angeheftete Windows-Befehle wie „Als Administrator ausführen“ sind sofort beim Öffnen des Kontextmenüs statt einen Moment später darin, samt ihren Symbolen sogar im ersten Menü nach dem Start von Arke; das Menü eines Elements wird gelesen, während die rechte Maustaste noch gedrückt ist (#325)
- „Weitere Optionen anzeigen“ wartet nicht mehr auf Untermenüs, die eine Erweiterung noch füllt: Es öffnet sich mit den übrigen Inhalten, und solche Untermenüs werden direkt danach gefüllt; wie lange es dauerte und welche Untermenüs noch befüllt wurden, wird im Protokoll vermerkt (#278)
- Direkt nachdem ein Befehl aus „Weitere Optionen anzeigen“ ausgeführt wurde, wartet der nächste Rechtsklick nicht mehr etwa eine Sekunde auf einen neuen Menüprozess: Ein Reserveprozess, dessen Speicherbedarf bis zum Einsatz bei etwa 0.5 MB gehalten wird, übernimmt sofort (#278)
- Gruppierte Listen zeigen Abschnittsüberschriften nach dem Umbenennen einer Datei, etwa wenn ein Download abgeschlossen wird, nicht mehr an den falschen Stellen an (#335)
- Das Drücken von Alt+Tab während des Ziehens von Dateien bricht den Ziehvorgang nicht mehr ab: Er wird als Windows-Ziehvorgang fortgesetzt, sodass die Dateien in dem Fenster abgelegt werden können, zu dem gewechselt wurde, wie im Datei-Explorer (#326)
- Eine Datei, deren Name nur in der Groß-/Kleinschreibung geändert oder die über ihren Kurznamen gemeldet wurde, wird nicht mehr bis zum Drücken von F5 doppelt angezeigt; die Suche findet sie auch unter ihrem neuen Namen (#310)
- Die Suche auf diesem PC verbraucht über eine lange Sitzung weniger Arbeitsspeicher: Temporäre Dateien, die seit der Erstellung des Index erstellt und gelöscht wurden, hinterlassen keine Einträge mehr. Bei einem neuen Ordner, der mit seinem Inhalt gelöscht wurde, verbleiben diese Dateien nicht mehr bis zur nächsten Indexaktualisierung in den Suchergebnissen. Registerkarten, in denen nie gesucht wird, halten keinen Suchthread mehr vor
- PDF-Vorschauen halten jetzt registerkartenübergreifend höchstens 96 MB gerenderter Seiten vor, statt bis zu 12 Seiten pro Registerkarte
- Das Vorschaufenster hält nicht mehr jedes angezeigte Bild im Videospeicher vor, der bis zum Neustart von Arke um etwa 7 MB pro Bild anwuchs
- Ein Favorit mit langem Namen bleibt auf seiner Kachel; sein Name wird abgeschnitten und in der QuickInfo vollständig angezeigt, statt den Favoriten in der Liste darunter darzustellen. Dort bewirkte das Zurückziehen auf die Kacheln nichts, und neue Favoriten mit langen Namen landeten stets dort. Die Liste enthält, was du dorthin verschiebst (#174)
- „An Start anheften“ wird nicht mehr unter „Weitere Optionen anzeigen“ angezeigt: Windows erlaubt die Ausführung nur über den Datei-Explorer, sodass der Befehl aus Arke heraus immer mit „Zugriff verweigert“ fehlschlug (#344)
- Das Menü im leeren Bereich eines Ordners enthält den Eintrag Eigenschaften, der das Fenster von Arke für diesen Ordner öffnet (wie Alt+Enter ohne Auswahl) anstelle des Dialogfelds des Datei-Explorers aus „Weitere Optionen anzeigen“
- Schriftarten, deren Name nur in einer anderen Sprache vorliegt (einige chinesische Schriftarten), erscheinen jetzt in der Schriftartenliste, statt ausgelassen zu werden (#343)
- Ein fehlgeschlagener Update-Download nennt jetzt den Grund (Zeitüberschreitung, Name nicht aufgelöst, Verbindung nicht möglich), statt ihn leer zu lassen (#343)
- Das Aktualisieren oder Neustarten des Suchdiensts erstellt nicht mehr den gesamten Index neu: Sobald der Dienst wieder läuft, setzt die Suche die Erfassung von Änderungen an der Stelle fort, an der sie aufgehört hat, einschließlich der zwischenzeitlich vorgenommenen Änderungen (#343)
- Die Seite „Papierkorb“ zeigt jetzt an, was von exFAT- und FAT-Laufwerken (den meisten tragbaren Laufwerken) gelöscht wurde, und kann es endgültig löschen; zuvor wurden nur Elemente von NTFS-Laufwerken aufgeführt (#330)
- USB-Sticks oder tragbare Laufwerke, die bei laufendem Arke angeschlossen werden, erscheinen jetzt sofort in der Seitenleiste und verschwinden beim Abziehen wieder, statt erst nach einem Neustart (#330, #356, #359)
- Beim Entfernen des mit Scoop installierten Arke werden Ordner wieder dem Datei-Explorer zugeordnet: Scoop führt die Deinstallation aus dem Versionsordner heraus aus, während die Registrierung über seinen `current`-Link verweist, sodass beide für unterschiedliche Kopien gehalten wurden und Ordner weiterhin mit dem gelöschten Arke geöffnet wurden
- Bei deaktivierter UAC (alle Programme, auch der Datei-Explorer, laufen als Administrator) werden Ordner, die aus anderen Programmen geöffnet werden, wieder in Arke geöffnet: Nur ein Datei-Explorer-Fenster, das mit höheren Rechten als Arke läuft, bleibt davon ausgenommen (#343)
- Beim Entfernen von Arke bleibt der Einstellungsordner erhalten, wenn die Rückgabe der Ordner an den Datei-Explorer fehlgeschlagen ist, selbst wenn das Löschen der Einstellungen angefordert wurde: Er enthält die Sicherung der wiederherzustellenden Daten, sodass die Entfernung durch erneutes Ausführen abgeschlossen werden kann, statt Ordner auf das entfernte Arke verweisen zu lassen (#360)

## 0.8.0 (2026-11-22)

### Neue Funktionen

- Ein Doppelklick auf einen Ordner in der Struktur der Seitenleiste erweitert oder reduziert ihn wie im Datei-Explorer; der erste Klick öffnet ihn weiterhin. (#242)
- Die Ordnerstruktur unter „Dieser PC“ folgt dem Ordner, in dem du dich befindest: Sie erweitert den Pfad bis zu ihm und markiert ihn, scrollt ihn bei Bedarf in den sichtbaren Bereich und schließt beim Wechsel an einen anderen Ort wieder, was sie geöffnet hat. Manuell erweiterte Ordner bleiben geöffnet. (#241)
- Favoritenkacheln bewegen sich wie App-Symbole auf einem Smartphone: Eine gezogene Kachel hebt sich unter dem Zeiger an, die anderen gleiten beiseite, um Platz zu machen, und beim Loslassen rastet sie an der neuen Position ein. Um einen Favoriten zu entfernen, ziehe ihn (eine Kachel oder einen Listeneintrag) aus der Seitenleiste und lasse ihn los, wie eine App aus dem macOS-Dock; ein Papierkorb-Symbol zeigt die Entfernung an, und die anschließende Toast-Benachrichtigung enthält Rückgängig.
- Ein Favorit, dessen Name nicht auf die Kachel passt, wird als Zeile unter den Kacheln angezeigt, statt abgeschnitten zu werden. Er behält seinen Platz unter deinen Favoriten und kehrt auf seine Kachel zurück, sobald der Name wieder passt (breitere Seitenleiste oder kürzerer Name). (#174)
- Favoriten lassen sich umbenennen: Rechtsklick auf eine Kachel oder eine Zeile in den Favoriten › Umbenennen. Der Name wird nur für den Favoriten angezeigt (der Ordner behält überall sonst seinen eigenen Namen); ein leerer Name stellt wieder den Ordnernamen her. (#259)
- Beim Entfernen des Papierkorbs aus der Seitenleiste wird jetzt darauf hingewiesen, dass er sich auf der Seite „Start“ neben den Laufwerken befindet. (#31)
- Favoriten, Dieser PC und Netzwerk lassen sich in der Seitenleiste jeweils durch Klicken auf ihre Überschrift reduzieren; Arke merkt sich, welche reduziert sind.
- Start zeigt deine Favoritenkacheln an: dieselben Kacheln in derselben Reihenfolge und mit denselben Namen wie oben in der Seitenleiste, statt eines festen Satzes von Ordnern. (#173)
- Symbolansichten zeigen die erste Seite einer PDF-Datei als Miniaturansicht. (#33)
- Das Vorschaufenster und Quick Look stellen SVG-Bilder dar und zeigen, was eine einfache .gz-Datei enthält: den Namen und die Größe der Datei darin sowie, wenn diese klein ist, ihren Text. (#174)
- Ziehe die Trennlinie zwischen der Vorschau und ihren Details im Vorschaufenster, um die Größe zu ändern; doppelklicke darauf, um sie zurückzusetzen. (#174)
- Du kannst dich jetzt über http ohne Verschlüsselung an einem WebDAV-Server anmelden, nachdem du dies für den jeweiligen Speicherort erlaubt hast; Arke warnt, dass das Kennwort unverschlüsselt über das Netzwerk übertragen wird. (#252)
- Eine Einstellung legt fest, was beim Schließen der letzten Registerkarte geschieht: das Fenster schließen (Standard) oder Start in dieser Registerkarte anzeigen. (#253, #255)
- Bei aktiviertem „Öffnen von Elementen durch einfachen Klick“ wird ein Element ausgewählt, wenn der Mauszeiger darauf ruht, wie im Datei-Explorer. (#46)
- Start blendet seine zuletzt verwendeten Dateien aus, wenn „Zuletzt verwendete Dateien anzeigen“ in Windows deaktiviert ist. (#92)
- Launcher und Skripte (ALTRun, Listary, AutoHotkey, PowerShell) können über eine einzige JSON-Schnittstelle die Fenster, Registerkarten, Ordner und die Auswahl von Arke auslesen, einen Ordner mit ausgewählten Elementen öffnen und Befehle ausführen: `WM_COPYDATA` an ein Fenster der Klasse `ArkeWindow` oder `arke.exe --api`. Befehle, die Dateien ändern, sind nicht verfügbar. Siehe docs/integration.md. (#193)
- Ordner, die im Datei-Explorer an den Schnellzugriff angeheftet sind, erscheinen jetzt auch in den Favoriten von Arke. Wenn du deine Favoriten bereits angeordnet hattest, werden nur noch Ordner hinzugefügt, die du ab jetzt anheftest. Arke ändert den Schnellzugriff von Windows nicht. (#45)
- Abgeschlossene Vorgänge zeigen keine Pop-up-Benachrichtigung mehr an; sie werden im Vorgangscenter aufgeführt. Eine Fortschrittsbenachrichtigung erscheint nur bei Vorgängen, die länger als ein paar Sekunden dauern. Beim Verschieben in den Papierkorb steht weiterhin Rückgängig zur Verfügung, und Fehler werden weiterhin angezeigt. (#266)
- Symbole und Miniaturansichten lassen sich mit dem Größenregler oder Ctrl+Mausrad über „Extra groß“ hinaus bis auf 256 px vergrößern. (#267)
- Bei gedrückter Umschalttaste fügt ein Rechtsklick die Windows-Befehle, die nur dann angezeigt werden (z. B. „PowerShell-Fenster hier öffnen“), wie im Datei-Explorer zu „Weitere Optionen“ hinzu. (#272)
- Auf „Start“ lassen sich Favoriten durch Ziehen neu anordnen (die Seitenleiste übernimmt die Reihenfolge) und verfügen über dasselbe Kontextmenü wie in der Seitenleiste; auch Laufwerke und zuletzt verwendete Dateien erhalten Kontextmenüs. (#173)
- Laufwerke in der Seitenleiste und auf „Start“ erhalten ein Laufwerkmenü: Pfad kopieren, im Terminal oder Datei-Explorer öffnen, Auswerfen, Formatieren, Datenträgerbereinigung und Eigenschaften.
- Die reduzierte Seitenleiste öffnet sich nicht mehr beim Daraufzeigen, sofern dies nicht aktiviert ist (Rechtsklick auf die Spalte oder in den Einstellungen); wenn aktiviert, öffnet sie sich erst, wenn der Mauszeiger still auf der Spalte ruht, sodass sie beim Ansteuern und Anklicken eines Laufwerks oder einer Registerkarte nicht mehr geöffnet wird.
- Arke ist jetzt auf Japanisch, Deutsch, Spanisch und brasilianischem Portugiesisch verfügbar. Die Sprache richtet sich nach der Windows-Anzeigesprache; alternativ kannst du in den Einstellungen eine auswählen.

### Fehlerbehebungen

- Beim Löschen auf einem `subst`-Laufwerk oder auf einem Laufwerk, bei dem der Papierkorb deaktiviert ist, fragt jetzt Arke vor dem endgültigen Löschen nach, anstatt dass Windows hinter dem Fenster nachfragt.
- Beim Löschen eines Elements, das zu groß für den Papierkorb ist, fragt Arke jetzt, ob es endgültig gelöscht werden soll, statt dass Windows hinter dem Fenster nachfragt; der Rest wird sofort in den Papierkorb verschoben.
- Die gruppierte Detailansicht behält ihre Abschnitte bei, wenn ein Ordner in der Liste erweitert wird; die Elemente des Ordners bleiben unter ihm in seinem Abschnitt. (#279)
- Kontextmenüs und Dropdowns haben einen kleineren, weicheren Schatten, ähnlich den Menüs von Windows. (#275)
- Angeheftete Windows-Befehle aus der Registrierung (z. B. Git Bash Here) oder von Apps wie Windows Terminal, VS Code und Zed werden jetzt sofort beim Öffnen des Menüs angezeigt und lassen sich ausführen, ohne auf das gesamte Windows-Menü zu warten. (#278)
- Ziehen von Favoriten in der Seitenleiste: Ein Favorit nimmt die Form seines jeweiligen Bereichs an – eine Kachel über den Kacheln und eine Zeile über der Liste – und beide Bereiche machen Platz, während er bewegt wird. Solange er eine Kachel ist, zeigt die Liste an, wo er abgelegt werden kann, und solange er eine Zeile ist, zeigen es die Kacheln an. Wird er dort losgelassen, wo ihn nichts aufnimmt, kehrt er an seinen ursprünglichen Platz zurück; auch „Rückgängig“ setzt ihn nach dem Herausziehen wieder dorthin. Ein Klick auf einen Favoriten scrollt die Seitenleiste nicht mehr nach unten zur Ordnerstruktur.
- Eigenschaften ermittelt den belegten Speicherplatz eines Ordners oder Laufwerks deutlich schneller: in einem Durchgang aus dem Suchindex, wenn dieser das Laufwerk erfasst (ein ganzes Laufwerk in deutlich unter einer Sekunde), andernfalls durch ein Durchlaufen mit vier Threads (bei einem ganzen Laufwerk etwa 2.6-mal schneller).
- Wenn der Suchindex ein Laufwerk nicht abdeckt, ermittelt Eigenschaften dessen Belegung über den Indexdienst anhand seiner Dateitabelle, wie WizTree (bei C: sinkt die Zeit von über einer Minute auf Sekunden). Bei einem großen Ordner übernimmt die Dateitabelle einen Durchlauf, der bereits so lange läuft, wie das Lesen der Tabelle auf diesem Laufwerk beim letzten Mal gedauert hat, und das zuerst fertige Ergebnis wird angezeigt; das andere Verfahren wird sofort beendet, sodass ein kleiner Ordner nie auf die Tabelle warten muss. Auf einer Festplatte übergibt der Durchlauf an die Tabelle, statt dass beide gleichzeitig lesen.
- Beim Entpacken eines kennwortgeschützten ZIP-Archivs wird jetzt gemeldet, dass das Archiv kennwortgeschützt ist, statt es als beschädigt zu bezeichnen. (#282)
- In Textfeldern, auch beim Umbenennen, markiert ein Doppelklick ein Wort und ein Dreifachklick alles. (#284)
- In den Einstellungen sind die Schaltflächen „+“ und „Durchsuchen“ zum Hinzufügen eines Programms zu „Öffnen mit“ jetzt bündig zum Textfeld ausgerichtet. (#281)
- Das Vorschaufenster zeigt die Details eines Ordners oder Archivs (Typ, Datumsangaben, Speicherort) weiterhin unterhalb des Inhalts an, statt sie nur bis zum Laden des Inhalts anzuzeigen. (#290)
- Ctrl+Klick auf einen Ordner in der Seitenleiste, auf Start oder in der Adressleiste öffnet ihn in einer neuen Registerkarte im Hintergrund, Ctrl+Shift+Klick wechselt zu ihr; in der Dateiliste, in der Ctrl+Klick Elemente markiert, bewirkt Ctrl+Doppelklick dasselbe. Der Mittelklick funktioniert jetzt auch in der Adressleiste. (#291)
- Ein angehefteter Befehl aus dem eigenen Untermenü einer App unter „Weitere Optionen anzeigen“, z. B. „Hier entpacken“ von NanaZip oder WinRAR, wird jetzt wie andere angeheftete Befehle sofort angezeigt, statt auf das gesamte Windows-Menü zu warten. (#283)
- Wenn „Ordner in Arke öffnen“ aktiviert ist, wird ein von einem anderen Programm geöffnetes Datei-Explorer-Fenster (ein Launcher, der den Papierkorb öffnet, `explorer.exe <folder>`) etwa eine halbe Sekunde nach seinem Erscheinen übernommen, statt bis zu zwei Sekunden lang auf dem Bildschirm zu bleiben. (#285)
- Die Sortierung nach Größe ermittelt die Ordnergrößen von oben nach unten in der Liste, statt in zufälliger Reihenfolge, in der ein langsamer Ordner die übrigen aufhalten konnte.
- Eine auf ein anderes Arke-Fenster gezogene Registerkarte landet in dem Fenster unter dem Zeiger, auch wenn sich Fenster überlappen oder Bildschirme unterschiedliche Skalierungen verwenden; ein von einem anderen Programm verdecktes Fenster nimmt sie nicht mehr an.
- Eigenschaften berücksichtigt `C:\Users\Default` bei der Zählung, statt 0 anzuzeigen, und wenn bei einer Zählung nicht lesbare Profile anderer Personen fehlen (ein Laufwerk, `C:\Users`, das Profil einer anderen Person), wird jetzt „mindestens“ angezeigt. Auf einer HDD werden Ordner in einem Durchgang aus der Dateitabelle des Laufwerks gezählt, statt sie zuerst zu durchlaufen (ein Durchlauf erfolgt nur, wenn die Tabelle sie nicht zählen kann), und Ordner, die die Dateitabelle nicht zählen kann, werden nicht mehr unnötig aus ihr gelesen. „Wohin der Speicherplatz geht“ ist ab dem Öffnen von Eigenschaften sichtbar und wird nach Abschluss der Zählung ausgefüllt, statt erst dann vollständig zu erscheinen.
- Eine beschädigte PDF-Datei kann Arke beim Laden der Miniaturansichten eines Ordners nicht mehr blockieren oder zum Absturz bringen. Das Entpacken eines ZIP-Archivs mit einigen kennwortgeschützten Dateien schlägt jetzt vorab fehl, statt einen halb entpackten Ordner zu hinterlassen. Bei einer Datei mit dem Namen `.gz` wird in der Vorschau ein Name angezeigt, und die Vorschaudetails zeigen das Änderungsdatum einmal statt zweimal.
- Die Menüs von Ordnern in der Seitenleiste und auf Start stimmen jetzt überein: Favoriten (Kacheln, Listenzeilen und Karten auf Start), Ordner in der Ordnerstruktur, Laufwerke und Netzwerkorte haben dieselben Einträge in derselben Reihenfolge, mit „In Terminal öffnen“, „In Windows-Datei-Explorer öffnen“, „Pfad kopieren“ und „Eigenschaften“ für jeden Ordner. Diese Menüs sehen auch wie das der Dateiliste aus: ein Symbol in jeder Zeile, Tastenkürzel rechts (Ctrl+Klick für „In neuer Registerkarte öffnen“) und Trennlinien zwischen den Gruppen. Laufwerksnamen behalten auch abgekürzt ihren Laufwerksbuchstaben, der freie Speicherplatz eines Laufwerks wird in einer QuickInfo angezeigt, und der Bereich „Zu Favoriten hinzufügen“ wird nicht mehr abgeschnitten. Beim Ziehen eines Favoriten zwischen den Kacheln und der Liste wird nur im jeweils anderen Bereich angezeigt, wo er abgelegt werden kann, und die Zielposition bleibt auf dem Weg dorthin unverändert; der verlassene Bereich schließt einfach die Lücke. Die Zeilen der Liste gleiten wie die Kacheln zur Seite, um Platz für ihn zu machen, und das Aufnehmen eines Favoriten bei aus dem sichtbaren Bereich gescrollten Kacheln schiebt die Liste nicht mehr nach unten. Wenn die Seitenleiste zum aktuellen Ordner scrollt, bleibt oben keine Kachelzeile mehr zur Hälfte abgeschnitten.
- Beim Arbeiten in einem Ordner innerhalb eines Favoriten oder eines angehefteten Ordners bleibt die Seitenleiste beim Favoriten, statt nach unten zum Ordner unter „Dieser PC“ zu scrollen (#307). Ein neuer Schalter in den Einstellungen unter „Registerkartenposition“ bei den anderen Seitenleistenoptionen verhindert, dass sich „Dieser PC“ bis zum aktuellen Ordner öffnet (#299).
- Namen, die mit einem Symbol wie `_` oder `(` beginnen, werden wie im Datei-Explorer vor Namen sortiert, die mit einer Ziffer beginnen (#311).
- Angeheftete Befehle von Menüerweiterungen Drittanbieter (z. B. 7-Zip) werden sofort beim Öffnen des Menüs angezeigt, wenn sie zuvor für dieselbe Art von Element angezeigt wurden, statt auf das Laden der Erweiterung zu warten. Ein Befehl, den die Erweiterung diesmal nicht hinzufügt, verschwindet, sobald sie antwortet. Angeheftete Befehle in einem kaskadierenden Menü, das in der Registrierung erstellt wurde (wie es Kontextmenü-Manager tun), warten ebenfalls nicht mehr auf das gesamte Windows-Menü: Sie werden sofort angezeigt und lassen sich unabhängig ausführen, einschließlich solcher, die eine frühere Version dem gesamten Menü überlassen hatte. Ein Befehl merkt sich direkt beim Anheften, woher er stammt, sodass er schon ab dem nächsten Menü schnell angezeigt wird. (#278)
- In einem schmalen Fenster werden die Spalten-Chips unter Einstellungen › Sortierung und Ansicht auf mehrere Zeilen umgebrochen, statt den Titel der Karte auf einen Buchstaben pro Zeile zusammenzudrücken (#313).
- Wechseldatenträger (USB-Laufwerke und -Sticks) werden wie im Datei-Explorer mit ihrem Namen angezeigt, statt mit „Wechseldatenträger“ (#315).
- Bei Registerkarten in der Seitenleiste lässt sich die Trennlinie zwischen den Ordnern und den Registerkarten wie bei den vertikalen Registerkarten von Firefox ziehen, um einem der beiden Bereiche mehr Platz zu geben; Arke merkt sich die Aufteilung, und ein Doppelklick auf die Linie verteilt den Platz wieder automatisch gleichmäßig.
- Beim Ziehen eines Favoriten zwischen den Kacheln und der Liste wechselt er jetzt mit einer leichten Federung weich die Form, Kachel und Zeile sehen jetzt gleich aus, eine zur Liste gezogene und an ihren leeren Platz zurückgeführte Kachel wird wieder zur Kachel, und Listenzeilen wechseln unter einem zwischen ihnen ruhenden Zeiger nicht mehr hin und her die Plätze.
- Die Vorschau rendert keine Bilder mehr, auf die eine SVG-Datei außerhalb ihrer selbst verweist, wenn das Tag ein Namespacepräfix hat; Fehlermeldungen beim Formatieren von Laufwerken wurden übersetzt; ein angehefteter Befehl aus der Registrierung funktioniert weiterhin neben einem kaskadierenden Menü mit einem gleichnamigen Befehl.

## 0.7.3 (2026-11-20)

### Fehlerbehebungen

- Netzwerkordner auf einem Computer, dessen Name nicht aus englischen Buchstaben besteht (z. B. Chinesisch), werden wieder geöffnet, statt „Server wurde nicht gefunden“ zu melden und einen neuen Versuch zu starten. Ein Server, dessen Namen Arke nicht selbst auflösen kann, gilt nicht mehr als nicht erreichbar, bevor Windows versucht hat, ihn zu erreichen. (#262)
- Wenn Ordner in der Liste erweitert sind, werden Elemente beim Ablegen auf einer Datei innerhalb eines erweiterten Ordners in diesem Ordner abgelegt, nicht im übergeordneten Ordner. (#260)
- Das Scrollen mit zwei Fingern auf einem Touchpad funktioniert sofort über einem noch nicht angeklickten Arke-Fenster, statt erst nach einem Klick. (#258)

## 0.7.2 (2026-11-20)

### Fehlerbehebungen

- Wenn ein Netzwerkserver nicht erreichbar ist, wird die Meldung nicht mehr abgeschnitten: Sie nennt jetzt nur noch den Grund, in dem der Server bereits genannt wird.
- „Einstellungsdatei anzeigen“ (Einstellungen › Info) und das Speichern eines Problemberichts als Datei zeigen die Datei jetzt in Arke statt im Datei-Explorer an.
- „Öffnen mit…“ funktioniert unter Windows 10 wieder: Zuvor wurde „Diesem Dateityp ist kein Programm zugeordnet“ anstelle der Liste der Apps angezeigt (#239).
- Das Protokoll füllt sich beim Schließen eines Menüs oder des Fensters „Eigenschaften“ nicht mehr mit harmlosen Fehlern, sodass Problemberichte die relevanten Fehler anzeigen.
- Während ein Ordner geladen wird, zeigt die Leiste unter dem Pfad nicht mehr die Elementanzahl des Ordners an, aus dem gewechselt wurde.
- QuickInfos beginnen nicht mehr unter der Spitze des Mauszeigers, wo der Pfeil einen Teil von ihnen verdeckte; sie werden wie im Datei-Explorer darunter angezeigt. Die QuickInfo der Schaltfläche für die Seitenleiste wird wie die von „Zurück“ und „Weiter“ unter der Schaltfläche angezeigt. (#246)
- Beim Öffnen eines Netzwerkorts, der Windows bereits als nicht erreichbar bekannt ist, erscheint jetzt ein entsprechender Hinweis mit „Wiederholen“; der Ort wird geöffnet, sobald der Server wieder erreichbar ist, statt dass eine Fehlernummer angezeigt wird.

## 0.7.1 (2026-11-19)

### Fehlerbehebungen

- Dropdowns in den Einstellungen öffnen sich wieder direkt unter ihrer Schaltfläche und sind genauso breit wie diese, statt um eine Schaltflächenhöhe tiefer, und sie öffnen sich auf dem richtigen Monitor, wenn die Schaltfläche über zwei Monitore reicht. Das Menü eines Suchfilters ist an seiner Schaltfläche ausgerichtet, und ein Klick auf eine beliebige Stelle dieser Schaltfläche schließt es. Die Ordnermenüs hinter › in der Adressleiste öffnen sich unter der Leiste oder, nahe am unteren Bildschirmrand, darüber. Bei mit der Maus geöffneten Menüs und Dropdowns wird nur die Option unter dem Zeiger hervorgehoben; die Navigation mit den Pfeiltasten beginnt weiterhin bei der aktuellen Option.
- Eine Datei konnte nach dem Öffnen am Zeiger haften bleiben, wenn das Programm, mit dem sie geöffnet wurde, das Loslassen der Maustaste abfing, und jeder weitere Klick sie verschob. Ein Ziehvorgang endet jetzt, sobald die Maustaste nicht mehr gedrückt ist, und Esc bricht ihn immer ab.
- Das Einfügen von in einer Remotedesktopsitzung kopierten Dateien, einer Outlook-Anlage oder einer Datei aus einem ZIP-Ordner funktioniert jetzt, statt zu melden, dass die Zwischenablage keine Dateien enthält. (#221)
- Das Vorschaufenster kann bei breiten Kalkulationstabellen sowie CSV- oder TSV-Dateien jetzt mit Shift+Mausrad, einer seitlichen Wischgeste oder einer Bildlaufleiste am unteren Rand seitlich scrollen, während das normale Scrollen mit dem Rad weiterhin nach oben und unten erfolgt.
- Dateien, deren Typ ein eigenes Symbol hat, wie AutoHotkey-Skripte, werden nicht mehr mit einem winzigen Punkt anstelle des Symbols angezeigt.
- Die vor dem Update angezeigten Versionshinweise verwenden jetzt die Sprache der Benutzeroberfläche, genau wie „Neuigkeiten“ nach dem Update.

## 0.7.0 (2026-11-19)

### Neue Funktionen

- „Weitere Optionen anzeigen“ im leeren Bereich eines Ordners listet jetzt wie im Datei-Explorer „Zugriff gewähren auf“ mit den zugehörigen Einträgen auf, ohne dafür noch etwa 1.5 Sekunden zu warten. Windows-Untermenüs, die erst beim Öffnen gefüllt werden, bleiben erhalten und werden dann gefüllt. (#129)
- Dateien, die aus Programmen hereingezogen werden, ohne dort als Datei auf dem Datenträger vorzuliegen, z. B. Outlook-Anlagen und -nachrichten, Bilder aus einem Browser oder Dateien in einem ZIP-Ordner, werden jetzt in dem Ordner gespeichert, auf dem sie abgelegt werden, mit Fortschrittsanzeige und „Abbrechen“ im Vorgangscenter. (#206)
- Netzwerkfreigaben in der Suche von „Dieser PC“ lassen sich jetzt viel schneller indizieren und durchsuchen: Ordner werden in großen Batches zu mehreren gleichzeitig aufgelistet, ein täglicher erneuter Durchlauf listet nur die Ordner erneut auf, die sich möglicherweise geändert haben, und bei der Suche nach Namen oder Dateiinhalten unterhalb einer indizierten Freigabe werden die Dateien aus dem Index herangezogen, statt die Freigabe zu durchlaufen. Ergebnisse erscheinen, während der erste Durchlauf noch läuft. Snapshots eines NAS werden unabhängig davon übersprungen, wo sie auftauchen, und eine Freigabe, die sowohl als Netzlaufwerk als auch als `\\server\share` geöffnet ist, wird nur einmal indiziert.
- Das Leeren des Papierkorbs und das endgültige Löschen von Elementen daraus erfolgen jetzt als eigener Arke-Vorgang ohne Windows-Dialoge: mit Fortschrittsanzeige und „Abbrechen“ in einem Toast und im Vorgangscenter; nicht löschbare Elemente werden genannt, während die übrigen trotzdem gelöscht werden. Elemente, die Windows als „Element nicht gefunden“ gemeldet hat (Namen, die auf einen Punkt enden, Daten bereits nicht mehr vorhanden), werden jetzt entfernt.
- Eine angeheftete Registerkarte behält ihren Ordner: Wird von ihr aus ein anderer Ordner geöffnet (ein Unterordner, über die Adressleiste oder die Seitenleiste), wird stattdessen daneben eine neue Registerkarte geöffnet, und „Zurück“ führt von dieser wieder zur angehefteten Registerkarte
- Beim Öffnen eines Ordners in einer neuen Registerkarte wird zu der Registerkarte gewechselt, die ihn bereits anzeigt, statt eine zweite zu öffnen. „Eine Registerkarte pro Ordner“ in den Einstellungen deaktiviert dies, und „Registerkarte duplizieren“ erstellt weiterhin eine Kopie
- Über das Kontextmenü einer Registerkarte lässt sich ihr Ordner an die Seitenleiste anheften oder wieder von ihr lösen, falls er bereits dort angeheftet ist
- Eine Einstellung dafür, was Ctrl+T bewirkt: das Eingabefeld „Zu Ordner wechseln“, eine neue Registerkarte mit „Start“ oder eine neue Registerkarte für den aktuellen Ordner (#90)
- Rechtsklick auf die Schaltfläche „Zurück“ oder „Vorwärts“, um die Ordner davor oder danach aufzulisten und durch Auswahl direkt dorthin zu wechseln (#152)
- Netzlaufwerke, kürzlich verwendete Netzwerkorte und gespeicherte Remote-Speicherorte können umbenannt werden: Rechtsklick auf einen Eintrag in der Seitenleiste oder unter „Start“ und „Umbenennen“ wählen (oder F2 drücken, während er geöffnet ist). Der Name wird nur in Arke gespeichert, sodass die Laufwerksbezeichnung von Windows nie geändert wird. Er wird in der Seitenleiste, unter „Start“, in der Pfadleiste, in Registerkarten- und Fenstertiteln sowie im Suchbereich angezeigt. Durch Leerlassen des Namens wird der Standardname wiederhergestellt.
- Textfelder haben jetzt ein Kontextmenü mit „Rückgängig“, „Ausschneiden“, „Kopieren“, „Einfügen“, „Löschen“ und „Alles auswählen“, sowohl im Feld beim Umbenennen als auch beim Bearbeiten der Adresse. Ctrl+Z macht Eingaben in einem Textfeld rückgängig.
- Einzelfenstermodus, standardmäßig aktiviert: Ordner aus anderen Apps, Win+E und ein erneuter Start von Arke werden als Registerkarte im zuletzt verwendeten Fenster geöffnet („In neuem Fenster öffnen“ öffnet weiterhin eines). „Letzte Registerkarten“ merkt sich jetzt alle geöffneten Fenster, nicht nur das zuletzt geschlossene, und stellt sie alle wieder her.
- Die Pfadleiste füllt jetzt die Titelzeile bis zum Suchfeld aus: Ein Klick auf ihren leeren Bereich ermöglicht die Eingabe eines Pfads, Ziehen bewegt das Fenster und ein Doppelklick maximiert es. Das Suchfeld wächst bei langen Texten mit, statt sie abzuschneiden, und bei geöffnetem Vorschaufenster ist die Lücke davor bündig mit der Trennlinie der Vorschau. (#120)
- Updates werden jetzt still im Hintergrund heruntergeladen und beim nächsten Neustart von Arke installiert: beim Beenden von Arke, beim Neustart von Windows oder nach einer halben Stunde im Hintergrund ohne geöffnetes Fenster. Statt eines Pop-ups zeigt der Eintrag „Einstellungen“ in der Seitenleiste „Zum Aktualisieren neu starten“. Während Dateien kopiert werden, wird nichts installiert, und über eine getaktete Verbindung wird nichts heruntergeladen.
- In den Einstellungen wurde unter „Darstellung“ eine Skalierung der Benutzeroberfläche (80% bis 150%) hinzugefügt; die Seitenleiste lässt sich durch Ziehen ihres rechten Rands in der Größe ändern (Doppelklick auf den Rand setzt sie zurück). (#204)
- Ctrl+Shift+P öffnet eine Befehlspalette: beliebige Arke-Befehle nach Namen suchen, ihre Tastenkürzel ansehen und sie mit Enter ausführen (die Eingabe von > im Ctrl+T-Feld bewirkt dasselbe). Die Einstellungen haben eine neue Seite „Tastenkürzel“, auf der sich eigene Tastenkürzel für Befehle aufnehmen, bei Konflikten die Zuweisung mit dem Befehl tauschen, der das Kürzel bereits verwendet, und einzelne oder alle zurücksetzen lassen.
- Menüs öffnen sich jetzt wie Windows-Menüs in eigenen Fenstern: Kontextmenüs und ihre Untermenüs, die Registerkarten-, Seitenleisten- und Verlaufsmenüs, das Bearbeitungsmenü von Textfeldern, das Ordnermenü der Adressleiste, das Papierkorbmenü und die Dropdownmenüs in den Einstellungen. In der Nähe des Fensterrands werden sie nicht mehr gestaucht und können über ihn hinaus bis zum Bildschirmrand reichen. Ein Untermenü, das rechts nicht passt, öffnet sich links von seinem eigenen Menü, statt über alle geöffneten Menüs hinauszuspringen.
- Die Eigenschaften werden jetzt in einem eigenen breiten Arke-Fenster angezeigt (Alt+Enter oder „Eigenschaften“ in den Menüs): oben ein Bild oder Symbol mit Schnellaktionen, darunter zwei Spalten mit Karten für allgemeine Angaben, Zeitangaben, Attribute und Sicherheit (Zulassen, SHA-256 bei Bedarf) sowie bei Ordnern, Laufwerken und mehreren Elementen ein Balken, der die Speicherplatzbelegung anzeigt. Schmale Fenster verwenden stattdessen eine Spalte. Alle Änderungen werden sofort übernommen, und eine Schaltfläche öffnet die Windows-eigenen Eigenschaften für alles Weitere.
- Eine Registerkarte lässt sich aus der Registerkartenliste oder der Registerkartenleiste ziehen, um sie am Ablegeort in einem neuen Fenster mit ihrer geteilten Ansicht und ihrem Zurück/Vorwärts-Verlauf zu öffnen. Beim Ablegen auf einem anderen Arke-Fenster wird sie dorthin verschoben. Funktioniert auch bei aktiviertem Einzelfenstermodus.
- Dateien und Ordner lassen sich auf eine Registerkarte in der Seitenleiste oder der Registerkartenleiste ziehen: Nach kurzem Verweilen wechselt die Registerkarte in den Vordergrund, und beim Ablegen werden sie mit denselben Tasten und derselben Ablegebeschriftung wie beim Ablegen auf einem Ordner in den Ordner der Registerkarte verschoben oder kopiert. (#32)
- Ordner können jetzt zu den Favoriten der Seitenleiste hinzugefügt werden: über „Zu Favoriten hinzufügen“ im Kontextmenü eines Ordners oder einer Registerkarte (zuerst die Kacheln, dann die Liste darunter) oder durch Ziehen einer Registerkarte oder eines Ordners aus Arke oder dem Datei-Explorer auf die Kacheln oder die Liste, wobei eine Markierung die Einfügeposition anzeigt. Die Liste unter den Kacheln heißt jetzt „Favoriten“, und „Anheften“ gilt nur für Registerkarten.
- Neue obere Leiste: Das Suchfeld sitzt zentriert in der Titelzeile und durchsucht den aktiven Bereich, und jeder Bereich hat eine eigene Zeile mit „Nach oben“, seiner Pfadleiste, seinem Filter und seinen Ansichtsschaltflächen. In der geteilten Ansicht hat jede Seite einen eigenen Filter, der dort als gefüllter Chip angezeigt wird, und in einem schmalen Bereich werden die Schaltflächen der Auswahl in einem „⋯“-Menü zusammengefasst. Bei oben angeordneten Registerkarten bleibt die Titelzeile oben und die Registerkarten liegen darunter, wie in VS Code. (#216)

### Fehlerbehebungen

- Der aktive Bereich einer geteilten Ansicht wird durch einen dünnen Akzentrahmen statt einer Einfärbung markiert, die Bereichszeile wiederholt die Filterabfrage nicht mehr, und ein schmales Suchfeld zeigt einen kurzen Platzhaltertext.
- Die Sortierung nach „Typ“ folgt jetzt wie im Datei-Explorer dem in der Spalte angezeigten Typnamen statt der Erweiterung. Typen, für die Arke keinen Namen hat, zeigen den unter Windows verwendeten Namen (z. B. „AutoCAD Drawing“). Dateien, deren registriertes Symbol die Datei selbst ist, zeigen jetzt dieses an.
- Während das Vorschaubild eines Videos geladen wird, zeigen das Vorschaufenster und Quick Look jetzt denselben pulsierenden Bildplatzhalter wie bei Bildern anstelle von textähnlichen Balken.
- Der Fenstertitel folgt jetzt der aktiven Registerkarte: Beim Zurückwechseln zu einer Registerkarte bleibt nicht mehr der Ordnername der anderen Registerkarte im Titel und in der Taskleiste stehen.
- Die Sortierung nach Größe ordnet die Liste nicht mehr ständig neu, während die Ordnergrößen berechnet werden: Die Zeilen bleiben an ihrem Platz, und die Liste wird einmalig neu geordnet, sobald alle Größen bekannt sind.
- Die Einstellungen werden nicht mehr auf die Standardwerte zurückgesetzt, wenn die Einstellungsdatei langsam gelesen wird (z. B. `%APPDATA%` auf einem Netzlaufwerk) und zwischenzeitlich ein Ordner geöffnet wurde. Fenster auf einem zweiten Bildschirm werden beim erneuten Öffnen wieder dort statt auf dem Hauptbildschirm geöffnet.
- Beim Öffnen eines gespeicherten Arbeitsbereichs wird keine zweite Kopie einer angehefteten Registerkarte mehr geöffnet, wenn sich die Schreibweise des Ordners unterscheidet (abweichende Groß-/Kleinschreibung oder ein umgekehrter Schrägstrich am Ende).
- Die Einstellung „Ordner in Arke öffnen“ weist jetzt darauf hin, dass durch sie auch „In Ordner anzeigen“ in anderen Programmen (Browsern, Editoren) Arke öffnet. (#215)
- Textfelder unterstützen jetzt die wortweise Bearbeitung mit Ctrl: Ctrl+Left/Right bewegt die Einfügemarke, Ctrl+Shift+Left/Right markiert wortweise, Ctrl+Backspace/Delete löscht wortweise, und Shift+Home/End markiert bis zum jeweiligen Ende. In einem Pfad gilt jeder Ordnername als Wort. (#219)
- Der Rahmen der Kachel des aktuellen Ordners in der Seitenleiste wird am Rand nicht mehr abgeschnitten. (#220)
- Bricht das Entpacken eines Archivs zwischendurch ab, bleibt keine beschädigte Kopie der Datei zurück, bei der es abgebrochen wurde. Unter Windows 10 kam dies bei RAR-Archiven vor, die das Windows-eigene Lesemodul nicht vollständig decodieren kann; Arke weist jetzt stattdessen darauf hin. Beim Abbrechen eines Entpackvorgangs wird auch die Datei entfernt, an der gerade geschrieben wurde. (#229)
- Unter „Einstellungen“ › „Darstellung“ sind die Skalierung der Benutzeroberfläche und die Listendichte jetzt zwei beschriftete Zeilen in ihrer Karte statt zweier unbeschrifteter Dropdowns nebeneinander. (#230)
- Bei oben angeordneten Registerkarten lässt sich jetzt seitlich scrollen, wenn nicht alle hineinpassen (auch mit dem Mausrad), und die aktive Registerkarte wird in den sichtbaren Bereich gescrollt, statt die letzten abzuschneiden und unerreichbar zu machen.

## 0.6.2 (2026-11-18)

### Fehlerbehebungen

- Dateien von Typen, für die Arke kein eigenes Symbol hat, z. B. CAD-Zeichnungen (.dwg), zeigen wie im Datei-Explorer das Symbol des für sie registrierten Programms an, auch auf Netzwerkfreigaben
- Netzlaufwerke erhalten wie im Datei-Explorer den Namen „share (\\server)“ oder die eigene Bezeichnung, statt alle „Netzlaufwerk“ zu heißen.
- Das Symbol der Schaltfläche für Dateivorgänge wurde in ein Verlaufssymbol geändert, damit es nicht mehr wie ein ausstehendes Häkchen aussieht
- „Öffnen mit…“ öffnet jetzt wie der Datei-Explorer den Dialog „Andere App auswählen“, sodass sich „Immer“ wählen lässt, um diesen Dateityp weiterhin mit der App zu öffnen
- Zu lange Ordnernamen werden in der Adressleiste mit Auslassungspunkten abgeschnitten, statt in die danebenliegende Titelleiste hineinzulaufen.
- Beim Ziehen von Dateien aus einem Ordner in Chat-Apps wie WeChat werden dieselben Shell-Daten übergeben wie beim Ziehen aus dem Datei-Explorer: der Ordner und seine Elemente statt vollständiger Pfade unter dem Desktop.
- Die Einstellungen bieten jetzt „Leertaste öffnet QuickLook“ an, sobald QuickLook läuft, einschließlich portabler und Microsoft-Store-Versionen, und erkennen eine QuickLook-Installation in einem bei der Einrichtung ausgewählten Ordner.
- Das Ziehen einer Datei aus einem Arke-Fenster hinter einem anderen Programm holt Arke nicht mehr in den Vordergrund, sodass ein maximiertes Arke nicht das Chatfenster verdeckt, in dem die Datei abgelegt wird. Wie im Datei-Explorer wird Arke durch einen Klick in das Fenster in den Vordergrund geholt.
- Bei Bildern, die aus Arke in der Fotos-App geöffnet werden, kann mit den Pfeiltasten in der Arke-Sortierreihenfolge zum vorherigen und nächsten Bild des Ordners gewechselt werden, wie beim Öffnen aus dem Datei-Explorer.

## 0.6.1 (2026-11-18)

### Fehlerbehebungen

- Ein über „Weitere Optionen anzeigen“ oben im Kontextmenü angehefteter Befehl erscheint jetzt sofort, statt auf jede Erweiterung im Windows-Menü zu warten: Die zugehörige Erweiterung wird separat ausgelesen. Das erste Menü nach dem Anheften ermittelt, welche Erweiterung dies ist. Wie lange jede Erweiterung braucht, wird zur Suche nach langsamen Erweiterungen in das Protokoll geschrieben. (#129)
- Der Hintergrundprozess, der das Windows-Kontextmenü ausliest, wird nach 100 Menüs ersetzt, sodass sich Threads, die einige Windows-Erweiterungen bei jedem Menü hinterlassen (Arbeitsordner), bei tagelangem Arke-Betrieb nicht mehr ansammeln.
- Zugeordnete Netzlaufwerke, die Windows nach einem Neustart nicht wieder verbunden hatte, lassen sich wieder wie im Datei-Explorer öffnen.
- Ist „Neue Fenster öffnen in“ auf „Letzte Registerkarten“ eingestellt, wird ein bei bereits laufendem Arke geöffnetes Fenster mit „Start“ statt mit dem Benutzerordner geöffnet. (#178)
- Der Aufbau des Suchindex benötigt in der Spitze weniger Arbeitsspeicher, und für Änderungen vorgehaltener Speicher wird nach deren Übernahme in den Index freigegeben.
- Die Updateprüfung funktioniert auch dort, wo sich viele Personen eine Adresse teilen (Schule, Büro, Café): Ist das GitHub-Limit für die API ausgeschöpft, liest Arke stattdessen den Feed der Releases-Seite. (#183)
- Befehle, die Apps nur dem Menü des leeren Bereichs eines Ordners hinzufügen, wie „Search Everything...“ von Everything, werden wieder ausgeführt, statt zu melden, dass keine App zugeordnet ist. (#184)

## 0.6.0 (2026-11-17)

### Neue Funktionen

- Die Seitenleiste lässt sich mit Ctrl+B oder der Schaltfläche an ihrem oberen Rand zu einer schmalen Symbolspalte reduzieren: Start, Schnellzugriff, die angehefteten Ordner, der Papierkorb und die Ablage, die Laufwerke (als C:, D:...), Zurück und Vorwärts, die vertikalen Registerkarten und die Einstellungen bleiben einen Klick entfernt; ihre Namen werden beim Daraufzeigen angezeigt. Ruht der Zeiger auf der Spalte, öffnet sich die vollständige Seitenleiste über dem Inhalt, bis er wieder wegbewegt wird. Ein Rechtsklick auf die Spalte deaktiviert dies. Arke merkt sich den zuletzt gewählten Zustand. (#91) (#122)
- Zum Umbenennen den Namen des ausgewählten Elements erneut anklicken (kein Doppelklick), wie im Datei-Explorer. (#89)
- Videos zeigen in den Symbolansichten ein Einzelbild als Miniaturansicht, dasselbe Bild wie im Datei-Explorer (von Windows, sodass Formate genauso funktionieren wie dort). Sie wird in einem separaten Hintergrundprozess erstellt, sodass ein beschädigtes Video oder ein fehlerhafter Codec Arke weder verlangsamen noch zum Absturz bringen kann. (#36)
- Miniaturansichten werden im Arbeitsspeicher und auf dem Datenträger klein und komprimiert vorgehalten, sodass ein Ordner mit bereits angesehenen Bildern sofort gefüllt wird, auch nach einem Neustart von Arke, und beim Zurückscrollen kein Flackern auftritt. Große Ordner benötigen deutlich weniger Arbeitsspeicher: Das Scrollen durch 3,000 Bilder benötigt jetzt etwa halb so viel wie zuvor. Unter Einstellungen › Dateien und Ordner wird neben „Miniaturansichten anzeigen“ die Größe des Caches angezeigt, mit einer Schaltfläche zum Leeren. (#95)
- Das Vorschaufenster zeigt Name, Typ und Datumsangaben einer Datei vollständig an, umbricht die Angaben in einem schmalen Fenster, statt sie abzuschneiden, und listet außerdem Größe und Erstellungsdatum auf. In Quick Look (Space) wird ein für die Titelleiste zu langer Name beim Daraufzeigen vollständig angezeigt.
- In Quick Look (Space) lassen sich mit Ctrl+wheel (oder Ctrl+= und Ctrl+-, Ctrl+0 für 100%) Text, Markdown, Word-Dokumente, Tabellen, Folien, Archiv- und Ordnerlisten sowie PDF-Seiten vergrößern und verkleinern; der Zoom bleibt beim Wechsel zwischen Elementen erhalten. Bei einer PDF-Datei oder Präsentation blättert das Mausrad durch die Seiten, wobei bei einer vergrößerten Seite zuerst bis zu deren Ende gescrollt wird. Bilder lassen sich weiterhin mit dem Mausrad zoomen.
- Wenn QuickLook installiert ist, bieten die Einstellungen neben dem Schalter für das Vorschaufenster „Leertaste öffnet QuickLook“ an: Die Leertaste zeigt dann eine Vorschau des Elements in QuickLook statt in der Quick-Look-Ansicht von Arke, und ein erneutes Drücken der Leertaste schließt sie.
- Spalten der Spaltenansicht lassen sich in der Größe ändern: Die Trennlinie am rechten Rand einer Spalte ziehen oder darauf doppelklicken, um die Spaltenbreite an den längsten Namen anzupassen. Die Breiten werden für jeden Ordner gespeichert, und Namen, die in einer schmalen Spalte abgeschnitten werden, erscheinen beim Daraufzeigen vollständig.
- Das Vorschaufenster ermöglicht das Scrollen durch alle Seiten einer PDF-Datei und listet alle Folien einer PowerPoint-Datei auf, nicht nur die erste.
- In einer geteilten Registerkarte enthält das Kontextmenü für Dateien und Ordner „In den anderen Bereich kopieren“ (Alt+C) und „In den anderen Bereich verschieben“ (Alt+M).

### Fehlerbehebungen

- Der Berichtstext in „Problem melden“ lässt sich mit dem Mausrad vor der Seite scrollen und zeigt eine Bildlaufleiste.
- Die Spalten der Detailansicht passen wieder neben das Vorschaufenster: Die Spalte „Name“ wird schmaler, um Platz für die anderen Spalten zu schaffen, sodass die letzte Spalte nicht mehr am Rand des Vorschaufensters abgeschnitten wird.
- Beim Ziehen von Dateien auf ein Fenster, das über Arke liegt, etwa eine Launcher-Symbolleiste oder ein stets im Vordergrund gehaltenes Fenster, werden sie jetzt dort abgelegt, statt in den darunterliegenden Ordner in Arke verschoben zu werden. (#128)
- Beim Durchsuchen einer Netzwerkadresse werden die Snapshot-, Papierkorb- und Miniaturansichtsordner eines NAS (wie `#snapshot`, `#recycle` und `@eaDir` von Synology) nicht mehr durchlaufen, und die Suche stoppt bei 2 Millionen Elementen. Auf einer Freigabe mit Snapshots konnte die Indizierung stundenlang dauern, einen CPU-Kern auslasten und den Speicherbedarf von Arke ständig erhöhen.
- Arke bleibt ruhig, solange sich nichts ändert: Im Leerlauf, minimiert oder nur im Infobereich zeichnet es nicht mehr bei jeder Bildschirmaktualisierung neu (zuvor wurde es über tausendmal pro Sekunde aufgeweckt). Ist kein Fenster geöffnet, gibt Arke außerdem den Speicher für Miniaturansichten frei und läuft mit Hintergrundpriorität; das Zeichnen des Fortschrittsrings für Dateivorgänge ist weniger aufwendig.
- Das Verschieben von Tausenden einzelner Dateien in den Papierkorb auf einmal ist deutlich schneller, und „Abbrechen“ stoppt den Vorgang jetzt.
- Auch das Neuerstellen des Suchindex wartet, solange der Windows-Energiesparmodus eingeschaltet ist, auch im Netzbetrieb, und reagiert auf dessen Ein- und Ausschalten.
- Miniaturansichten großer Fotos benötigen deutlich weniger Arbeitsspeicher: JPEGs werden in reduzierter Größe decodiert, und große Bilder werden einzeln nacheinander decodiert.
- Der Hilfsprozess hinter „Weitere Optionen“ wird im Leerlauf nicht mehr 33-mal pro Sekunde aufgeweckt.
- Die Suche in „Dieser PC“ indiziert ein subst-Laufwerk oder einen zweiten Buchstaben für dasselbe Laufwerk nicht mehr ein zweites Mal.
- Wenn sich viele Dateien ändern, arbeitet der Suchindex die Änderungen ein, statt das gesamte Laufwerk erneut einzulesen, was auf einem ausgelasteten Laufwerk zuvor etwa jede Stunde zig Sekunden dauerte. Das Protokoll gibt jetzt an, warum jeder vollständige Neuaufbau erfolgt.
- Der Suchindex speichert seinen Fortschritt seltener und reduziert seine Schreibzugriffe auf ausgelasteten Laufwerken auf etwa ein Viertel.
- Der Indizierungsdienst im Hintergrund wartet auf Änderungen, statt alle 300 ms zu prüfen, und läuft im Effizienzmodus mit niedriger Arbeitsspeicherpriorität.
- Die Eingabe in der Suche von „Dieser PC“ startet nicht mehr bei jedem Tastendruck einen Thread pro CPU-Kern, und eine durch weitere Eingaben überholte Abfrage wird gestoppt, statt bis zum Ende zu laufen.
- Ordner, die auf einmal Tausende neuer Dateien erhalten, etwa beim Entpacken eines Archivs, zeigen diese jetzt an, statt die alte Liste beizubehalten.
- Ordnergrößen benötigen deutlich weniger CPU-Leistung: Es werden nur sichtbare Ordner gemessen, beim Zurückgehen oder beim Wechsel in einen Unterordner werden zuletzt ermittelte Ergebnisse wiederverwendet, und es werden höchstens zwei Ordner gleichzeitig gemessen.
- Geöffnete Registerkarten werden nicht mehr jeweils 20-mal pro Sekunde aufgeweckt, um ihren Ordner zu überwachen.
- Große Ordner verarbeiten viele Änderungen auf einmal, ohne den gesamten Ordner erneut aufzulisten.
- Unter Einstellungen › Suche gibt es keine Einstellung mehr für die Größe des Änderungsjournals: Windows kann das Journal eines Laufwerks vergrößern, aber nie wieder verkleinern, und Arke benötigt kein größeres. Wurde es vergrößert, erklärt docs/change-journal.md, wie sich dies rückgängig machen lässt. (#150)
- Unter Einstellungen › Suche scrollt das Mausrad jetzt auch dann die Seite, wenn sich der Zeiger über den ausgegrauten Abschnitten befindet, die angezeigt werden, wenn die PC-weite Suche deaktiviert ist.
- Die Suche findet keine Dateien mehr aus einem Ordner, der gelöscht und neu erstellt oder durch einen anderen Ordner mit demselben Namen ersetzt wurde (wie es Buildtools und App-Updater tun).
- Die Suche verpasst keine Änderungen mehr, wenn die Ordnerüberwachung kurz nach einem Neuaufbau überläuft oder der Suchdienst während der Indexaktualisierung seine Position verliert: Der Neuaufbau wird jetzt nachgeholt, statt übersprungen zu werden. Wird das Änderungsjournal wiederholt gelöscht (einige Bereinigungstools tun dies), erfolgen Neuaufbauten in größeren Abständen.
- Wurde der Suchdienst von einer früheren Version von Arke installiert, wird unter Einstellungen › Suche eine Aktualisierung angeboten: Arke-Updates ersetzen die eigene Kopie des Dienstes nicht, sodass weiterhin die alte Version ausgeführt wurde.
- In einem niedrigen Fenster erhält die Vorschau im Vorschaubereich weniger Höhe, damit der Name und die Details der Datei im Fenster bleiben und nicht unten abgeschnitten werden.
- Beim Zurückwechseln zu einem nach Größe sortierten Ordner bleibt der Ordner, aus dem zurückgewechselt wurde, an seiner Position, während seine Größe neu berechnet wird, statt ans Ende verschoben zu werden. (#161)
- Die Aktualisierung des Suchdienstes über die Einstellungen schlägt nicht mehr mit „Datei wird verwendet“ fehl, während der Dienst ausgeführt wird.
- Die Seitenleiste gleitet beim Ein- und Ausklappen mit Ctrl+B, und eine am unteren Rand der Orte oder Registerkarten der Seitenleiste abgeschnittene Zeile wird abgeblendet, um weitere Inhalte darunter anzudeuten.
- Feinschliff für die neuen Funktionen in 0.6: Die über dem Inhalt geöffnete Seitenleiste gleitet herein und blendet aus und bleibt geöffnet, wenn der Zeiger direkt zurückkehrt; eine schnelle Mausbewegung in die obere rechte Ecke eines maximierten Fensters lässt „Schließen“ aufleuchten; Videos zeigen im Vorschaubereich und in Quick Look ein Einzelbild; in einem niedrigen Fenster passen PDF-Seiten in die Vorschau, und die Details erhalten eine Bildlaufleiste; PDF-Seiten pulsieren, während sie noch gerendert werden; die übergeordnete Spalte der Spaltenansicht drängt die aktuelle in einem kleineren Fenster nicht mehr hinaus; und die Zeile „Weitere Elemente“ folgt der Zoomstufe von Quick Look.
- Beim Verschieben von Elementen in den Papierkorb wird nicht mehr eine höhere Anzahl verarbeiteter Elemente angezeigt, als ausgewählt waren. Wenn in einem Ordner eine Datei verwendet wurde oder Windows wegen des endgültigen Löschens nachfragte, konnte der Zähler über die Auswahl hinausgehen.
- Viele geöffnete vertikale Registerkarten stauchen die Orte der Seitenleiste (Dieser PC, Netzwerk) nicht mehr: Zuerst gibt die Registerkartenliste bis auf drei Registerkarten nach und kann gescrollt werden. Erst wenn das Fenster dafür zu niedrig ist, werden auch die Orte verkleinert.
- Beim Ein- und Ausklappen der Seitenleiste wird während des Gleitens zwischen der vollständigen Seitenleiste und der Symbolspalte überblendet, statt erst am Ende umzuschalten.
- Diskettenlaufwerke (A: und USB-Diskettenlaufwerke) werden wie im Datei-Explorer mit oder ohne eingelegte Diskette unter „Dieser PC“ und auf „Start“ aufgeführt und nie nur zur Anzeige der Liste ausgelesen. Wechseldatenträger, die wegen einer fehlenden Diskette ausgelassen werden, werden jetzt im Protokoll vermerkt. (#125)
- Aus 7-Zip, NanaZip und anderen Archivmanagern hereingezogene Dateien kommen an: Arke fordert sie beim Ablegen erneut von der Quelle an – zu diesem Zeitpunkt extrahiert eine solche App sie – und übernimmt sie, bevor die App ihre temporären Kopien löscht. (#168)
- Die Vorschau eines Archivs listet jeden Ordner wie der Datei-Explorer direkt vor seinem Inhalt auf, Ordner vor Dateien und Namen der Reihe nach; auch Ordner, die nur in Pfaden des Archivs genannt werden, werden aufgeführt.
- Bei maximiertem Fenster werden die obere rechte Ecke des Bildschirms und die obere Kante über den Fensterschaltflächen jetzt diesen Schaltflächen zugeordnet, sodass sich Arke wie in anderen Windows-Apps schließen lässt, indem die Maus schnell in die Ecke bewegt und geklickt wird.
- Kontextmenüs und Untermenüs öffnen sich schneller: Sie blenden kurz an Ort und Stelle ein, statt hereinzugleiten.

## 0.5.2 (2026-11-16)

### Fehlerbehebungen

- Deutlich geringerer Speicherverbrauch bei integrierter Grafik: Ein maximiertes Fenster hält nicht mehr etwa 70 MB an Zeichenpuffern vor, die es nur selten benötigt.
- Dieser PC führt Cloudordner so auf wie der Navigationsbereich des Datei-Explorers: Ein Anbieter, der für jeden synchronisierten Ordner einen Synchronisierungsstamm registriert (wie Nutstore), zeigt nur den Ordner an, den er dort anheftet. (#93)
- Das Schließen von Einstellungen, Start oder einer anderen Seite, die in einer eigenen Registerkarte geöffnet wurde, führt zurück zur Registerkarte, von der aus sie geöffnet wurde, nicht zur benachbarten.
- Ein Filtermenü im Suchbereich (Typ, Größe, Änderungsdatum) schließt sich jetzt bei einem Klick auf eine beliebige Stelle außerhalb, auch auf eine leere Stelle im Suchbereich.
- Dateien, die aus Arke herausgezogen werden, enthalten jetzt dieselbe Elementliste wie Ziehvorgänge aus dem Datei-Explorer, sodass Apps, die nur diese auslesen (z. B. Verknüpfungen in Launcher-Symbolleisten), sie erhalten. (#109)
- Ein Kontextmenü oder Untermenü (z. B. „Weitere Optionen“), das höher als das Fenster ist, wird nicht mehr abgeschnitten: Es bleibt im Fenster und lässt sich scrollen, und die Pfeiltasten scrollen zum hervorgehobenen Element. (#114)
- „Problem melden“ öffnet das Fehlerformular von GitHub, in das Version, Windows-Build, Einstellungen und die neuesten Protokollzeilen bereits eingetragen sind, sodass nichts mehr eingefügt werden muss. Eine neue Schaltfläche „Protokolldatei anzeigen“ öffnet das Protokoll selbst.
- Arke öffnet sich jetzt immer an dem unter Einstellungen › Start festgelegten Ort (Start, letzter Speicherort oder letzte Registerkarten). Beim Start ohne Ordner konnte Arke im Benutzerordner bleiben, wenn die Einstellungen schneller oder langsamer als üblich gelesen wurden. (#116)

## 0.5.1 (2026-11-16)

### Fehlerbehebungen

- Ctrl+W schließt bei der letzten Registerkarte wie im Datei-Explorer das Fenster, statt zuerst Start anzuzeigen. Ein Fenster, das auf Start geschlossen wurde, wird beim Wiederherstellen seiner Registerkarten wieder mit Start geöffnet. (#98)
- Nach einer Selbstaktualisierung öffnet sich Arke mit den zuvor geöffneten Registerkarten erneut.
- Auf Start, unter Einstellungen, im Papierkorb und unter „Neuigkeiten“ funktionieren Ctrl+K, Ctrl+F, Ctrl+Shift+F, Ctrl+L, Alt+Up und Alt+Left/Right: Die Seite macht Platz (eine nur für sie geöffnete Registerkarte wird geschlossen), und die Tastenkombination gilt für den Ordner. (#77)
- Enter öffnet einen Ordner in den Suchergebnissen und setzt den Cursor in die Liste, statt das Suchfeld mit geöffneten Optionen fokussiert zu lassen. (#76)
- Ein langer Dateiname macht das Kontextmenü nicht mehr sehr breit: „Komprimieren in“ und „Extrahieren in“ kürzen ihn in der Mitte und behalten die Erweiterung bei. (#87)
- Der Bereich mit den Suchoptionen ist aufgeräumter: Alles ist an einer Kante ausgerichtet, die Abschnitte für Suchbereich und Filter sind voneinander abgesetzt, und „Dateiinhalte durchsuchen“ ist dezenter und eindeutig als deaktiviert erkennbar, wenn es nicht verwendet werden kann.
- Wenn Start oder Einstellungen geöffnet sind, markiert die Seitenleiste nicht mehr zusätzlich den darunterliegenden Ordner als aktuellen Speicherort, und ein Klick auf diesen Ordner in der Seitenleiste öffnet ihn jetzt. (#98)

## 0.5.0 (2026-11-15)

### Neue Funktionen

- Markdown-Vorschauen sehen jetzt aus wie eine README-Datei auf GitHub: Fettdruck, Kursivdruck, Code und Links (Ctrl+Klick zum Öffnen), Überschriften, verschachtelte Listen und Aufgabenlisten, Zitate, Tabellen und hervorgehobene Codeblöcke. In Quick Look werden Markdown- und Word-Dokumente auf einer Seite dargestellt. Der Vorschaubereich zeigt unter dem Namen den Typ und die Größe des Elements, Schaltflächen zum Öffnen, zum Auswählen der App, zum Kopieren des Pfads und zum Anzeigen der Eigenschaften sowie die übrigen Details darunter, jeweils mit einem Symbol; lange Speicherorte werden umbrochen. QuickInfos sind dezenter.
- Das dunkle Design ist ruhiger: ein fast schwarzer Hintergrund und weicherer Text, auch bei aktiviertem Mica. Ausgewählte Zeilen heben sich bei jeder Akzentfarbe gleichermaßen ab.
- Mit zwei Fingern auf einem Präzisionstouchpad nach links oder rechts wischen, um wie in einem Browser zurück und vorwärts zu navigieren. Das seitliche Kippen des Mausrads löst dies nicht aus, und unter Einstellungen › Dateien und Ordner lässt sich dies deaktivieren. (#70)
- Einstellungen › Darstellung › Design enthält neben dem neuen, fast schwarzen „Dunkel“ auch „Dunkelgrau“, das dunkle Design von Arke 0.4.

### Fehlerbehebungen

- Ein Klick in das Umbenennungsfeld bewegt jetzt die Einfügemarke, statt die Umbenennung zu beenden, und ein Doppelklick dort öffnet die Datei nicht mehr. (#69)
- Text- und CSV-Vorschauen bleiben nicht mehr leer, wenn die Datei Zeilen mit einem einzelnen CR umbricht (wie alte Excel-Exporte vom Mac) oder Seitenvorschubzeichen, vertikale Tabulatoren oder NEL-Zeichen enthält. Diese Zeichen beginnen jetzt eine neue Zeile.
- Das Ablehnen der Windows-Genehmigungsaufforderung beim Aktualisieren einer für alle Benutzer installierten Version von Arke schließt Arke nicht mehr. Arke bleibt geöffnet, der Aktualisierungshinweis meldet, dass die Aktualisierung nicht stattgefunden hat, und bietet „Erneut versuchen“ an, und unter Einstellungen › Info wird „Nicht aktualisiert“ angezeigt.
- Win+E öffnet Arke jetzt genauso wie beim direkten Start und berücksichtigt die Einstellung „Neue Fenster öffnen mit“ (die zuletzt geöffneten Registerkarten, wenn diese Option ausgewählt ist), statt immer Start zu öffnen. (#73)
- Ein seltener Absturz wurde behoben: Änderte sich der Text in einem Textfeld während einer Auswahl mit der Maus (z. B. wenn die Pfadleiste während des Ziehens mit der Tab-Taste vervollständigt wurde), konnte der nächste Tastendruck Arke schließen.
- Markdown-Vorschauen bleiben bei Dateien, die mit reinen CR-Zeilenumbrüchen gespeichert wurden, nicht mehr leer, und ein Absatz mit Seitenvorschubzeichen verschwindet nicht mehr.
- Die PC-weite Suche listet seit der Indizierung hinzugefügte Dateien bei gleich guter Übereinstimmung in fester Reihenfolge auf, sodass dieselben Ergebnisse oben bleiben.
- Bei geringer Fensterhöhe verschwindet die vertikale Registerkartenliste nicht mehr unterhalb der Orte in der Seitenleiste: Beide Bereiche lassen sich unabhängig voneinander scrollen, und mindestens drei Registerkarten bleiben sichtbar.
- Zurück führt aus einem über Start geöffneten Ordner jetzt wie in einem Browser wieder zu Start, und auf Start führt Zurück zu dem Ordner, von dem aus Start geöffnet wurde. (#70)
- Beim Entfernen einer Arke-Kopie, während eine andere installiert ist oder ausgeführt wird (z. B. eine portable Kopie neben einer installierten), wird jetzt nur diese Kopie entfernt. Der Suchdienst, die Einstellungen, gespeicherte Kennwörter, der Index und die Ordnerzuordnungen der anderen Kopie bleiben erhalten, und die andere Kopie läuft weiter.

## 0.4.0 (2026-11-14)

### Neue Funktionen

- Nach einem Update öffnet Arke einmalig eine Registerkarte „Neuigkeiten“ in der jeweiligen Sprache, und über Einstellungen › Info kann sie erneut geöffnet werden; bei einem gefundenen Update erscheint ein Hinweis mit den Versionshinweisen und „Herunterladen“, das Infobereichsmenü bietet es an, und Arke prüft stündlich erneut, solange es ausgeführt wird
- Ctrl+K durchsucht den gesamten Computer, so wie Ctrl+F den aktuellen Ordner und Ctrl+Shift+F dessen Unterordner
- Arke verfügt jetzt über ein Installationsprogramm: arke-<version>-setup.exe installiert Arke ohne Administratorgenehmigung für das eigene Konto (oder für alle Benutzer), trägt es im Startmenü und unter Einstellungen › Apps ein, und Updates erfolgen über das Installationsprogramm. (#56)

### Fehlerbehebungen

- „Problem melden“ zeigt jetzt auch an, welches Programm derzeit für Ordner und Win+E zuständig ist (Arke, Datei-Explorer oder ein anderes Programm), um herauszufinden, warum Win+E auf manchen PCs den Datei-Explorer öffnet (#34)
- Die Karte beim ersten Start bleibt unten rechts, statt bei aktivierten Animationen die Seitenleiste zu überdecken
- Nach dem Wechsel des Updatekanals in den Einstellungen wird dieser jetzt sofort geprüft, statt bis zur nächsten Prüfung das Ergebnis des alten Kanals anzuzeigen.
- Win+E öffnet auf PCs, auf denen Windows die Tastenkombination jetzt direkt an den Datei-Explorer weiterleitet, wieder Arke: Solange Arke im Hintergrund läuft, übernimmt es Win+E mit einem Tastatur-Hook, der nur auf E bei gedrückter Windows-Taste reagiert. (#34)
- Beim Beenden von Arke bleibt sein Kontextmenü-Hilfsprogramm nicht mehr für weitere 20 Sekunden aktiv, und `arke --quit` wartet jetzt, bis Arke beendet wurde.
- Wenn Antivirensoftware nach einem Update verhindert, dass die neue Version startet, stellt Arke jetzt die vorherige Version wieder her und informiert darüber, statt eine EXE-Datei zu hinterlassen, die nicht gestartet werden kann.
- Der Build unter Linux oder macOS bricht jetzt sofort mit der eindeutigen Meldung „Vorerst nur für Windows“ ab, statt mit einem proc-macro-Fehler. (#57)

## 0.3.0 (2026-11-13)

### Neue Funktionen

- Zurück und Vorwärts wechseln registerkartenübergreifend in der Reihenfolge des Navigationsverlaufs: Sobald eine Registerkarte wieder ihren ersten Ordner anzeigt, führt Zurück zu der Registerkarte, von der aus gewechselt wurde; eine Einstellung beschränkt beides auf die aktuelle Registerkarte
- Schneller Papierkorb: Auf lokalen Laufwerken landen Ordner sofort im Papierkorb (20,000 Dateien in etwa 0.25 s statt 40 s) und lassen sich wie gewohnt wiederherstellen; alles andere übernimmt Windows, und die Funktion kann in den Einstellungen deaktiviert werden

### Fehlerbehebungen

- Die Zurück- und Vorwärtstasten der Maus funktionieren im gesamten Fenster, nicht nur über der Dateiliste
- Beim Wechsel nach oben oder zurück wird nun auch dann der Ordner ausgewählt, aus dem gewechselt wurde, wenn sein Name in der Groß-/Kleinschreibung abweicht oder mehr als eine Ebene zurückgegangen wird.
- Beim Umbenennen in den Symbolansichten wird wieder der Name anstelle eines leeren schmalen Streifens angezeigt.

## 0.2.0 (2026-11-13)

### Neue Funktionen

- Aus anderen Apps geöffnete Ordner werden als Registerkarte im zuletzt verwendeten Fenster geöffnet; eine Einstellung erlaubt weiterhin das Öffnen neuer Fenster.
- Win+E und das Datei-Explorer-Symbol öffnen weiterhin den Datei-Explorer, sofern die neue Option „Win+E und das Datei-Explorer-Symbol öffnen auch Arke“ nicht aktiviert wird.

### Fehlerbehebungen

- In Textfeldern wird bei langem Text nun gescrollt, damit der Textcursor sichtbar bleibt und nicht über den Rand hinausläuft.
- Ein über die Taskleiste oder das Startmenü gestarteter Datei-Explorer wird von „Ordner in Arke öffnen“ nicht mehr zu Arke umgeleitet.
- „In Ordner anzeigen“ aus Edge, Chrome und VS Code wählt das Element nun aus, statt 20 Sekunden zu hängen – auch wenn der Ordner bereits geöffnet ist.
- Ein Klick auf das Symbol im Infobereich bringt das geöffnete Fenster zurück, statt ein neues zu öffnen.
- Das Schließen der letzten Registerkarte belässt das Fenster auf „Start“; das Schließen von „Start“ schließt anschließend das Fenster.
- Das Deaktivieren von „Ordner in Arke öffnen“ macht die Registrierung einer Release-EXE (arke-<version>.exe) vollständig rückgängig; zuvor blieben ihre Werte als die eines anderen Programms zurück.

## 0.1.1 (2026-11-12)

### Fehlerbehebungen

- Das Ändern der Größe des NTFS-Änderungsjournals schlägt nicht mehr mit Exitcode 1 fehl.
- Release-EXEs enthalten einen Herkunftsnachweis für den Build: Überprüfung mit `gh attestation verify`.

## 0.1.0

Erste öffentliche Version.

- **Friert nie ein.** Auflistung, Sortierung, Miniaturansichten, Ordnergrößen, Suche und Dateivorgänge laufen außerhalb des UI-Threads, sodass langsame Netzwerkfreigaben und Ordner mit 100,000 Dateien flüssig bleiben.
- **Alles während der Eingabe durchsuchen**: dieser Ordner, seine Unterordner oder der gesamte Computer, basierend auf einem in Sekunden erstellten NTFS-Index (optionaler Hintergrunddienst), mit Filtern für Typ, Größe und Datum sowie Suche in Dateiinhalten, einschließlich PDF- und Office-Dokumenten.
- **Viele Ordner gleichzeitig**: vertikale Registerkarten, die angeheftet und als Arbeitsbereiche gespeichert werden können, geteilte Ansicht mit synchronisiertem Navigieren und Ordnervergleich, selbstöffnende Ordner und eine Ablage.
- **Ansichten und Vorschauen**: Details (mit Ordnern, die an Ort und Stelle erweitert werden können), Symbole in beliebiger Größe und Spalten; ein in der Größe anpassbares Vorschaufenster und Quick Look für Bilder, PDF, Word, Excel, PowerPoint, Code, Markdown und Archive.
- **Dateien**: die Windows-eigene Kopier-Engine mit Rückgängig und Wiederholen, eine Warteschlange pro Laufwerk, Stapelumbenennung und Archive (zip, 7z, tar, RAR). Bei einem fehlgeschlagenen Löschvorgang werden die Datei und das Programm, das sie sperrt, genannt, mit „Wiederholen“, und der Rest der Auswahl wird trotzdem verarbeitet.
- **Orte**: Netzwerkfreigaben mit schnellem Fehlerabbruch, OneDrive und andere Cloudordner mit Synchronisierungsstatus.
- **Sauber zu entfernen**: eine optionale Verknüpfung im Startmenü, und Einstellungen › Info › Arke von diesem PC entfernen (oder `arke --uninstall`) entfernt den Suchdienst, Verknüpfungen, gespeicherte Kennwörter, die Sprungliste, die Daten von Arke und die EXE.
- **Problem melden** blendet Konto, Profilordner, Computer- und Servernamen (und standardmäßig Dateinamen) aus und zeigt den exakten Text an, bevor er kopiert oder gespeichert wird.
- Helle und dunkle Designs, Akzentfarben, Unterstützung für Bildschirmleseprogramme, Englisch, vereinfachtes und traditionelles Chinesisch, x64 und ARM64. Keine Telemetrie, eine einzige EXE und abgesehen vom optionalen Suchdienst keine Schreibzugriffe auf die Registrierung, sofern „Ordner in Arke öffnen“ nicht aktiviert wird.

Experimentell in dieser Version (mit automatisierten Tests und lokalen Testservern getestet, noch nicht weit verbreitet im praktischen Einsatz; Feedback in Issues ist willkommen):

- Öffnen von Ordnern in Arke anstelle des Datei-Explorers (Einstellungen › Start)
- SFTP- und WebDAV-Speicherorte
- Cloud-Badges „Wird synchronisiert“ und „Nicht synchronisiert“
- Übergabe von Kopier- und Verschiebevorgängen an TeraCopy
- Freigabe eines Laufwerks, wenn eine andere App es auswirft
- Der ARM64-Build (cross-kompiliert, noch nicht auf echter ARM-Hardware getestet)
