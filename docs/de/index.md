---
title: ARGVUS Viewer
description: Zeigt Bilder und PDF-Dokumente, jeweils einen Ordner, mit Zoom, Drehung, Vorschaubildern, Suche, Diashow, Drucken und Tastatur.
---

# ARGVUS Viewer

ARGVUS Viewer öffnet Bilder und PDF-Dokumente. Er zeigt auch die anderen Bilder und Dokumente desselben Ordners, sodass Sie mit der Tastatur oder der Maus durch sie blättern können. Er läuft nur auf Ihrem Computer. Er hat keinen Netzwerkzugriff und sendet keine Telemetrie.

ARGVUS Viewer funktioniert auch ohne den ARGVUS-Desktop. Mit dem Paket `argvus` verwendet er das ARGVUS-Design und die ARGVUS-Sprache, und `argvus viewer` führt denselben Befehl mit denselben Argumenten aus.

```bash
argvus-viewer                     # Startseite mit den Schaltflächen zum Öffnen
argvus-viewer photo.jpg           # ein Bild, mit den anderen Bildern seines Ordners
argvus-viewer report.pdf          # ein PDF-Dokument
argvus-viewer ~/Pictures          # ein Ordner, ab seiner ersten Datei
```

## Dateien öffnen

Geben Sie auf der Kommandozeile eine Datei, einen Ordner oder mehrere Dateien an, ziehen Sie sie auf das Fenster, oder verwenden Sie die Werkzeugleiste sowie **Ctrl+O** (Dateien) oder **Ctrl+Shift+O** (Ordner).

- Eine Datei wird zusammen mit den anderen unterstützten Bildern und Dokumenten ihres Ordners geöffnet, in der Reihenfolge der Namen. Unterordner und versteckte Dateien werden nicht aufgelistet.
- Ein Ordner öffnet sich bei seiner ersten Datei.
- Mehrere Dateien zeigen nur diese Dateien, in der angegebenen Reihenfolge.
- Jeder Start öffnet ein eigenes Fenster, dessen Titel der Dateiname ist.
- Die Liste folgt dem Ordner. Neue, entfernte und umbenannte Dateien erscheinen von selbst.
- Dateien in einem Ordner werden an ihrer Endung erkannt. Eine Datei, die Sie direkt angeben, wird außerdem anhand ihres Inhalts als PDF erkannt.

Unterstützte Formate: PNG, JPEG, WebP, GIF (auch animiert), SVG, BMP, TIFF, ICO, JPEG XL, AVIF, HEIC und HEIF (diese benötigen `libheif`) sowie PDF. Andere Bilder, die GdkPixbuf lesen kann, öffnen sich, wenn Sie sie direkt angeben.

## Zwischen Dateien und Seiten wechseln

- **Right** und **Left** (oder **L** und **H**) bewegen ein Bild oder eine Seite, die größer als das Fenster ist. Passt sie in das Fenster, wechseln sie zur nächsten oder vorherigen Seite, oder bei nur einer Seite zur nächsten oder vorherigen Datei.
- **Down** und **Up** scrollen ein größeres Bild oder eine größere Seite.
- **N** und **P** wechseln zur nächsten und vorherigen Datei. **Page Down** und **Page Up** wechseln zur nächsten und vorherigen Seite.
- **Space** scrollt den Rest der Seite und geht dann zur nächsten Seite oder Datei weiter. **Backspace** geht zurück.
- **Home** und **End** gehen zur ersten und zur letzten Seite oder Datei.
- **G** (oder **Ctrl+G**) fragt nach einer Zahl: einer Seite eines PDFs oder einer Datei des Ordners.

## Zoomen und drehen

- **+** und **-** vergrößern und verkleinern in Schritten. **0** passt das Bild in das Fenster ein, **W** passt seine Breite an, und **1** zeigt die Originalgröße.
- Zeichnungen (SVG) und PDF-Seiten werden bei jedem Zoom neu gezeichnet, sodass sie scharf bleiben.
- **R** dreht nach rechts, und **Shift+R** dreht nach links. **M** und **Shift+M** spiegeln links und rechts beziehungsweise oben und unten.
- Fotos werden beim Öffnen gemäß ihrer EXIF-Ausrichtung gedreht.
- Drehung und Spiegelung ändern nur, was auf dem Bildschirm zu sehen ist. Der Viewer ändert eine Datei nie.

## Vorschaubilder und Informationen

- **T** zeigt oder verbirgt die Leiste mit den kleinen Bildern. Sie zeigt die Dateien des Ordners oder, wenn ein PDF mit mehreren Seiten geöffnet ist, dessen Seiten.
- **I** zeigt das Informationsfeld: Name, Ordner, Typ, Titel, Autor, Seiten oder Abmessungen, Größe und Änderungsdatum. Titel und Autor erscheinen nur bei PDF-Dokumenten.

## Diashow und Vollbild

- **S** (oder **F5**) startet eine Diashow im Vollbild. Jede Datei oder Seite bleibt standardmäßig 5 Sekunden lang. **[** macht die Diashow schneller und **]** langsamer, zwischen 1 und 60 Sekunden.
- Während eine Diashow läuft, geht der Bildschirm nicht in den Ruhezustand. Ein passwortgeschütztes PDF wird übersprungen.
- **F** (oder **F11**) schaltet das Vollbild um. Im Vollbild erscheint die Werkzeugleiste, solange sich der Zeiger bewegt.
- **A** hält eine animierte Grafik an oder spielt sie ab.

## PDF-Dokumente

- Ein PDF zeigt jeweils eine Seite. **Page Up** und **Page Down** wechseln die Seite, und das Mausrad scrollt innerhalb der Seite.
- **Ctrl+F** (oder **/**) sucht Text im Dokument. **Enter** springt zum nächsten Treffer und **Shift+Enter** zum vorherigen. Die Treffer sind hervorgehoben.
- Ein passwortgeschütztes PDF fragt nach seinem Passwort. Das Passwort wird nur im Speicher gehalten, solange das Dokument geöffnet ist.
- **Ctrl+C** kopiert den Text der Seite.

## Kopieren, drucken und in den Papierkorb

- **Ctrl+C** kopiert das Bild oder bei einem PDF den Text der Seite.
- **Ctrl+Shift+C** kopiert den Pfad der Datei.
- **Ctrl+P** öffnet den Systemdruckdialog. Bilder werden auf die Seite angepasst und so gedreht, wie sie auf dem Bildschirm stehen. Bei einem PDF beginnt der Druckdialog mit der Seite, die auf dem Bildschirm steht. Zum Drucken wird CUPS benötigt.
- **E** öffnet die Datei in einer anderen Anwendung, die Sie auswählen.
- **Delete** verschiebt die Datei in den Papierkorb des Desktops. Der Viewer fragt zuerst nach, und **Abbrechen** ist vorausgewählt.

## Tastatur

Die erste Taste jeder Zeile wird auf der Hilfeseite angezeigt. Die anderen Tasten funktionieren ebenfalls. Ctrl+Q und Q schließen das Fenster.

| Taste | Auch | Aktion |
|---|---|---|
| → | L | Weiter oder nach rechts |
| ← | H | Zurück oder nach links |
| ↓ | J | Nach unten |
| ↑ | K | Nach oben |
| N | | Nächste Datei |
| P | | Vorherige Datei |
| Page Down | | Nächste Seite |
| Page Up | | Vorherige Seite |
| Space | | Fortfahren |
| Backspace | Shift+Space | Zurückgehen |
| Home | | Erste Seite oder Datei |
| End | | Letzte Seite oder Datei |
| G | Ctrl+G | Gehe zu Seite oder Datei |
| Ctrl+F | / | Im Dokument suchen |
| + | =, Ctrl++, Ctrl+= | Vergrößern |
| - | Ctrl+- | Verkleinern |
| 0 | Ctrl+0 | An Fenster anpassen |
| 1 | | Originalgröße |
| W | | An Breite anpassen |
| R | | Nach rechts drehen |
| Shift+R | | Nach links drehen |
| M | | Horizontal spiegeln |
| Shift+M | | Vertikal spiegeln |
| F | F11 | Vollbild |
| S | F5 | Diashow |
| [ | | Schnellere Diashow |
| ] | | Langsamere Diashow |
| A | | Animation anhalten oder abspielen |
| T | | Vorschaubilder |
| I | | Informationen |
| O | | Nach Name oder Neuesten sortieren |
| Ctrl+O | | Dateien öffnen |
| Ctrl+Shift+O | | Ordner öffnen |
| E | | Mit anderer Anwendung öffnen |
| Ctrl+R | | Neu einlesen |
| Ctrl+C | | Bild oder Seitentext kopieren |
| Ctrl+Shift+C | | Pfad kopieren |
| Ctrl+P | | Drucken |
| Delete | | In den Papierkorb verschieben |
| ? | F1 | Tastenkürzel |
| Q | Ctrl+Q | Schließen |

**Escape** verlässt das innerste geöffnete Element: die Seite mit den Tastenkürzeln, eine Rückfrage, die Diashow oder das Vollbild. Das Fenster schließt sich dadurch nicht.

## Maus

| Aktion | Wirkung |
|---|---|
| Mausrad | Vergrößert ein Bild. Scrollt ein PDF. |
| Ctrl+Mausrad | Vergrößert |
| Touchpad-Scrollen | Bewegt ein Bild oder eine Seite |
| Pinch (Touchpad) | Vergrößert |
| Ziehen | Bewegt ein Bild oder eine Seite |
| Doppelklick | Vollbild |
| Seitentasten | Vorherige und nächste Datei |
| Vorschaubild anklicken | Öffnet diese Datei oder Seite |
| Dateien oder Ordner ablegen | Öffnet sie |

## Einstellungen

Das Fenster speichert seine Einstellungen in `$XDG_CONFIG_HOME/argvus/viewer/config.toml` (Standard `~/.config/argvus/viewer/config.toml`), wenn Sie sie ändern.

| Einstellung | Schlüssel | Werte | Standard | Geändert mit |
|---|---|---|---|---|
| Vorschaubilder | `thumbnails` | `true`, `false` | `true` | T |
| Sortierung | `sort` | `"name"`, `"newest"` | `"name"` | O |
| Diashow-Zeit | `slideshow_seconds` | 1 bis 60 | `5` | [ und ] |

Eine ungültige Datei wird ignoriert, und dann werden die Standardwerte verwendet.

## Kommandozeile

```text
argvus-viewer [PATH]... [-f|--fullscreen] [-s|--slideshow] [-p|--page NUMBER]
              [--completions SHELL] [-h|--help] [-V|--version]
```

- `PATH` ist eine Datei oder ein Ordner. `file://`-Adressen aus einem Dateimanager werden akzeptiert.
- `-f` öffnet im Vollbild. `-s` startet eine Diashow im Vollbild.
- `-p NUMBER` öffnet ein Dokument auf dieser Seite. Seiten werden ab 1 gezählt.
- `--completions SHELL` gibt das Vervollständigungsskript für `bash`, `elvish`, `fish`, `powershell` oder `zsh` aus.

## Standardanwendung

Im ARGVUS-Desktop ist ARGVUS Viewer der Standard-Bildbetrachter und PDF-Viewer. Zuvor gespeicherte Standardanwendungen bleiben erhalten. Um ihn auszuwählen, öffnen Sie das ARGVUS-Kontrollzentrum, gehen Sie zu **Präferenzen > Standard-Apps** und wählen Sie für **Bildbetrachter** und **PDF-Viewer** jeweils **ARGVUS Viewer**. Außerhalb von ARGVUS ändert die Installation des Pakets die Standardanwendungen nicht.

## Fehlerbehebung

- **AVIF-, HEIC- oder HEIF-Dateien öffnen sich nicht.** Installieren Sie `libheif`. Ohne es meldet das Fenster, dass die Datei nicht geöffnet werden konnte, und nennt den Grund des Laders.
- **Drucken funktioniert nicht.** Installieren Sie `cups`. Drucker werden im ARGVUS-Kontrollzentrum unter **Hardware und Konnektivität > Drucker** hinzugefügt.
- **Ein Bild ist falsch herum gedreht.** Der Viewer folgt der Ausrichtung, die im Foto gespeichert ist. Verwenden Sie **R** oder **Shift+R**, um es auf dem Bildschirm zu drehen; die Datei wird dabei nicht verändert.
