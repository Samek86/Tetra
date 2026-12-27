<p align="center"><img src="crates/app/assets/brand/tetra.svg" width="96" alt="Tetra"></p>

<h1 align="center">Tetra</h1>

<p align="center">Ein schneller Dateimanager für Windows mit mehreren Bereichen.</p>

<p align="center"><a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/badge/F%C3%BCr%20Windows%20herunterladen-0F766E?style=for-the-badge&logo=windows&logoColor=white" alt="Für Windows herunterladen"></a> <a href="https://samek86.github.io/Tetra/help/de/"><img src="https://img.shields.io/badge/Hilfe%20%26%20Anleitung-D97706?style=for-the-badge&logo=gitbook&logoColor=white" alt="Hilfe & Anleitung"></a></p>

> **Tetra ist ein Fork von [Arke](https://github.com/Koimsurai/Arke)** von [Koimsurai](https://github.com/Koimsurai) — Original-Repository: **https://github.com/Koimsurai/Arke**

Vielen Dank an den Arke-Autor und alle Mitwirkenden, die einen so schnellen und durchdachten Dateimanager gebaut und unter der AGPL-3.0 veröffentlicht haben. Ohne Arke gäbe es Tetra nicht. Die Arke-Copyright-Hinweise, die `LICENSE` und die Hinweise zu Drittanbieter-Komponenten bleiben unverändert erhalten.

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-14343A" alt="Platform: Windows 10 | 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-14343A" alt="License: AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/language-Rust-14343A" alt="Language: Rust">
  <a href="https://github.com/Samek86/Tetra/releases"><img src="https://img.shields.io/github/v/release/Samek86/Tetra?include_prereleases&label=release&color=0F766E" alt="Latest release"></a>
</p>

<p align="center"><a href="README.md">English</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a> | <a href="README.zh-TW.md">繁體中文</a> | <a href="README.zh-CN.md">简体中文</a> | <strong>Deutsch</strong> | <a href="README.es.md">Español</a> | <a href="README.pt-BR.md">Português (Brasil)</a> | <a href="README.ru.md">Русский</a> | <a href="README.fr.md">Français</a> | <a href="README.th.md">ไทย</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/help/de/dark.jpg">
    <img src="docs/help/de/hero.jpg" alt="Tetra-Hauptfenster, vier Bereiche" width="860">
  </picture>
</p>

Tetra behält Arkens Geschwindigkeit und Feinschliff und macht daraus ein leistungsstarkes Werkzeug mit mehreren Bereichen: bis zu vier Ordner in einem Tab, Favoriten wie Browser-Lesezeichen organisiert, und die Funktionen, die der Autor aus früheren Dateimanagern (Panegrid und Maguro) vermisst hat, wieder eingebaut.

Eine portable ausführbare Datei, kein Installer. Die Einstellungen liegen unter `%APPDATA%\Tetra`, ein installiertes Arke bleibt also unberührt. Updates kommen aus den Releases dieses Repositorys, werden höchstens einmal am Tag geprüft und nur mit gültiger minisign-Signatur von Tetras eingebautem Schlüssel installiert.

> **Tipp: Doppelklicken Sie auf eine leere Stelle im Ordner, um zum übergeordneten Ordner zu wechseln.** Sie müssen nicht zur Schaltfläche „Nach oben“ greifen – ein Doppelklick auf eine freie Fläche der Dateiliste (Details- oder Symbolansicht) bringt Sie eine Ebene nach oben. Standardmäßig aktiviert; in den Einstellungen abschaltbar.

## Funktionen

### 1. Bis zu vier Bereiche in einem Tab

Teilen Sie den Tab in 1, 2 nebeneinander, 2 übereinander, 2×2 oder 3 Bereiche. Die Schaltflächen **→** und **↓** rechts neben dem Suchfeld duplizieren den aktiven Bereich nach rechts oder unten, in Ihrer Akzentfarbe, damit sie leicht zu finden sind. Jeder Bereich behält seinen eigenen Ordner, seine Ansicht und seine Auswahl.

<p align="center"><img src="docs/help/de/hero.jpg" alt="Tetra-Hauptfenster, vier Bereiche" width="760"></p>

<p align="center"><img src="docs/help/de/panes.jpg" alt="Layout mit drei Bereichen" width="760"></p>

### 2. Favoriten wie Browser-Lesezeichen — eine Liste, drei Plätze

Gruppieren Sie Ihre Ordner so, wie Sie tatsächlich arbeiten — Arbeit, Medien, Design, was immer passt. Gruppen lassen sich frei anordnen, umbenennen und verschachteln. Es gibt genau eine Favoritenliste: ob aus einem Tab, einem Bereich, dem Ctrl+D-Popup oder per Ziehen hinzugefügt — es landet überall an derselben Stelle.

Legen Sie die Favoritenleiste dorthin, wo sie Ihnen passt — oben als Chips oder als Baum an der linken oder rechten Seite. Umschalten geht in den Einstellungen oder über das Zahnradmenü. Der seitliche Baum zeigt Schnellzugriff, Dieser PC, Netzwerk und Ihre Gruppen; ziehen Sie an seiner Kante, um die Breite zu ändern (Doppelklick setzt zurück), und klappen Sie Gruppen ein, die Sie gerade nicht brauchen. Beim Darüberfahren zeigt ein Favorit seinen vollständigen Pfad.

<p align="center"><img src="docs/help/de/favorites-top.jpg" alt="Favoritenleiste oben" width="760"></p>

<p align="center"><img src="docs/help/de/favorites-left.jpg" alt="Favoritenbaum links" width="760"></p>

<p align="center"><img src="docs/help/de/favorites-right.jpg" alt="Favoritenbaum rechts" width="760"></p>

Dieser PC enthält standardmäßig Desktop, Downloads, Dokumente, Bilder, Musik und Videos. Manche davon nutzen Sie nicht? Rechtsklick zum Ausblenden; ausgeblendete Orte bleiben in der Favoritenverwaltung abgedunkelt sichtbar, wo ein Rechtsklick sie zurückbringt.

Die Startseite im neuen Tab zeigt dieselben Favoriten als Gruppenabschnitte — zuerst Einträge ohne Gruppe, dann jede Gruppe unter ihrem Namen, eingeklappte Gruppen nur als Titel. Auch Dateien funktionieren als Favoriten, nicht nur Ordner.

<p align="center"><img src="docs/help/de/favorites-home.jpg" alt="Startseite im neuen Tab mit Favoritengruppen" width="760"></p>

### 3. Mit Ctrl+D zu Favoriten hinzufügen

Drücken Sie **Ctrl+D**, und ein kleines Popup fragt nach Name und Gruppe, genau wie beim Setzen eines Lesezeichens in Chrome. Enter bestätigt, Esc bricht ab. Schon ein Favorit? Dasselbe Popup verschiebt ihn in eine andere Gruppe oder entfernt ihn.

<p align="center"><img src="docs/help/de/favorite-popup.jpg" alt="Popup zum Hinzufügen zu Favoriten" width="760"></p>

### 4. Vertikale Tabs — oder horizontale

Tabs laufen standardmäßig an der linken Kante entlang, wo Ordnernamen lesbar bleiben, egal wie viele Sie öffnen. Ein Tab in Akzentfarbe markiert, wo Sie sind; die übrigen bleiben dezent.

<p align="center"><img src="docs/help/de/photos.jpg" alt="Vertikale Tabs und Fotowand" width="760"></p>

Lieber das klassische Layout? Schalten Sie in den Einstellungen auf horizontale Tabs oben um — Farben, Sperre und Teilungen funktionieren genau gleich.

<p align="center"><img src="docs/help/de/tabs-horizontal.jpg" alt="Horizontale Tabs oben" width="760"></p>

### 5. Tab-Farben und Sperre

Rechtsklicken Sie auf einen Tab, um ihm eine von acht Farben zu geben, damit die Tabs, in denen Sie leben, auf einen Blick auffallen. Dasselbe Menü sperrt einen Tab: Ein gesperrter Tab wird von Ctrl+W, „Andere Tabs schließen“ und „Alle Tabs schließen“ verschont. Farben und Sperren werden mit der Sitzung gespeichert.

<p align="center"><img src="docs/help/de/tab-colors.jpg" alt="Farbige und gesperrte Tabs" width="760"></p>

### 6. Eine Ordnerstruktur, die Ihnen folgt

Drücken Sie **Ctrl+Shift+E** (oder nutzen Sie das Zahnradmenü), um eine Ordnerstruktur neben den Tabs anzuzeigen. Es gibt nur einen Baum, und er folgt dem aktiven Bereich — wechseln Sie den Bereich, klappt er sich zu diesem Ordner neu auf. Klicken Sie auf einen Ordner im Baum, und der aktive Bereich geht dorthin. Standardmäßig aus.

<p align="center"><img src="docs/help/de/tree.jpg" alt="Ordnerstruktur-Panel" width="760"></p>

### 7. Dateikorb

Sammeln Sie Dateien von überall in einem kleinen, immer im Vordergrund bleibenden Korb und kopieren oder verschieben Sie sie dann gemeinsam in einen beliebigen Bereich. Ziehen Sie Dateien auf das Korbfenster oder fügen Sie die aktuelle Auswahl über das Menü hinzu. Der Korb bleibt über anderen Fenstern, während Sie arbeiten.

<p align="center"><img src="docs/help/de/basket.jpg" alt="Dateikorb" width="760"></p>

### 8. Ordnervergleich

Drücken Sie **Ctrl+Shift+D**, um zwei Ordner nebeneinander zu vergleichen. Dateien erhalten die Kennzeichnung Neuer, Älter oder Nur hier, und die Fußzeile zählt die Unterschiede, sodass Sie in einem Zug auswählen und synchronisieren können.

<p align="center"><img src="docs/help/de/compare.jpg" alt="Ordnervergleich" width="760"></p>

### 9. Gebaut für Geschwindigkeit, auf Arke

Tetra ist in Rust geschrieben und baut auf Arke auf, einem schnellen GPUI-Dateimanager mit eigenem Indexdienst für sofortige Suche und Quick-Look-Vorschauen. Die Geschwindigkeit ist Arkens; die vier Bereiche, Favoritengruppen, der Baum und der Korb sind das, was Tetra hinzufügt.

### 10. Dunkles Design und Ihre Akzentfarbe

Helles und dunkles Design mit dem Tetra-Blaugrün als Akzent (`#0F766E` hell / `#2DD4BF` dunkel) — oder wählen Sie Ihre eigene Akzentfarbe, und Teilungsschaltflächen, Auswahl und Hervorhebungen folgen ihr.

<p align="center"><img src="docs/help/de/dark.jpg" alt="Dunkles Design" width="760"></p>

### 11. In Sekunden eingerichtet, in 11 Sprachen

Beim ersten Start werden ein paar Dinge gefragt — von welchem Dateimanager Sie kommen, Erscheinungsbild, Ordner öffnen, Schnellzugriff-Import — und gezeigt, was Tetra hinzufügt. Wählen Sie Ihre Sprache gleich dort; die gesamte Oberfläche wechselt sofort.

<p align="center"><img src="docs/help/de/onboarding.jpg" alt="Willkommensbildschirm" width="760"></p>

<sub>Screenshots wurden mit einer Demo-Bibliothek aus Tetra selbst aufgenommen.</sub>

## Herunterladen

Holen Sie sich die neueste Version von [GitHub Releases](https://github.com/Samek86/Tetra/releases). Tetra ist eine einzige ausführbare Datei, `Tetra.exe` — kein Installer erforderlich. Die exe ist noch nicht Authenticode-signiert, daher kann Windows SmartScreen beim ersten Start warnen.

## Tastaturkürzel

| Taste | Aktion |
| --- | --- |
| Doppelklick auf leere Stelle | Zum übergeordneten Ordner |
| `Ctrl+D` | Zu Favoriten hinzufügen (Popup für Name + Gruppe) |
| `Ctrl+Shift+E` | Ordnerstruktur anzeigen / ausblenden |
| `Ctrl+Shift+D` | Ordner vergleichen |
| `Ctrl+T` | Neuer Tab |
| `Ctrl+W` | Tab schließen |
| `Ctrl+Shift+T` | Geschlossenen Tab erneut öffnen |
| `Ctrl+Shift+A` | Offene und kürzlich geschlossene Tabs suchen |
| `Ctrl+Shift+P` | Befehlspalette |
| `Ctrl+L` | Pfad bearbeiten |
| `Ctrl+F` | Diesen Ordner filtern / durchsuchen |
| `Ctrl+Shift+F` | Diesen Ordner und Unterordner durchsuchen |
| `Ctrl+K` | Diesen PC durchsuchen |
| `Space` | Quick-Look-Vorschau |
| `F2` | Umbenennen |
| `Ctrl+Shift+N` | Neuer Ordner |
| `Ctrl+Shift+C` | Pfad kopieren |
| `Ctrl+Shift+B` | Favoritenleiste anzeigen / ausblenden |
| `Ctrl+Shift+O` | Favoriten verwalten |
| `Alt+C / Alt+M` | In den anderen Bereich kopieren / verschieben |
| `Ctrl+,` | Einstellungen |

Die vollständige Liste steht in [docs/keyboard.md](docs/keyboard.md). Jedes Kürzel kann in den Einstellungen geändert werden.

## Aus dem Quellcode bauen

Tetra baut nur für Windows. Sie brauchen Windows 10 oder 11, die MSVC-Buildtools und rustup.

```bash
cargo tetra                    # run (alias for cargo run --bin tetra)
cargo nextest run --workspace  # tests
```

Auf einem anderen Betriebssystem verweigert das app-Crate den Build, sofern `ARKE_UNPORTED=1` nicht gesetzt ist. Dieser Schalter prüft nur, ob gemeinsamer Code kompiliert; er ist kein funktionierender Linux- oder macOS-Build.

## Lizenz

[AGPL-3.0](LICENSE), wie Arke. Tetra ist ein persönlicher Fork, gepflegt unter [https://github.com/Samek86/Tetra](https://github.com/Samek86/Tetra). Upstream: [https://github.com/Koimsurai/Arke](https://github.com/Koimsurai/Arke).
