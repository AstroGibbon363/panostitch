# PanoStitch: Benutzerhandbuch

*Andere Sprachen: [English](manual_en.md) · [Česky](manual_cs.md) · [Español](manual_es.md) · [Français](manual_fr.md) · [Polski](manual_pl.md)*

PanoStitch ist ein Desktop-Programm für Landschafts- und Nachthimmelfotografie
mit vier Reitern: Es fügt überlappende Fotos zu einem Panorama zusammen, stackt
Sternaufnahmen zu einem rauscharmen Nachthimmel oder zu Sternspuren, macht ein
Bild fertig (Zuschnitt, Streckung, Farben, Rauschen) und erstellt
Zeitraffer-Videos. Es liest JPEG, TIFF, PNG, Kamera-RAW, FITS und XISF. Jeder
Schritt läuft erst, wenn Sie seine Schaltfläche drücken, und jedes Ergebnis
lässt sich prüfen und korrigieren, bevor es weitergeht.

**Neu hier?** Lesen Sie [Erste Schritte](#1-erste-schritte), dann die Kapitel
des Reiters, den Sie brauchen. Im Programm öffnet **F1** das Kapitel des
Reiters, in dem Sie gerade sind.

Die Bedienelemente stehen in diesem Handbuch **fett**, so wie sie auf dem
Bildschirm auf Deutsch erscheinen. Die Sprache des Fensters (Deutsch, Englisch,
Tschechisch, Spanisch, Französisch, Polnisch) wird oben rechts umgeschaltet; dieses Handbuch gibt es im Programm
auch unter **? Hilfe** (F1).

---

## Inhalt

**Das Programm**

1. [Erste Schritte](#1-erste-schritte)

**Panorama-Stitcher**

2. [Der Reiter Panorama](#2-der-reiter-panorama)
3. [Schnellstart](#3-schnellstart)
4. [Schritt für Schritt](#4-schritt-für-schritt)
5. [In der Ansicht navigieren](#5-in-der-ansicht-navigieren)
6. [Projektionen](#6-projektionen)
7. [Tipps für gute Panoramen](#7-tipps-für-gute-panoramen)

**Die anderen Reiter**

8. [Sterne stacken](#8-sterne-stacken)
9. [Nachbearbeitung](#9-nachbearbeitung)
10. [Zeitraffer](#10-zeitraffer)

**Für alle Reiter**

11. [RAW-Dateien](#11-raw-dateien)
12. [FITS-Dateien (Astronomie)](#12-fits-dateien-astronomie)
13. [Speichern](#13-speichern)
14. [Fehlerbehebung](#14-fehlerbehebung)
15. [Verwendung ohne Fenster](#15-verwendung-ohne-fenster)
16. [Dateien](#16-dateien)
17. [Häufige Fragen](#17-häufige-fragen)

---

## 1. Erste Schritte

### 1.1 Voraussetzungen

- **Nichts zu installieren.** Das Programm ist eine einzige Datei,
  `panostitch` (`panostitch.exe` unter Windows, `PanoStitch.app` unter macOS), dazu `panocli`, das dasselbe
  von der Kommandozeile ohne Fenster erledigt (siehe
  [Verwendung ohne Fenster](#15-verwendung-ohne-fenster)). Unter Linux braucht es einen
  Grafiktreiber mit OpenGL sowie X11 oder Wayland, wie jeder Desktop sie hat.
- **Kamera-RAW-Dateien** brauchen nichts weiter: ein RAW-Decoder ist
  eingebaut. Sind `dcraw_emu` (LibRaw), RawTherapee, darktable oder dcraw
  installiert, kann das Programm sie ebenfalls nutzen (siehe
  [RAW-Dateien](#11-raw-dateien)).
- **FITS- und XISF-Dateien** brauchen nichts weiter.
- **Dateiauswahl-Dialoge** brauchen unter Windows und macOS nichts weiter.
  Unter Linux verwenden sie `zenity`, `kdialog` oder `yad`, je nachdem, was
  installiert ist (die meisten Desktops haben eines davon). Ohne sie tippen
  Sie Pfade in das Pfadfeld.

Um das Programm aus dem Quellcode zu bauen, brauchen Sie Rust
(<https://rustup.rs>): `cargo build --release` erzeugt
`target/release/panostitch`, `target/release/panocli` und
`target/release/panostack`.

### 1.2 Programm starten

Doppelklicken Sie auf `panostitch`, oder starten Sie es im Terminal:

```
panostitch
```

**Unter macOS** ist das Programm `PanoStitch.app`, für Macs mit Apple Silicon
und mit Intel (Sie können es in den Ordner Programme ziehen). Es ist nicht von
Apple signiert, daher lehnt macOS den ersten Start ab: Öffnen Sie
**Systemeinstellungen → Datenschutz & Sicherheit** und klicken Sie auf
**Dennoch öffnen** (unter macOS 14 und älter: Rechtsklick auf die App, dann
**Öffnen**). Oder einmalig im Terminal: `xattr -dr com.apple.quarantine`,
gefolgt vom entpackten Ordner. Im Terminal starten Sie
`PanoStitch.app/Contents/MacOS/panostitch`.

Bilder oder eine Projektdatei lassen sich auch direkt beim Start öffnen:

```
panostitch ~/Pictures/pano/*.NEF
panostitch mein_pano.ppr
panostitch nacht.stackproj          # öffnet sich im Tab Sterne stacken
panostitch nacht.tlproj             # öffnet sich im Tab Timelapse
```

- Das Fenster öffnet sich in ein bis zwei Sekunden. Erscheint keines, starten
  Sie das Programm aus einem Terminal: Fehlermeldungen stehen dann dort.
- Lange Aufgaben nutzen höchstens 85 % der Prozessorkerne und lassen 15 % des
  Speichers frei, sodass der Rechner benutzbar bleibt. Fotos werden so viele
  auf einmal geladen, wie der freie Speicher erlaubt: Ein Rechner mit wenig
  Speicher lädt weniger gleichzeitig, statt dass der Speicher ausgeht.

**Beim ersten Start** öffnet sich das **Willkommensfenster**: Wählen Sie die
Sprache (Englisch, wenn Sie keine andere wählen), das Aussehen (dunkel oder
hell, modern oder klassisch) und was Sie fotografieren: **☀ Tagesfotos** oder
den **★ Nachthimmel**. Danach zeigt es die Reiter und wie man anfängt. Ohne
Haken bei **Beim Start zeigen** kommt es nicht wieder; **Rundgang ▾** oben
rechts öffnet es jederzeit. Jeder Reiter hat außerdem einen **kurzen Rundgang**,
der beim ersten Öffnen des Reiters erscheint (darin abschaltbar) und über
**Rundgang ▾ → Dieser Reiter**.

### 1.3 Die vier Reiter

| Reiter | Was er macht | Kapitel |
|---|---|---|
| **Panorama-Stitcher** | Fügt überlappende Fotos zu einem Panorama oder Mosaik zusammen: Landschaften, Städte, Innenräume, Milchstraßen-Panoramen bis zum Zenit, Teleskop-Mosaike. | [2–7](#2-der-reiter-panorama) |
| **Sterne stacken (Landschaft / Spuren)** | Stackt viele Aufnahmen vom Stativ oder Teleskop: ein rauscharmer Himmel über einer scharfen Landschaft, Sternspuren, Deep-Sky-Bilder. Im Nacht-Modus sichtbar. | [8](#8-sterne-stacken) |
| **Nachbearbeitung** | Die letzten Schritte an jedem Bild: Drehen und Zuschneiden, lineare Daten strecken, Weißabgleich, Licht, Kurven, Farbe, Rauschen, Himmel und Vordergrund getrennt, Speichern in der gewünschten Größe. | [9](#9-nachbearbeitung) |
| **Zeitraffer** | Macht ein Video aus einer Bildserie: ein Look für alle Bilder, Entflackern und eine sanfte Kamerafahrt. | [10](#10-zeitraffer) |

Die Reiter reichen Arbeit weiter: Ein Stack geht in die Nachbearbeitung
(**✎ In der Nachbearbeitung verwenden**) oder als ein Teilbild in ein Panorama
(**⇄ Im Stitcher verwenden**); ein gespeichertes Panorama geht in die
Nachbearbeitung (**✎ Nachbearbeiten**); und der Look der Nachbearbeitung kann
der Ausgangspunkt jedes Zeitraffer-Bildes sein.

### 1.4 Die obere Leiste

| Element | Was es macht |
|---|---|
| **☀ Tag / ★ Nacht** | **Tag** zeigt nur, was Tagesfotos brauchen (Landschaften, Städte, Innenräume, Tages-Zeitraffer), und blendet die Werkzeuge für den Nachthimmel aus: den Reiter Sterne stacken, die astrometrische Lösung (Plate Solving) und das Himmelsgitter, die Anzeigemodi, das Strecken linearer Daten, neutralen Hintergrund, Sternverkleinerung, FITS / XISF und lineares Speichern. **Nacht** zeigt alles. Das Ausblenden ändert keine Einstellung: Ausgeblendetes wirkt weiter wie eingestellt, und eine Zeile unter den Reglern nennt solche benutzten Einstellungen (**★ Zeigen (Nacht)** schaltet um). Nachthimmelfotos, die im Tag-Modus geöffnet werden, bringen einen Hinweis zum Umschalten; ein geöffnetes Stacking-Projekt schaltet auf Nacht. Auch **Verläufe je Foto** ist verborgen, und JPEG- und Handyfotos bekommen bei ihrer ersten Vorschau **Automatische Belichtung** (wählen Sie daneben **bei der ersten Vorschau** ab, um sie wie aufgenommen zu lassen). |
| **Einfach** | Lässt die erweiterten Regler weg. Ohne es hat jeder Schritt einen zugeklappten Abschnitt **Erweitert ▸** mit den selten gebrauchten Einstellungen: RAW-Lesen und Zuordnungsparameter (Panorama), die Stacking-Optionen außer Komposition und Himmelsregion, der Zuschnitt in Zahlen und die Kurven (Nachbearbeitung), die Kamerafahrt (Zeitraffer). Ausgeblendete Werte wirken weiter. Im Tab Panorama lässt er auch die Gruppen der Vorbearbeitung, **✐ Quellbild-Masken**, **Verschiebungen zurücksetzen**, **Verläufe je Foto** und **Brennweite (× auto)** weg (jedes kommt zurück, solange es benutzt wird), und im Nachtmodus streckt er die erste Vorschau von selbst. |
| **Aussehen ▾** | **☼ Hell**, **☾ Dunkel** oder **● Rote Nacht**: alles in Rottönen auf Schwarz, auch die Bilder, damit die Augen bei der Arbeit draußen in der Nacht an die Dunkelheit gewöhnt bleiben (nur auf dem Bildschirm: gespeicherte Dateien ändern sich nicht; ein Bild zeigt seinen Rotkanal). Das **◆ Modern**e Aussehen (rundere, luftigere Bedienelemente). **Akzentfarbe**: die Farbe der Schaltflächen, der Auswahl und der Schieberegler-Schienen, 8 zur Wahl (Blau ist das bisherige Aussehen); der Hintergrund bleibt hell oder dunkel. **Farben der Markierungen**: die Farbe der Horizontlinie, der Schlüsselpunkte und Sterne, der zugeordneten Punkte, des ausgewählten Fotos, des Zuschnittrahmens, des Himmelsgitters und der Satellitenspuren, je 8 zur Wahl: 5 helle für den Nachthimmel, 3 dunkle für helle, überbelichtete Bilder (eine grüne Linie ist auf grünem Polarlicht oder Gras schwer zu sehen); **↺ Wie zuvor** setzt sie zurück. **Textgröße**: Text, Schaltflächen und alles andere im Fenster von 80 bis 200 %, auch mit **Strg** und **+** oder **−** (**Strg+0**: zurück auf 100 %). Passt die obere Leiste nicht mehr, nimmt sie zwei Zeilen ein. **Angezeigte Abschnitte**: Abschnitte ausblenden, die Sie nicht brauchen (siehe [Bequem arbeiten](#15-bequem-arbeiten)). |
| **Rundgang ▾** | Der kurze Rundgang durch den angezeigten Reiter und das Willkommensfenster. |
| **Sprache** | Englisch, Tschechisch, Deutsch, Spanisch, Französisch oder Polnisch; wechselt sofort. Das Prozessprotokoll des Stackings bleibt englisch. |
| **? Hilfe** (F1) | Dieses Handbuch, mit Inhalt, Suche, Links und Zurück. F1 öffnet das Kapitel des angezeigten Reiters. |
| **Letzte Projekte** | Die zuletzt geöffneten oder gespeicherten Projekte jeder Art; ein Klick öffnet eines in seinem Reiter. |

Die Auswahl steht in `ui.toml` im Einstellungsordner: `~/.config/panostitch`
unter Linux, `~/Library/Application Support/panostitch` unter macOS,
`%APPDATA%\panostitch` unter Windows.

### 1.5 Bequem arbeiten

- **Werte eintippen:** Jeder Schieberegler hat daneben ein Zahlenfeld.
  Klicken Sie hinein, tippen Sie einen Wert und drücken Sie **Enter**. Ein **Doppelklick** auf einen Schieberegler setzt ihn auf seinen Standardwert zurück.
- **Abschnitte ausblenden:** Klicken Sie mit der rechten Maustaste auf die
  Überschrift eines Abschnitts (z. B. *Kurven* oder *Fisheye*) und wählen Sie
  **Diesen Abschnitt ausblenden**. Eine Zeile am Ende der Spalte nennt, was
  ausgeblendet ist, daneben steht **Anzeigen**; alle stehen unter **Aussehen ▾ →
  Angezeigte Abschnitte**. Ausgeblendete Abschnitte wirken weiter wie eingestellt
  (• = dort ist etwas eingestellt). Die nummerierten Schritte des Panoramas, die
  Schritte des Sterne-Stackens und die Speicherfelder bleiben immer.
- **Ziehen und Ablegen:** Bilder oder einen Ordner auf das Fenster ziehen fügt
  sie dem angezeigten Reiter hinzu (die Nachbearbeitung öffnet das erste Bild).
  Eine abgelegte Projektdatei öffnet sich in ihrem Reiter.
- **Zwischen Sitzungen gemerkt:** der Reiter, in dem Sie waren, die
  Stacking-Einstellungen, die Video-Einstellungen des Zeitraffers und die
  RAW-Einstellungen des Stitchers. Dateien, Masken und Looks werden nicht
  gemerkt; die hält eine Projektdatei.
- Dateidialoge beginnen im zuletzt benutzten Ordner. Nach dem Speichern öffnet
  **Im Ordner zeigen** ihn im Dateimanager.
- **Das Fenster schließen** fragt erst nach, wenn eine Aufgabe läuft oder
  Arbeit nicht in einer Projektdatei gespeichert ist.

---

## 2. Der Reiter Panorama

```
┌──────────────────────┬──────────────────────────────────────┬─────────────────────┐
│ [Öffnen…][Speichern…]│ [Bild + Merkmale] [Paarzuordnungen]  │ 3 · Projektion      │
│ Bilder               │ [Panorama] [Einpassen]               │  Projektion, Focal, │
│  Hinzu Entfernen ▲▼  │ Ansicht, Zuschnitt, Rückgängig…      │  Yaw, Pitch, Roll   │
│  Pfadfeld            │                                      │ 4 · Zusammensetzen  │
│  Bilderliste         │                                      │  Überblendung,      │
│  Referenz, Vorgabe   │            Hauptansicht              │  Belichtung,        │
│  Erweitert ▸ (RAW)   │                                      │  Autobelichtung,    │
│ 1 · Merkmale         │                                      │  Angleichen, ←↑↓→   │
│ 2 · Zuordnung        │                                      │ 5 · Strecken (Nacht)│
│  Erweitert ▸, Paar   │                                      │ Format, Größe       │
│                      │ Statuszeile (rot)                    │ Vorschau, Speichern…│
└──────────────────────┴──────────────────────────────────────┴─────────────────────┘
```

- **Linke Spalte:** Projekte öffnen und speichern, die Bilder, das
  **Referenz**bild und eine **Vorgabe**, dann Schritt 1 (Merkmale) und Schritt 2
  (Zuordnung). Das Lesen von RAW-Dateien (**RAW über**, **halbe Größe**) und die
  Zuordnungsparameter stehen unter **Erweitert ▸**.
- **Mitte:** die Ansicht (**Bild + Merkmale**, **Paarzuordnungen**, **Panorama**)
  mit **Überlagerungen**, **✂ Zuschnitt**, **✐ Quellbild-Masken**, Rückgängig
  (**↶**) und Wiederholen (**↷**). **Zeigen ▾** enthält, was über das Bild
  gezeichnet wird (**▦ Gitter**, **⊕ Himmelsgitter** und was es zeigt), und die
  Zoomtasten.
- **Rechte Spalte:** Schritt 3 (Projektion), Schritt 4 (Zusammensetzen),
  Schritt 5 (Streckung; im Nacht-Modus) und die Größe der Datei. Darunter ist
  der **Speicherkasten** immer sichtbar: das Format, ein Satz dazu, was die
  Datei enthalten wird, mit ihrer Größe in Pixeln, **◐ Vorschau** und
  **⬇ Panorama speichern…**.
- **Rote Statuszeile** (unter der Ansicht): was das Programm tut, Ergebnisse und
  Fehlermeldungen.

**▶ Alle Schritte ausführen** erledigt die Schritte 1 und 2 und die Vorschau in
einem Zug; die nummerierten Schritte dienen zum Prüfen und Korrigieren jedes
Teils. Im **Tag**-Modus sind die Streckung, die Anzeigemodi, die astrometrische
Lösung und das Himmelsgitter ausgeblendet und FITS / XISF werden nicht
angeboten; **Einfach** lässt auch die Abschnitte **Erweitert ▸** weg.

---

## 3. Schnellstart

**Foto-Panorama:**

1. Lassen Sie **halbe Größe** eingeschaltet (linke Spalte, **Erweitert ▸**). Das ist schneller und reicht zum
   Prüfen des Ergebnisses völlig aus.
2. Wählen Sie ein passendes **Vorgabe** (siehe [Voreinstellungen](#40-voreinstellungen)).
3. Tippen Sie den Ordner mit den Bildern in das Pfadfeld und drücken Sie
   **Enter**, oder klicken Sie auf **Hinzufügen…** und wählen Sie die Bilder aus.
   **Die Reihenfolge spielt keine Rolle.**
4. Klicken Sie auf **Alle Schritte ausführen** und warten Sie, bis die Statuszeile
   *Done* meldet.
5. Wählen Sie rechts eine **Projektion**: **zylindrisch** für eine einzelne
   Reihe, **sphärisch** für mehrere Reihen oder Aufnahmen, die weit nach oben
   oder unten reichen. Ist das Ergebnis zu dunkel, klicken Sie auf **Auto
   exposure**; ist der Horizont gebogen, passen Sie **Pitch** an. Mit **Auto
   crop** schneiden Sie die ausgefransten Ränder ab.
6. Klicken Sie auf **Panorama speichern…**. Wenn Sie später weiterarbeiten
   möchten, klicken Sie auch auf **Projekt speichern…**.

**Deep-Sky-Mosaik aus FITS-Dateien:**

1. Wählen Sie die Voreinstellung **Deep-Sky-Mosaik**.
2. Laden Sie die FITS-Kacheln (gestackt oder Einzelbilder). Sie werden zur
   Anzeige automatisch gestreckt.
3. Klicken Sie auf **Alle Schritte ausführen** und dann auf **Automatisch strecken**, damit die
   Streckung zum ganzen Mosaik passt. Bei Bedarf feinjustieren.
4. Speichern Sie als **`.fits`**, um die linearen Daten weiterzuverarbeiten,
   oder als **`.tif`**, um das gestreckte Bild so zu erhalten, wie Sie es sehen.

---

## 4. Schritt für Schritt

**Werte eintippen:** Neben jedem Schieberegler steht ein Zahlenfeld. Klicken
Sie hinein, tippen Sie einen Wert und drücken Sie **Enter**. Der Wert wird auf
Schrittweite und Bereich des Reglers gerundet.

### 4.0 Voreinstellungen

Das Menü **Vorgabe** (linke Spalte, unter *Referenz*) setzt alle Werte für
Zuordnung und Zusammensetzung für eine Motivart auf einmal. Jeder Wert lässt
sich danach weiter ändern.

| Voreinstellung | Für | Wichtigste Einstellungen |
|---|---|---|
| **Tageslandschaft** | Tageslicht-Panoramen, Kamera auf der Stelle gedreht | leichtes Entrauschen, Homographie, zylindrische Projektion |
| **aus der Hand / Handy / innen** | aus der Hand fotografiert (Handy, Kamera ohne Stativ), Innenräume, nahe Dinge | mehr Ecken, lockerere Zuordnung, die kleine Verschiebungen der Hand zulässt, Homographie, zylindrische Projektion |
| **Astro / Nachtlandschaft** | Nachthimmel, Milchstraße über einer Landschaft | starkes Entrauschen, lockerere Zuordnung, sphärische Projektion, höhere Eckenschwelle (weniger falsche Ecken im Rauschen). Helligkeit: **Automatische Belichtung** oder **Belichtung (EV)**; Vorgaben ändern sie nicht |
| **Deep-Sky-Mosaik** | Teleskop-Mosaike von Sternfeldern, z. B. FITS | wenig Entrauschen (Sterne sind klein), Ähnlichkeitsmodell (Verschiebung + Bildfeldrotation), keine Verfeinerung, geradlinige Projektion; **Automatisch strecken** verwenden |
| **Makro / Mikroskop** | Objektträger oder Tisch unter einer festen Kamera verschoben | Verschiebungsmodell (Bilder verschieben sich nur), keine Verfeinerung, geradlinige Projektion |
| **Scan / flaches Dokument** | Karten, Gemälde, Dokumente in Teilen fotografiert | affines Modell, keine Verfeinerung, geradlinige Projektion |

Hochformatfotos werden nach ihrer Ausrichtungsmarke aufgerichtet (JPEG, TIFF und PNG von Handys und Kameras ebenso wie RAW-Dateien), wie andere Programme sie zeigen.

### 4.1 Bilder (Images)

**RAW über** und **halbe Größe** stehen unter **Erweitert ▸** in der linken Spalte.

| Element | Funktion |
|---|---|
| **Hinzufügen…** | Öffnet einen Dateidialog. Mehrere Dateien sind möglich (Strg/Umschalt + Klick). |
| **Pfadfeld** | Pfad zu einer Datei oder einem **Ordner** eintippen und Enter drücken. Ein Ordner lädt alle Bilder darin, nach Namen sortiert. Dateien namens `panorama…` (frühere Ergebnisse) werden übersprungen. |
| **Bildliste** | Ein Klick wählt ein Bild aus und zeigt es an. **Strg + Klick** fügt ein Bild der Auswahl hinzu oder entfernt es, **Umschalt + Klick** wählt einen Bereich, **Strg+A** (Maus über der Liste) wählt alles. Mit dem Mausrad blättern. |
| **Entfernen** | Entfernt die ausgewählten Bilder. Die **Entf**-Taste tut dasselbe, wenn die Maus über der Liste ist. |
| **Alles leeren** | Entfernt alle Bilder. |
| **▲ / ▼** | Verschiebt die ausgewählten Bilder in der Liste nach oben oder unten. Nur die Paar-Modi *sequential* und *grid* achten auf die Reihenfolge. |
| **Referenz** | Das Bild, um das herum die anderen platziert werden; es bleibt unverzerrt. **auto (Mitte)** wählt das Bild in der Mitte der Gruppe, was meist das gleichmäßigste Ergebnis gibt. |
| **RAW über** | Welcher RAW-Konverter verwendet wird, siehe [RAW-Dateien](#11-raw-dateien). Gilt für danach hinzugefügte Bilder. |
| **halbe Größe** | Lädt RAW-Dateien und FITS-Dateien von Farbkameras in halber Auflösung: etwa 4× schneller, ¼ des Speichers. Gilt für danach hinzugefügte Bilder. Beim Speichern mit einer **Ausgabegröße** über 50 % werden RAW-Dateien erneut in voller Größe gelesen. |
| **EXIF-Ausrichtung ignorieren** | Lädt die Fotos so, wie der Kamerasensor sie aufgenommen hat, nicht nach ihrem Ausrichtungs-Tag aufgerichtet: für Fotos mit falschen oder gemischten Tags (z. B. senkrecht nach oben oder unten aufgenommen). Gilt für danach hinzugefügte Bilder; ein Projekt behält die Wahl. |

Markierungen in der Liste:

| Markierung | Bedeutung |
|---|---|
| blauer Balken | ausgewählt; der dunklere ist das aktuelle Bild (für Anzeige, Helligkeit und Verschieben) |
| `R` | Referenzbild |
| `4345kp` | Anzahl gefundener Merkmalspunkte |
| `NICHT VERBUNDEN` | das Bild ließ sich nicht mit dem Panorama verbinden (siehe [4.3](#43-schritt-2-zuordnung-matching)) |

Zuordnungsergebnisse bleiben erhalten, wenn Sie Bilder umsortieren oder andere
Bilder entfernen. Sie müssen also nicht neu zuordnen.

**Fotos vorbearbeiten** (ein Abschnitt unter der Bildliste) korrigiert die
Fotos vor dem Zusammenfügen, wie ein RAW-Konverter: sehr dunkle oder
ungleichmäßige Aufnahmen werden besser zugeordnet und überblendet, wenn sie zuerst
aufgehellt und entrauscht werden (wie bei Sequator, wo es oft half, die Aufnahmen
zuerst in Lightroom zu bearbeiten). Die Korrekturen gelten für alle Fotos oder für
Gruppen von Fotos mit eigenen Einstellungen.

| Element | Funktion |
|---|---|
| **Bearbeiten** | Die Fotos, die die Regler darunter einstellen: **Alle Fotos** (sobald es Gruppen gibt, **Übrige Fotos**: die in keiner Gruppe) oder eine Gruppe. **Ihre Fotos auswählen** wählt sie in der Liste aus. |
| **✚ Gruppe aus Auswahl** | Eine neue Gruppe aus den in der Liste ausgewählten Fotos. Ein Foto ist höchstens in einer Gruppe. |
| **Gruppen nach Reihen** | Eine Gruppe für jede Reihe des Panoramas, von oben, ermittelt aus der Richtung der zugeordneten Fotos (zuerst zuordnen). Die Reihen am Horizont können so eine andere Belichtung oder einen anderen Weißabgleich bekommen als die Reihe am Zenit. |
| **Gruppe löschen** | Ihre Fotos kommen zurück zu den anderen. |
| **Belichtung (EV)** | Heller oder dunkler, in Blendenstufen (auf linearem Licht). |
| **Temperatur**, **Tönung** | Weißabgleich wie in der Nachbearbeitung (in Kelvin mit dem Kästchen **K**). |
| **Hotpixel entfernen** | (Nachtmodus) Entfernt die Hotpixel des Sensors: Pixel, die an derselben Stelle in mindestens der Hälfte der Fotos herausstechen. Die Sterne wandern zwischen den Fotos eines Panoramas, daher werden sie nicht für Hotpixel gehalten. Für alle Fotos; braucht drei oder mehr Fotos gleicher Größe und Ausrichtung. |
| **Auf N Foto(s) anwenden** | Bearbeitet die Fotos vor, deren Vorbearbeitung sich geändert hat. Eine Änderung nur der Belichtung oder des Weißabgleichs geschieht an den Fotos im Speicher (schnell); Hotpixel ein- oder auszuschalten liest die Fotos neu ein. Merkmale und Zuordnungen bleiben. |

Solange der Abschnitt offen ist, zeigt das ausgewählte Foto die Vorbearbeitung
schon vor dem Anwenden (in Bildschirmgröße). Später hinzugefügte Fotos, ein
geöffnetes Projekt und RAW-Dateien, die zum Speichern in voller Größe neu gelesen
werden, bekommen ihre Vorbearbeitung ebenfalls; ein Projekt behält die Gruppen.
Wo eine Vorbearbeitung Belichtung oder Weißabgleich eines Fotos ändert, beginnt
seine Helligkeitskorrektur neu: **◌ Vignettierung** erneut klicken, falls verwendet.

**Satelliten- und Flugzeugspuren** (Nachtmodus, ein Abschnitt unter Fotos
vorbearbeiten) übermalt die Spuren von Satelliten, Flugzeugen und Meteoren mit
dem Himmel daneben, mit seinem Rauschen und ohne Sterne. Wo ein anderes Foto
dieselbe Stelle zeigt, nimmt das Panorama sie von dort, mit den echten Sternen.

| Element | Funktion |
|---|---|
| **Spuren finden** | Sucht in jedem Foto gerade Linien, die heller als der Himmel sind (einige Zehntelsekunden pro Foto). Jedes kurze Stück einer Linie wird mit dem Himmel daneben verglichen, sodass Sterne, Baumkronen und die Milchstraße nicht für Spuren gehalten werden; ein kurzer Strich muss außerdem gleichmäßig hell sein, anders als zwei, drei Sterne in einer Reihe. Landschaft, Bäume und Horizont bleiben außen vor. Sehr schwache Spuren können fehlen: diese zeichnen. Gefundene Spuren sind eingeschaltet. |
| Die Liste | Jede Spur: ihr Foto und ihre Länge. Das Kästchen schaltet sie ein oder aus; ein Klick auf den Namen zeigt das Foto; **✖** löscht sie. **Alle an**, **Alle aus** für alle. **Korrigiert ansehen** zeigt das gewählte Foto ohne Markierungen, die eingeschalteten Spuren übermalt: das Foto, wie es ins Panorama geht. |
| **✎ Spur zeichnen** | Für eine Spur, die die Suche übersehen hat: entlang ziehen, auf dem gewählten Foto in der Bildansicht. **Breite (px)** legt fest, wie breit der übermalte Streifen ist. |

Die Bildansicht zeigt die Spuren des Fotos, solange der Abschnitt offen ist
(grün: an; aus: eine dünne Linie zu beiden Seiten, die Spur selbst bleibt frei) auf dem Foto wie gelesen, sodass eine eingeschaltete Spur unter ihrer durchscheinenden Markierung sichtbar ist: das, was übermalt wird. **Korrigiert ansehen** zeigt das Ergebnis. Ein Projekt behält die Spuren; beim Speichern in voller
Größe werden sie auch in den Fotos voller Größe übermalt.

### 4.2 Schritt 1: Merkmale (Features)

Merkmalspunkte sind markante Stellen wie Ecken, Kanten und Sterne, die sich in
zwei überlappenden Bildern wiedererkennen lassen.

Die Regler stehen unter **Erweitert** (selten nötig: die Voreinstellungen setzen sie).

| Regler | Standard | Bedeutung |
|---|---|---|
| **Erkennungsgröße (px)** | 2000 | Das Bild wird vor der Suche auf diese Größe (längere Seite) verkleinert. Größer ist genauer, aber langsamer. |
| **Max. Merkmale** | 5000 | Obergrenze pro Bild. Die Punkte werden gleichmäßig über das ganze Bild verteilt. |
| **Eckenschwelle** | 0,001 | Mindeststärke einer Ecke. Niedriger findet auch schwache Ecken (nützlich bei Himmel oder Nebel), höher nur kräftige. |
| **Entrauschen (σ px)** | 1,5 | Glättet vor der Suche das Sensorrauschen. Für **Nachtaufnahmen** und verrauschte Hoch-ISO-Bilder erhöhen (2–3); für Sternfelder und saubere Tageslichtbilder mit feinen Details verringern (0,5–1). |

Klicken Sie auf **Merkmale finden**. Die Ansicht zeigt das aktuelle Bild mit
den Punkten als **gelbe Kreise**. Sie sollten über die Bildteile verteilt sein,
die sich mit anderen Bildern überlappen. Neu verarbeitet werden nur Bilder,
deren Einstellungen sich geändert haben. Dunkle und lineare Bilder
(Nachtaufnahmen, FITS) sind kein Problem: Die Erkennung passt den Kontrast
intern an.

### 4.3 Schritt 2: Zuordnung (Matching)

Die Zuordnung findet dieselben Punkte in zwei Bildern. **RANSAC** behält dann
nur die Zuordnungen, die zu einem gemeinsamen geometrischen Modell passen (die
*Inlier*).

**Welche Paare probiert werden (Menü Pairs):**

| Pairs | Wann verwenden |
|---|---|
| **alle Paare** | Standard. Jedes Bild wird mit jedem anderen probiert, daher **spielt die Reihenfolge keine Rolle**, und mehrere Reihen funktionieren automatisch. Bei vielen Bildern langsamer (74 Fotos ≈ 35 s). |
| **nacheinander** | Eine Reihe, Bilder in Aufnahmereihenfolge. Jedes Bild wird nur mit dem nächsten in der Liste verglichen. Am schnellsten. |
| **Raster** | Mehrere Reihen in bekannter Reihenfolge: **Rasterspalten** Bilder pro Reihe, Reihe für Reihe. Probiert werden die Nachbarn rechts, unten und diagonal. Schalten Sie **Schlange** ein, wenn jede zweite Reihe in Gegenrichtung aufgenommen wurde. |

**Einstellungen:**

| Element | Standard | Bedeutung |
|---|---|---|
| **Rasterspalten** | 5 | Bilder pro Reihe (nur im Modus grid). |
| **Verhältnistest** | 0,8 | Um wie viel besser die beste Zuordnung als die zweitbeste sein muss. Niedriger ist strenger (weniger, aber verlässlichere Zuordnungen); höher ergibt mehr Zuordnungen. |
| **Max. Abstand** | 0,35 | Wie unterschiedlich zwei Punkte aussehen dürfen, um noch zugeordnet zu werden. |
| **RANSAC-Toleranz (px)** | 5,0 | Wie weit (in Pixeln) eine Zuordnung vom Modell abweichen darf und noch als Inlier zählt. |
| **Min. Inlier** | 20 | Mindestanzahl an Inliern, damit ein Paar als echte Überlappung gilt. |
| **Modell** | homography | Wie ein Bild auf ein anderes abgebildet wird, siehe unten. |
| **verfeinern** | an | Globale Verfeinerung, siehe unten. |
| **Plate-Solving der Himmelsfotos** | an | Findet die Himmelsfotos in einem Sternkatalog, siehe unten. |
| **Objektivverzeichnung** | Tonne / Kissen (k1) | Was die Verfeinerung von der Objektivverzeichnung anpasst, siehe unten. |
| **jedes Bild eigene Verzeichnung** | aus | Jedes Foto bekommt seine eigene Objektivverzeichnung, siehe unten. |

**Wann ein Paar als echte Überlappung gilt:** Es braucht mindestens *Min.
inliers* Inlier, eine klare Mehrheit seiner Zuordnungen muss übereinstimmen,
und die Transformation muss plausibel sein (sie darf das Bild weder umklappen
noch extrem verzerren). So werden falsche Zuordnungen zwischen Bildern
aussortiert, die sich gar nicht überlappen.

**Modelle:**

| Modell | Wann verwenden |
|---|---|
| **Homographie** | Normale Panoramen: Kamera auf der Stelle gedreht. Standard. |
| **affin** | Scans oder Fotos eines flachen Objekts aus großer Entfernung. |
| **Ähnlichkeit** | Nur Verschiebung, Drehung und gleichmäßige Skalierung, z. B. Teleskop-Mosaike mit Bildfeldrotation. Stabil auch bei wenigen Zuordnungen. |
| **Verschiebung** | Nur Verschiebung, z. B. Scanner oder Mikroskoptisch. Am robustesten, am wenigsten flexibel. |

**Platzierung und globale Verfeinerung (refine):** Die Bilder werden über ihre
stärksten Paare verbunden, ausgehend vom Referenzbild. Mit eingeschaltetem
**verfeinern** (nur beim Modell homography) werden danach alle Paare gemeinsam als
eine sich drehende Kamera gelöst. Kleine Fehler verteilen sich so
gleichmäßig, statt sich aufzusummieren, und die Schleifen zwischen den Reihen
schließen sich; das beseitigt die meisten „Geisterbilder“. Außerdem wird die
tonnenförmige Verzeichnung des Objektivs geschätzt (stark bei Weitwinkeln) und
beim Rendern korrigiert. Paare, die nicht zur gemeinsamen Lösung passen, werden
**automatisch verworfen**, da es meist falsche Zuordnungen oder bewegte Dinge
sind. Die Statuszeile meldet, wie viele verworfen wurden, und den **typischen
Paarfehler** (1–3 px ist gut).

**Objektivverzeichnung.** **Objektivverzeichnung** legt fest, was die
Verfeinerung außer den Drehungen anpasst: **Aus (nur Drehungen)** für
Objektive ohne Verzeichnung (oder schon korrigierte Fotos); **Tonne / Kissen
(k1)**, die Voreinstellung, für das einfache Durchbiegen gerader Linien;
**Polynom, wellenförmig (k1, k2)** für die wellenförmige Verzeichnung vieler
Weitwinkel („Schnurrbart“), bei der sich Linien in der Mitte in die eine und in
den Ecken in die andere Richtung biegen (k1·r² + k2·r⁴, wie in Hugin und
PTGui). Mit **jedes Bild eigene Verzeichnung** bekommt jedes Foto eigene Werte,
nahe an den gemeinsamen gehalten, wo seine Punkte wenig aussagen: für einen
Zoom, der sich zwischen den Aufnahmen verstellt hat, oder Fotos von zwei
Objektiven. Die Drehung jedes Fotos wird immer einzeln verfeinert. Die
Statuszeile zeigt die gefundenen Werte. Sinkt der typische Paarfehler deutlich,
lohnt sich das reichere Modell; sonst bleiben Sie beim einfacheren.

**Nachthimmel: Zuordnung über die Sterne.** Eckpunkte ordnen Bilder, die nur
Himmel zeigen, selten zu: Jeder Stern sieht aus wie jeder andere. Scheitern die
Punkte eines Paares, werden deshalb seine **Sterne** verglichen: Dreiecke
benachbarter Sterne, nach den Winkeln zwischen ihnen. Diese bleiben gleich, wenn
sich die Kamera dreht und wenn sich der Himmel dreht, daher passen auch Bilder
zusammen, die Minuten nacheinander entstanden sind. Solche Paare tragen im Menü
**Paar** den Zusatz *(Sterne)*, und die Statuszeile zählt sie. Angenommen
werden nur Paare mit genug Sternen in der Überlappung, von denen ein guter Teil
passt. Ein paar Dutzend Sterne genügen, auch in Wolkenlücken.
Zeigen die Kameras weit auseinander (eine Reihe nach oben, eine nach
unten), liegen die fernen Ecken eines Bildes hinter der anderen Kamera; dort
wird nur der Teil beurteilt, den die Zuordnungen abdecken.

**Nachthimmel: Plate-Solving.** Fotos, die (fast) nur Himmel zeigen (95 % oder
mehr, wie das Programm es misst), werden in einem mitgelieferten Sternkatalog
gefunden (Hipparcos und Tycho-2, etwa 42 000 Sterne bis Größenklasse 8): ihre
Sterne werden identifiziert, ohne jeden Hinweis, wohin die Kamera zeigte. Zwei
solche Fotos, die sich überlappen, werden dann über die in beiden
identifizierten Sterne verbunden, auch wenn die Überlappung klein ist oder die
Zuordnung scheiterte, und ein falsch zugeordnetes Paar wird korrigiert. Der
Katalog misst auch die Brennweite jedes Fotos genau, sodass auch ein Zoom
berücksichtigt wird, der zwischen Aufnahmen mit gleicher EXIF-Brennweite
gewandert ist. Die Bildliste markiert gefundene Fotos mit ★; die Bildansicht
zeigt die Mitte (Rektaszension, Deklination), die Zahl der identifizierten
Sterne und das Feld und kreist diese Sterne blau ein. Fotos mit Landschaft
bleiben der übrigen Zuordnung überlassen. Dauert unter einer Sekunde pro Foto;
**Plate-Solving der Himmelsfotos** schaltet es aus.

**Himmelsgitter.** Mit im Sternkatalog gefundenen Fotos zeichnet
**Zeigen ▾ → ⊕ Himmelsgitter** über der Ansicht die Himmelskoordinaten ins Panorama, wie
Sirils Himmelsgitter: Linien der Rektaszension und Deklination mit Zahlen und
Kreise mit den Namen der hellsten Sterne, der Messier- und anderer heller
Deep-Sky-Objekte (beim Hineinzoomen mehr; nur wo ein Foto den Himmel zeigt).
Es beruht auf allen auf den Fotos identifizierten Sternen und folgt daher
Projektion, Neigung und Rollen des Panoramas; wo sich der Himmel zwischen den
Aufnahmen gedreht hat, ist es ungefähr (die Ecke der Ansicht nennt die
Genauigkeit). Es wird nur in der Ansicht gezeichnet, nicht gespeichert.

Das **▾** daneben wählt, was das Gitter zeigt: das **RA-/Dec-Gitter**, ein
**Höhe-/Azimut-Gitter** (Kreise alle 10° vom Horizont aufwärts, die Richtungen
N, NO, O … und die Azimutlinien bis 5° unter den Horizont; richten Sie zuerst
den Horizont aus, die Höhen werden von ihm aus gezählt), die
**Sternbildlinien** zwischen ihren Hauptsternen, die **Namen der Sternbilder**,
die **Grenzen der Sternbilder** (westliche Sternbilder, aus KStars) und die
**Namen von Sternen und Objekten**; mit **Katalognamen** heißen sie
α Persei, M31 und NGC 869 statt Mirfak, Andromedagalaxie und h-Persei-Haufen. Über dem Vordergrund (Bäume, Hügel,
Gebäude) wird das Gitter nicht gezeichnet; **Auch über dem Vordergrund**
zeichnet es überall. Die Farben des Gitters, des Höhe-/Azimut-Gitters und der
Sternbilder stellen Sie unter **Aussehen ▾ → Farben der Markierungen** ein.

**Himmelskoordinaten in FITS.** Ein als FITS gespeichertes Panorama (mit
Bildern, die im Sternkatalog gefunden wurden) enthält auch die
Himmelskoordinaten jedes Pixels, im FITS-Standard (WCS), in seiner Projektion.
Siril, PixInsight, astropy oder DS9 zeigen dann Rektaszension und Deklination
und können es beschriften. Die Genauigkeit ist die des Himmelsgitters (etwa
ein Zehntelgrad); die Meldung nach dem Speichern nennt *mit
Himmelskoordinaten (WCS)*. XISF-Dateien erhalten sie auch (als
FITS-Schlüsselwörter). Ebenso ein im Sternstacking als FITS oder XISF
gespeicherter Stack: das fertige Bild wird an seinem Himmel geplatesolvt (nicht
bei Strichspuren), und das Protokoll sagt, ob es gelang.

**Ein Zoom, der sich verstellt hat.** Nach oben oder unten gerichtet, kann sich
ein Zoomring zwischen den Aufnahmen durch sein eigenes Gewicht drehen. Bei
RAW-Dateien ist die Brennweite jedes Bildes bekannt: Punkte werden in allen
Bildern im gleichen Maßstab gesucht, und die Verfeinerung passt jede Brennweite
einzeln an. Die Statuszeile meldet dann *Der Zoom hat sich zwischen den
Aufnahmen verändert (15–17 mm)*.

**Der sich drehende Himmel.** Der Himmel dreht sich um 15° pro Stunde; Reihen,
die zehn Minuten auseinander liegen, sehen ihn um 2,5° versetzt. Wenn die
Fotos ihren Aufnahmezeitpunkt enthalten (RAW-Dateien, aber auch JPEG, TIFF oder
PNG mit erhaltenen Kameradaten), misst die Verfeinerung diese Drehung aus den Sternpaaren zusammen mit den Paaren am Boden, sodass die Kameras
richtig platziert werden. Die Statuszeile meldet *der Himmel drehte sich
zwischen den Aufnahmen um 14,9°/Stunde*: nahe 15 heißt, es hat geklappt. Beim
Rendern erscheinen die Sterne aller Bilder so, wie sie in einem Moment standen
(der Mitte der Aufnahmen), während Boden und Himmelsleuchten an ihrem Platz
bleiben; an Bäumen und anderen Silhouetten bleibt jedes Bild, wie es
aufgenommen wurde.

**Schaltflächen:**

- **Zuordnen**: ordnet die im Menü Pairs gewählten Paare zu (parallel),
  platziert und verfeinert dann.
- **Paar neu zuordnen**: ordnet nur das angezeigte Paar mit den aktuellen
  Einstellungen neu zu.
- **Paar verwerfen**: verwendet das angezeigte Paar nicht mehr (für eine
  sichtbar falsche Zuordnung); die Platzierung wird ohne es neu berechnet.
- **Alle Schritte ausführen**: Merkmale, Zuordnung, Platzierung und Vorschau in einem.

Die Ansicht **Paarzuordnungen** zeigt zwei Bilder nebeneinander:

- **grüne Linien**: Inlier (richtige Zuordnungen)
- **rote Linien**: Ausreißer. Mit dem Schalter **Ausreißer** ausblenden.

Das Menü **Paar** listet die angenommenen Paare mit ihrer Inlier-Anzahl auf.
Mit *rejected* markierte Paare haben eine Prüfung nicht bestanden; der Text
unter dem Menü nennt den Grund.

**So sieht ein gutes Ergebnis aus:** Dutzende grüne Linien oder mehr, die alle
dieselbe Verschiebung beschreiben, und ein mittlerer Fehler von 1–2 px.

**Nicht verbundene Bilder:** Ein Bild ohne angenommenes Paar zu den übrigen
wird in der Liste mit `NICHT VERBUNDEN` markiert und **nicht ins Panorama
übernommen**, damit es dieses nicht verdirbt. Schalten Sie **nicht verbundene
Bilder zeigen** ein (über dem Bild, nur da, wenn es solche Bilder gibt), um sie
in einer Reihe unter dem Panorama anzuzeigen und mit **Strg + Ziehen** von Hand
zu platzieren.

**Kontrollpunkte von Hand.** Wenn zwei Bilder nicht von selbst zueinander
finden (ein kontrastarmer Himmel, das Gras unter dem Stativ, ein falsch
zugeordnetes Paar), setzen Sie passende Punkte selbst, wie in PTGui:
**✚ Kontrollpunkte…** im Bereich Matching öffnet die beiden Bilder des gezeigten
Paars nebeneinander, jedes mit eigenem Zoom. Andere Bilder wählen Sie mit
**Links** / **Rechts**, oder Sie gehen die Paare mit **◀ Paar** und **Paar ▶**
einzeln durch. Klicken Sie einen Punkt in einem Bild an, dann denselben
im anderen; **an Sternen einrasten** setzt einen Klick in die Mitte des nächsten
Sterns. Für das übliche Modell (Homographie) genügen zwei Punkte; setzen Sie
4–8 über die Überlappung verteilt. Sind genug gesetzt, zeigt eine Linie an jedem
Punkt, wohin die Berechnung ihn legt (lange Linie: falscher Punkt; Rechtsklick
entfernt ihn), und ein gelbes Kreuz zeigt, wo der Partner eines neuen Punkts
liegen sollte. Für Punkte am Himmel zwischen Aufnahmen im Abstand von Minuten
**die Punkte sind Sterne** ankreuzen. **✔ Punkte verwenden** bildet das Paar: es
ersetzt jedes andere Ergebnis für diese zwei Bilder, bleibt bei erneutem
Matching erhalten (**Paar neu zuordnen** ersetzt es), wird von der Verfeinerung nie
verworfen und im Projekt gespeichert.

Sie können auch zuerst mehrere Punkte in einem Bild anklicken und dann dieselben
Punkte im anderen, in derselben Reihenfolge: Punkte ohne Partner sind gelb und
nummeriert. Noch nicht verwendete Punkte bleiben erhalten, wenn Sie den Editor
schließen oder ein anderes Paar zeigen (bis zum Beenden des Programms): Öffnen
Sie dieselben zwei Bilder wieder, und sie sind da.

**Ihre Punkte entscheiden.** Wo die gesetzten Punkte den automatisch gefundenen
Paaren widersprechen, folgen die Fotos Ihren Punkten; automatische Paare, die
dann weit daneben liegen, verwirft die Verfeinerung (bei eingeschaltetem
**verfeinern**). Die Statuszeile sagt, wie gut Ihre Punkte passen. Liegt ein Foto
am falschen Platz und bleibt dort, oder bewegt sich stattdessen sein Nachbar,
setzen Sie Punkte zwischen diesem Foto und **zwei** seiner Nachbarn: Ein Paar
allein verrät nicht, welches seiner beiden Fotos falsch liegt. Passen Ihre Punkte
nicht, obwohl jeder in beiden Fotos dasselbe markiert, wenden Sie **Paar
verwerfen** auf ein falsches Paar dieser Fotos an.

### 4.4 Schritt 3: Projektion (Projection)

Wie die einzelnen Projektionen aussehen, beschreibt das Kapitel
[Projektionen](#6-projektionen).

| Element | Bedeutung |
|---|---|
| **Projektionsmenü** | 14 Projektionen, siehe [Projektionen](#6-projektionen) |
| **Brennweite (× auto)** | Die Brennweite wird aus den Zuordnungen geschätzt. Dieser Regler skaliert sie. Wirkt das Panorama seitlich gestaucht oder gedehnt, probieren Sie Werte zwischen 0,8 und 1,2. |
| **Gieren (°)** | Dreht das ganze Panorama nach links oder rechts: bestimmt, welche Richtung in der Mitte liegt. Nützlich bei 360°-Panoramen (z. B. damit das Zentrum der Milchstraße in der Mitte statt am Rand liegt). Geht das Panorama nicht ganz herum und würde eines seiner Enden abgeschnitten am anderen Rand erscheinen, stellt das Programm den Wert selbst ein; ein von Ihnen gesetzter Wert bleibt. |
| **Neigung (°)** | Neigt das ganze Panorama nach oben oder unten. Damit **begradigen Sie einen gebogenen Horizont** (etwa wenn die Kamera nach unten zeigte). |
| **Rollen (°)** | Dreht das ganze Panorama. Damit richten Sie einen schiefen Horizont aus. |
| *Feineinstellung* | Yaw, Pitch und Roll haben je einen Regler, ein Zahlenfeld und **◀ ▶**. Die Regler für Pitch und Roll sind nahe 0° fein (wo Korrekturen meist liegen) und weiter außen grob. Langsames Ziehen am Zahlenfeld ergibt 0,02° pro Pixel; per Klick lässt sich der Wert eintippen; ein Doppelklick setzt 0°. **◀ ▶** gehen in Schritten von 0,1° (mit Umschalt 1°). |
| **⟷ Auto-Horizont** | Findet den Horizont in der Vorschau und stellt Neigung und Rollen so ein, dass er gerade ist (Gieren bleibt). Siehe unten. |
| **✎ Horizont von Hand** | Klicken Sie selbst Punkte entlang des Horizonts, dann **✔ Horizont ausrichten**. Siehe unten. |
| **⊙ Punkt zentrieren** | Klicken Sie auf einen Punkt des Panoramas: Yaw und Pitch drehen ihn in die Mitte der Ansicht; Roll bleibt. Siehe unten. |
| **Brennweite / Gieren / Neigen / Rollen zurücksetzen** | Setzt diese vier Regler zurück. |

Der Titel der Ansicht zeigt Panoramagröße, Brennweite in Pixeln, Bildwinkel des
Referenzbilds und den typischen Ausrichtungsfehler.

Diese Elemente aktualisieren die Vorschau sofort (sobald eine Vorschau
existiert).

**Den Horizont automatisch geraderichten.** Ein Panorama hat selten einen
geraden Horizont: zeigte das Referenzfoto etwas nach oben oder unten, biegt sich
der Horizont zu einer Welle oder einem U, und ein schiefes Stativ neigt ihn.
**⟷ Auto-Horizont** findet in der Vorschau den Himmelsrand (wo Himmel und Boden
sich treffen, Spalte für Spalte), glättet ihn mit einer Kurve 4. Ordnung
(einzelne Bäume, Hügel und Lampen zählen weniger) und dreht die Ansicht
(**Neigung** und **Rollen**; **Gieren** bleibt), bis jeder seiner Punkte gleich
hoch liegt. Auf der Kugel ist das exakt: ein waagerechter Horizont ist eine
Gerade quer durch ein zylindrisches, sphärisches, Mercator-, Hammer- oder
Mollweide-Panorama; geradlinig legt ihn auf die Mittellinie, die einzige
Stelle, an der er dort gerade ist. Der gefundene Horizont wird als grüne Linie
gezeichnet (mit **Überlagerungen** an), so sieht man ihn gerade werden; die
Statuszeile sagt, wie weit er daneben lag. Rückgängig (Strg+Z) holt die alten
Winkel zurück. Der Himmelsrand ist die Silhouette, nicht immer der echte
Horizont: in einem Panorama schmaler als 90° sähe ein Hang wie eine Neigung
aus, daher wird dort ein Rollen über 8° nicht angewendet. In einem Panorama
breiter als 200° ist der Horizont ein Kreis um die Kamera: dort gilt der Kreis,
auf dem die Kanten zwischen Hell und Dunkel der meisten Spalten liegen, sodass
helles Gras oder ein Weg unter der Silhouette nicht täuscht.

**Den Horizont von Hand markieren.** Wo die Silhouette nicht der Horizont ist
(Hügel, eine Stadt, Nebel), markieren Sie ihn mit **✎ Horizont von Hand**:
klicken Sie 2 oder mehr Punkte entlang des Horizonts im Panorama, über seine
Länge verteilt (Rechtsklick entfernt den nächsten). Eine Kurve wird durch sie
gelegt (4. Ordnung; durch 4 Punkte 3. Ordnung); **✔ Horizont ausrichten** (oder
Eingabe) richtet ihn wie oben aus, Esc bricht ab.

**Zwei Punkte genügen** für einen Horizont, der gerade, aber geneigt ist: die Gerade durch sie setzt den Roll; 4 oder mehr folgen einem gebogenen Horizont. **⊙ Punkt zentrieren**: Klicken Sie auf einen Punkt des Panoramas (am Horizont, eine Bergspitze, ein Gebäude), und Yaw und Pitch drehen die Ansicht so, dass er in die Mitte kommt, bei zylindrischer oder sphärischer Ansicht auf Horizonthöhe. **▦ Gitter** über der Ansicht legt ein Gitter gerader Linien darüber (nur Ansicht), um zu beurteilen, ob Horizont und Senkrechte gerade geworden sind.

Beides gibt es nur, wo ein waagerechter Horizont gerade sein kann: geradlinig,
zylindrisch, sphärisch, Mercator, Hammer und Mollweide, nicht für Little
Planet, Tunnel, Fischauge, stereografisch oder die transversalen Projektionen.

### 4.5 Schritt 4: Zusammensetzen (Compose)

| Element | Bedeutung |
|---|---|
| **Überblendung** | *Erweitert.* **intelligent** (Standard): Mehrband-Überblendung mit Geisterbild-Entfernung. Feine Details stammen an jeder Stelle aus einem einzigen Bild, sodass keine Doppelbilder von Menschen, Lichtern oder nahen Objekten entstehen. Helligkeitsunterschiede werden über eine breite Zone überblendet, sodass keine harten Übergänge entstehen. Wo sich überlappende Bilder widersprechen (etwas hat sich bewegt), wird der ganze Bereich aus einem Bild übernommen. **weiche Überblendung**: einfaches weiches Mischen; zeigt Geisterbilder, wo sich etwas bewegt hat. **Naht**: jedes Pixel aus dem zentralsten Bild; keine Geisterbilder, aber harte Übergänge. **Mittelwert**: einfacher Mittelwert; hauptsächlich zum Prüfen der Ausrichtung. |
| **Vorschaugröße (px)** | *Erweitert.* Größe der Vorschau (längere Seite). Größer ist schärfer, aber langsamer. Beim Hineinzoomen werden Details ohnehin nachberechnet (siehe [In der Ansicht navigieren](#5-in-der-ansicht-navigieren)). |
| **Belichtung (EV)** | Hellt das ganze Panorama auf oder dunkelt es ab, von −3 bis +8 EV (+1 EV = doppelt so hell). Dunkle Astro-Panoramen brauchen oft +1,5 bis +4. |
| **Helligkeit (Ausw.)** | *Erweitert → Ein Foto korrigieren.* Helligkeitsfaktor der **ausgewählten** Bilder. |
| **nicht verbundene Bilder zeigen** | Über dem Bild, nur wenn Bilder nicht verbunden sind. Zeigt sie in einer Reihe unter dem Panorama, zum Platzieren von Hand; solange sie gezeigt werden, sind sie auch in der gespeicherten Datei. |
| **Automatische Belichtung** | Setzt **Belichtung** anhand der aktuellen Vorschau: typische Helligkeit auf Mittelgrau, ohne mehr als die hellsten 0,5 % (Sterne, Lampen) zu beschneiden. |
| **Angleichen** | Macht die Fotos dort, wo sie sich überlappen, gleich hell und gleich farbig: Helligkeits- und Farbfaktoren je Foto, gemessen über die ganzen Überlappungen, auch im glatten Himmel (ausgebrannte Stellen und ziehende Wolken zählen nicht). Handys ändern Belichtung und Weißabgleich von Aufnahme zu Aufnahme, was als fleckiger Himmel sichtbar wird. **nach dem Zuordnen** (anfangs angehakt) macht es nach jedem Zuordnen von selbst, außer bei Fotos des Nachthimmels, wo **◌ Vignettierung** es besser macht. **↺ Wie aufgenommen** nimmt die Faktoren weg. |
| **◌ Vignettierung** | Misst die dunkleren Ecken der Fotos (Vignettierung) in den Überlappungen, zusammen mit der Helligkeit jedes Fotos, und entfernt beides: keine Streifen in klarem blauem oder nächtlichem Himmel, wo sich die Fotos treffen. Ein Verlauf für alle Fotos (ein Objektiv). Erneut klicken schaltet es ab; es wird im Projekt gespeichert. **Vignettierung: Ecken dunkler (EV)** (Erweitert) darunter setzt die Stärke von Hand, auch ohne Messung (dann ein einfacher Abfall); **Vignettierung ±** unter *Ausgewähltes Bild korrigieren* ändert den Anteil eines Fotos (−1 keine, +1 doppelt). **Verläufe je Foto** (eingeschaltet) misst auch den eigenen Verlauf jedes Fotos, eine Seite heller als die andere, und nimmt ihn heraus: für Nähte, wo der Himmel während der Aufnahme auf einer Seite heller wurde (eine Stadt, die Dämmerung, der Mond), für einen Reflex oder ein Objektiv, das auf einer Seite dunkler ist. Nur was die Fotos unterscheidet, wird herausgenommen; der eigene Verlauf des Himmels bleibt (für die spätere Hintergrundextraktion). Die Statuszeile nennt den größten gefundenen Verlauf. |
| **Verschiebungen zurücksetzen** | Macht alle manuellen Verschiebungen rückgängig. |
| **Automatisch beschneiden** | Beschneidet das Panorama auf das größte Rechteck, das vollständig von Bildern bedeckt ist, sodass die schwarzen, ausgefransten Ränder verschwinden. Die Vorschau zeigt dann das beschnittene Ergebnis, und **Panorama speichern…** speichert es. Die Statuszeile nennt, wie viel vom Panorama erhalten bleibt. Richten Sie zuerst den Horizont aus (Pitch, Roll); von einem gebogenen Panorama bleibt nur ein schmaler Streifen. |
| **Zuschnitt aufheben** | Hebt den Beschnitt auf. Der Beschnitt wird auch automatisch aufgehoben, wenn Sie etwas ändern, das die Bilder verschiebt (Projektion, Brennweite, Yaw, Pitch, Roll, Verschiebungen, Zuordnung). |
| **✂ Zuschnitt** (über der Ansicht) | Den Teil des Panoramas markieren, der bleibt: einen Rahmen aufziehen, an Kanten oder Ecken anpassen, innen ziehen zum Verschieben, dann **✂ Zuschnitt: fertig** (Esc bricht ab). Nur dieser Teil wird berechnet und gespeichert: ein großes Panorama braucht weniger Speicher, und zum bloßen Zuschneiden ist der Tab Nachbearbeitung nicht nötig. Aufheben wie beim automatischen Zuschnitt; er entfällt, wenn sich die Geometrie ändert. |
| **⬇ Speichern und nachbearbeiten…** (Speicherkasten unten rechts) | Speichert das Panorama und öffnet es dann im Tab Nachbearbeitung. |
| **◧ Leere Bereiche füllen** (Schritt 4) | Füllt leere Ecken und Ränder mit erfundenem Himmel und Boden (automatisch ergänzen), siehe unten. |
| **Nudge ← ↑ ↓ →** | *Erweitert → Ein Foto korrigieren.* Verschiebt das aktuelle Bild um ein Vorschau-Pixel (siehe unten). |
| **Ausgewähltes Bild korrigieren** | *Erweitert → Ein Foto korrigieren.* Dreht das ausgewählte Bild von Hand um seine eigene Mitte und ergänzt seine Objektivverzeichnung (k1, k2), siehe unten. |

In der Ansicht **Panorama** wird der Umriss jedes Bildes gezeichnet und
nummeriert:

- **dicke orange Linie**: das aktuelle Bild
- **hellblau gestrichelt**: weitere ausgewählte Bilder
- **cyan Zickzack**: das Referenzbild
- **dünn weiß**: die übrigen Bilder
- **gelbe Linien** von Mitte zu Mitte: die zur Platzierung verwendeten Verbindungen

Mit dem Schalter **Überlagerungen** in der Werkzeugleiste blenden Sie diese aus und
sehen das Panorama selbst.

**Ein Klick in einen Umriss** wählt das Bild aus (funktioniert auch mit
ausgeblendeten Überlagerungen).

**Bilder von Hand verschieben:** **Strg** gedrückt halten und ein Bild ziehen,
oder die Pfeiltasten bzw. die **Auswahl verschieben**-Schaltflächen verwenden. Das Bild
bewegt sich zusammen mit den Bildern, die weiter vom Referenzbild entfernt an
ihm hängen (entlang der gelben Verbindungen). Das Referenzbild bewegt sich
nicht; das ganze Panorama verschieben Sie mit Pitch und Roll.

**Ein Bild korrigieren.** **Ausgewähltes Bild korrigieren** (unter den
Nudge-Knöpfen) dreht das ausgewählte Bild um seine eigene Mitte (**Drehung
(°)**), für ein Foto, das gegen seine Nachbarn etwas verdreht ist, und ergänzt
seine Objektivverzeichnung: **Verzeichnung k1 +** biegt gerade Linien (− Tonne,
+ Kissen), **Verzeichnung k2 +** wirkt vor allem in den Ecken; mit dem
umgekehrten Vorzeichen von k1 korrigiert es die wellenförmige Verzeichnung.
Darunter stehen die Werte, die die Verfeinerung gefunden hat. Die Korrekturen
gelten für alle ausgewählten Bilder; **Verzeichnung auf alle Bilder** gibt
jedem Bild dieselben k1 und k2 (ein Objektiv), **Zurücksetzen** entfernt sie.
Sie lassen sich rückgängig machen, werden im Projekt gespeichert, und eine neue
Verfeinerung behält sie.

**Quellbild-Masken.** Wo die Überblendung das falsche Foto wählt (ein Baum oder
eine Person, die sich bewegt haben, ein Auto, ein Geist), sagen Sie ihr, welches
sie nehmen soll: **✐ Quellbild-Masken** über der Ansicht. Umschalt+Klick ins
Panorama wählt das Bild unter dem Zeiger (erneuter Umschalt+Klick: das nächste
Bild dort; sein Umriss wird in seiner Farbe gezeichnet), oder tippen Sie seine
Nummer ein. Malen Sie dann mit der linken Maustaste, wo dieses Bild verwendet
werden muss; die rechte radiert. Jedes Bild hat seine eigene Maske, malen Sie
also so viele Bilder wie nötig (die Zeile unter den Knöpfen listet sie; ✕
entfernt eine). Die Masken werden getönt und nummeriert gezeigt, die Vorschau
erneuert sich nach jedem Strich, und der Rand ist weich, sodass der Wechsel
nahtlos ist. Masken gehören zum Bild (sie bleiben an ihrem Platz, wenn Sie die
Projektion oder den Zuschnitt ändern), lassen sich rückgängig machen und werden
im Projekt gespeichert.

**Leere Bereiche füllen (Auto-Complete).** **◧ Leere Bereiche füllen** in
Schritt 4 füllt die Teile des Rechtecks, die kein Foto abdeckt (leere Ecken und
Ränder; innerhalb des Zuschnittrahmens, falls vorhanden), mit erfundenem
Inhalt, der an die Umgebung anschließt, wie Microsoft ICE es tut: der Himmel
setzt sich mit seiner Helligkeit und Farbe fort, mit Sternen und Korn aus den
Fotos, der Boden mit seinem Gras. Jeder kleine Teil des leeren Bereichs nimmt
das ähnlichste Stück der Fotos, von grob zu fein, und in voller Größe wird das
fotografierte Detail hineinkopiert. Die Vorschau zeigt es, das Speichern macht
es in voller Größe (die Meldung sagt, welcher Anteil ergänzt wurde). Es passt
für einen Himmel, der oben etwas knapp ist, oder einen ausgefransten Rand; ein
großer leerer Bereich wird ein plausibler, aber erfundener Himmel. Es ist
erfunden: vor dem Veröffentlichen prüfen und, wo es darauf ankommt
(Wettbewerbe, Wissenschaft), angeben. Solange es an ist, sagt es eine orange Zeile über der Ansicht, und eine FITS- oder XISF-Datei erhält keine Himmelskoordinaten (die erfundenen Sterne sind nicht echt).

### 4.6 Schritt 5: Histogramm-Streckung (Stretch)

Dieser Schritt erscheint im Nacht-Modus (auch mit **Einfach**).

Astronomische Bilder (und dunkle RAW-Umwandlungen) sind meist **linear**: Die
interessanten Details liegen in den dunkelsten paar Prozent des
Helligkeitsbereichs, und das Bild wirkt fast schwarz. Die Histogramm-Streckung
macht sie sichtbar.

| Element | Bedeutung |
|---|---|
| **Histogramm** | Helligkeitsverteilung der Panorama-Vorschau (in der Ansicht Panorama) bzw. des aktuellen Bildes (in den anderen Ansichten), logarithmisch. Die **blaue Linie** markiert den Schwarzpunkt, die **weiße Linie** den Weißpunkt, und die **orange Kurve** zeigt, wie die Eingangshelligkeit (links nach rechts) auf die Ausgangshelligkeit (unten nach oben) abgebildet wird. |
| **Schwarzpunkt** | Alles mit dieser oder geringerer Helligkeit wird schwarz. Knapp unter den Himmelshintergrund setzen (linker Rand des Hauptgipfels im Histogramm). |
| **Mitteltöne** | Hellt die Mitteltöne auf (kleinere Werte) oder dunkelt sie ab (größere Werte), ohne zu beschneiden. 0,5 ist neutral. Deep-Sky-Bilder brauchen typischerweise 0,005–0,05. |
| **Weißpunkt** | Alles mit dieser oder höherer Helligkeit wird weiß. |
| **Automatisch strecken** | Setzt alle drei Werte anhand des aktuellen Histogramms: Schwarzpunkt knapp unter dem Himmelshintergrund, Mitteltöne so, dass der Hintergrund bei etwa 25 % Grau landet (dasselbe Prinzip wie die automatische Bildschirmstreckung in PixInsight). |
| **Strecken zurücksetzen** | Zurück zu keiner Streckung (0 / 0,5 / 1). |

- Die Streckung ändert nur, wie Bilder **angezeigt** werden und wie das
  Panorama als TIFF, PNG oder JPEG gespeichert wird. Die Zuordnung arbeitet
  immer mit den Originaldaten.
- **FITS-Dateien** werden beim Laden automatisch zur Anzeige gestreckt,
  basierend auf allen geladenen FITS-Bildern zusammen.
- Änderungen der Streckung wirken sofort; nichts muss neu berechnet werden.
- **Belichtung** wird vor der Streckung angewendet.

**Ansicht: was Sie sehen und was gespeichert wird.** **Ansicht** über der
Vorschau wählt, wie das Panorama auf dem Bildschirm gezeigt wird. **Wie gespeichert** (die
Voreinstellung) zeigt, was **Panorama speichern…** schreibt: das gestreckte Bild oder, wenn
die Datei lineare Daten erhält, diese Daten nur für den Bildschirm aufgehellt.
Die übrigen Einträge sind die Anzeigemodi von Siril: *Linear*, *Logarithmus*,
*Quadratwurzel*, *Quadriert*, *Asinh*, *AutoStretch* oder
*Histogrammausgleich*, mit **Low** und **High**: Werte unter Low sind schwarz,
über High weiß (für schwache lineare Daten High um 0,01–0,1 versuchen; ↺ setzt
sie zurück). Sie ändern nur den Bildschirm, nie die Datei, und daneben bleibt
der orange Hinweis **nur Ansicht**; Änderungen der Streckung zeigen sich in ihnen
nicht, beurteilen Sie die Streckung also in **Wie gespeichert**. Im Nachtmodus sagt eine
Zeile unter der Werkzeugleiste, was die Datei enthalten wird. Enthält sie
lineare Daten, ist **5 · Strecken** ausgegraut, weil die Streckung nicht in der Datei
wäre: wählen Sie über **Panorama speichern…** **Gestreckt (zum Ansehen)**, um gestreckt zu speichern. Siehe *Was
Sie sehen und was gespeichert wird* in Kapitel 13. Das Ergebnis des
Sternstackings und der Tab Nachbearbeitung haben dasselbe Menü.

### 4.7 Rückgängig, Wiederherstellen und Projekte

**Rückgängig / Wiederherstellen:** **↶** und **↷** über der Ansicht
oder **Strg+Z** und **Strg+Y** (auch **Strg+Umschalt+Z**). Die Statuszeile
nennt, was rückgängig gemacht wurde, z. B. *„Undone: Pitch (°) 0 → 10“*.

- Rückgängig machen lässt sich: jeder Regler, jedes Menü und jeder Schalter
  der Einstellungen; Hinzufügen, Entfernen und Umsortieren von Bildern;
  Zuordnungsergebnisse (Match, Re-match, Discard); das Referenzbild; manuelle
  Verschiebungen; Helligkeit; automatischer Beschnitt.
- Ein Ziehen am Regler zählt als **ein** Schritt, egal wie lange Sie ziehen.
  Änderungen an zwei verschiedenen Elementen sind immer zwei Schritte.
- Entfernte Bilder bleiben für das Rückgängigmachen im Speicher und sind
  daher sofort wieder da, samt ihrer Zuordnungsergebnisse.
- Die letzten 100 Schritte werden behalten. Nicht rückgängig zu machen:
  reine Anzeigedinge (Zoom, gewählte Ansicht, Überlagerungen), *RAW über* und
  *half size* sowie das Speichern von Dateien.

**Projekte:** **Projekt speichern…** (oben in der linken Spalte) schreibt eine
Projektdatei mit der Endung **`.ppr`**. **Projekt öffnen…** lädt sie wieder.
Sie können den Pfad einer `.ppr`-Datei auch in das Pfadfeld tippen und
Enter drücken oder das Programm damit starten:
`panostitch mein_pano.ppr`. Projekte älterer Versionen
(`.panoproj`) öffnen sich weiterhin, und beim Speichern behalten sie ihren Namen.

Ein Projekt speichert:

- die Bilder (vollständiger Pfad und Pfad relativ zur Projektdatei)
- alle Einstellungen: Regler, Menüs, Schalter, einschließlich der Streckung
- die Zuordnungsergebnisse, sodass nichts neu zugeordnet werden muss
- manuelle Verschiebungen, Helligkeitsfaktoren, das Referenzbild und den
  Beschnitt
- *RAW über* und *half size*, damit die Bilder wieder genauso geladen werden

Die Bilder selbst sind **nicht** enthalten; sie werden aus ihren Dateien
geladen. Verschieben Sie die Fotos zusammen mit der Projektdatei (z. B. den
ganzen Ordner), werden sie über den relativen Pfad gefunden. Fehlende Dateien
werden gemeldet und ausgelassen.

Die Einstellungen stehen als lesbarer Text in der Datei (TOML-Format); die
Zuordnungspunkte sind gepackt und brauchen etwa 15 kB pro Bild. Projekte aus
Versionen vor 0.6 lassen sich weiter öffnen und werden beim erneuten Speichern
kleiner. Version 0.5 öffnet ein Projekt aus Version 0.6, ordnet die Bilder aber
neu zu.

---

## 5. In der Ansicht navigieren

| Aktion | Maus | Tastatur | Schaltfläche |
|---|---|---|---|
| Verschieben | mit der **linken** Taste ziehen | Pfeiltasten (Ansichten Image und Pair) | |
| Hineinzoomen | Mausrad nach oben | `+` | **Zeigen ▾ +** |
| Herauszoomen | Mausrad nach unten | `-` | **Zeigen ▾ −** |
| Zoom zurücksetzen | | `F`, `0` oder `Pos1` | **Einpassen** |
| Bild auswählen (Ansicht Panorama) | in seinen Umriss klicken | | |
| Umrisse, Nummern, Verbindungen ein/aus | | | Schalter **Überlagerungen** |
| Bild verschieben (Ansicht Panorama) | **Strg + Ziehen** | Pfeiltasten (`Umschalt` = 10 Schritte) | **← ↑ ↓ →** |
| Rückgängig | | `Strg+Z` | **↶** |
| Wiederherstellen | | `Strg+Y` oder `Strg+Umschalt+Z` | **Wiederholen** |

Die Schaltflächen **Bild + Merkmale**, **Paarzuordnungen** und **Panorama**
wechseln zwischen den drei Ansichten.

**Weitere Tastenkürzel** (zeigt der Tooltip einer Schaltfläche):

| Tasten | Panorama-Stitcher | Sterne stacken |
|---|---|---|
| `Strg+Enter` | **Alle Schritte ausführen** | **Start** |
| `P` / `Strg+P` | `P`: **Vorschau** | `Strg+P`: **Schnellvorschau** |
| `Strg+S` | Projekt speichern (in die offene Projektdatei sofort; beim ersten Mal mit Namensabfrage) | ebenso |
| `Strg+Umschalt+S` | **Panorama speichern…** | |
| `Strg+O` | **Projekt öffnen…** | ebenso |
| `Esc` | | laufendes Stacking abbrechen |
| `F` | Bild in die Ansicht einpassen | ebenso |

Unter macOS `Cmd` statt `Strg`.

**Beim Schließen des Fensters** wird zuerst gefragt, wenn ein Stacking läuft
oder die Arbeit in einem Tab nicht in einer Projektdatei gespeichert ist. Sie
können dann das Projekt speichern, trotzdem beenden oder abbrechen.

**Scharfer Zoom:** Die Vorschau ist ein verkleinertes Bild. Wenn Sie in das
Panorama hineinzoomen und kurz warten, wird der sichtbare Bereich in
Bildschirmauflösung aus den Originalbildern neu berechnet. So lassen sich
feine Details und Übergänge prüfen.

---

## 6. Projektionen

Ein Panorama umfasst mehr, als ein flaches Foto zeigen kann, daher muss das
Programm die Ansicht auf eine Ebene *projizieren*. Jede Projektion verzerrt
etwas:

| Projektion | Wirkt wie | Am besten für | Grenzen |
|---|---|---|---|
| **geradlinig** | ein normales Foto: gerade Linien bleiben gerade | schmale Panoramen (bis ~100°), Architektur, Teleskop-Mosaike | mit wachsendem Bildwinkel werden die Ränder extrem gedehnt |
| **zylindrisch** | waagerechte Linien biegen sich, senkrechte bleiben senkrecht | die meisten waagerechten Panoramen | nicht für hohe Aufnahmen (oben und unten gedehnt) |
| **sphärisch** (sphärisch, equirektangular) | wie zylindrisch, aber vertikal weniger gedehnt | sehr breite oder 360°-Panoramen, Panorama-Viewer | gerade Linien krümmen sich |
| **Mercator** | zwischen zylindrisch und sphärisch | breite Panoramen mit etwas Höhe | Dehnung nahe dem oberen und unteren Rand |
| **stereographisch** (stereografisch) | fischaugenähnlich, Formen bleiben rund | sehr große Bildwinkel, kreative Aufnahmen | starke Krümmung |
| **transversal zylindrisch** | zylindrisch, auf die Seite gelegt: senkrechte Linien biegen sich, waagerechte bleiben gerade | **senkrechte Panoramen** (Horizont bis Zenit), der aufgerichtete Milchstraßenbogen | nicht für breite waagerechte Schwenks (sie laufen über den oberen und unteren Rand) |
| **transversaler Mercator** (transversal Mercator) | wie transversal zylindrisch, seitlich weniger gedehnt | senkrechte Panoramen mit etwas Breite | wie oben |
| **Fisheye** (Fischauge, abstandstreu) | rundes Bild, Abstand zur Mitte proportional zum Winkel | **Ganzhimmelansichten**: mit Pitch so neigen, dass der Zenit in der Mitte liegt | Ränder gestaucht |
| **Fisheye flächentreu** (Fischauge, flächentreu) | rundes Bild, das Flächenverhältnisse erhält | Ganzhimmelansichten, so wie die meisten Fischaugenobjektive abbilden | Ränder stärker gestaucht |
| **kleiner Planet** | der Boden in der Mitte, der Himmel als Ring darum | 360°-Panoramen mit Boden, kreativ | das Panorama muss weit nach unten reichen |
| **Tunnel** | der Himmel in der Mitte, der Horizont darum | 360°-Nachthimmel, Sternspuren, Bäume von unten | das Panorama muss weit nach oben reichen |
| **orthographisch** (orthografisch) | eine Kugel von außen gesehen | kreativ; zeigt eine Hälfte der Kugel | die Ränder sind stark gestaucht |
| **Hammer** (Hammer–Aitoff) | ovale Karte der ganzen Kugel mit richtigen Flächenverhältnissen | Panoramen der ganzen Kugel als ein Bild, Ganzhimmel-Sternkarten | Formen am Rand verzerrt |
| **Mollweide** | ovale flächentreue Karte, an den Polen flacher | wie Hammer; die klassische Ganzhimmelkarte der Astronomie | Formen am Rand verzerrt |

Sieht der Horizont wie ein Lächeln oder ein Stirnrunzeln aus, passen Sie
**Neigung** an. Ist er schief, passen Sie **Rollen** an. **Gieren** dreht die Ansicht
seitlich. Bei Fischauge, kleinem Planeten und Tunnel bestimmt Pitch, was in
der Mitte liegt.

---

## 7. Tipps für gute Panoramen

- **Überlappung** benachbarter Aufnahmen von 30–50 %, auch zwischen den Reihen.
  Bei Teleskop-Mosaiken genügen meist 15–25 %.
- **Drehen Sie die Kamera** um das Objektiv, nicht um sich selbst. Wenn
  möglich, ein Stativ verwenden, am besten mit Panoramakopf.
- **Belichtung, Weißabgleich und Fokus fixieren** (manueller Modus), damit alle
  Bilder zusammenpassen.
- **Den Zoomring abkleben** bei Nachtpanoramen: Nach oben gerichtet kann ein
  Zoom wandern. PanoStitch kommt damit zurecht, aber eine feste Brennweite passt
  am besten zusammen.
- Bewegte Objekte in den Überlappungsbereichen vermeiden oder nur in einer
  Aufnahme festhalten.
- **Kamera waagerecht halten.** Eine geneigte Kamera biegt den Horizont
  (Korrektur mit Pitch und Roll).
- Bei langen Serien das Ergebnis zuerst mit eingeschaltetem **halbe Größe**
  prüfen.
- Wenn Sie Bilder ordnerweise laden, speichern Sie das Ergebnis nicht in den
  Ordner der Quellbilder. Dateien namens `panorama…` werden übersprungen,
  andere Namen aber nicht.

---

## 8. Sterne stacken

Der Reiter **Sterne stacken (Landschaft / Spuren)** (im Nacht-Modus) vereint viele
Aufnahmen derselben Szene zu einem Bild: einem rauscharmen Himmel mit scharfen
Sternen oder zu Strichspuren. Er ist für Landschafts-Astrofotografie gedacht:
Die Kamera steht auf einem Stativ, der Himmel bewegt sich zwischen den
Aufnahmen, der Vordergrund nicht.

Er arbeitet wie Sequator, mit dem, was Sequator fehlt: Bias- und
Flat-Dark-Bilder, lineare 32-Bit-Ausgabe, ein eigenes Vordergrundbild,
Strichspuren ohne Lücken, automatische Himmelserkennung und keine Blackbox:
Jede Aufnahme wird vermessen und bewertet, ein Diagramm zeigt die Messwerte,
und ein Protokoll listet jeden Schritt mit dem, was er getan hat, und seiner
Dauer.

```
┌──────────────────────┬───────────────────────────────────┬─────────────────────────┐
│ Fotos                │ [Basisbild] [Ergebnis]            │ Nach dem Stacken        │
│  Lights              │ [Bildbericht]                     │  Hintergrund, Farbe     │
│  Basisbild           │                                   │  Farbrauschen           │
│  ▸ Darks, Flats …    │   Basisbild (hier den Himmel      │  Lichtverschmutzung     │
│  Hinzufügen …        │   markieren), Ergebnis wie        │  Helligkeit, Ton …      │
│  Gruppenoptionen     │   gespeichert, oder Bildbericht   │                         │
│                      │                                   │ ── immer sichtbar ───   │
│ Was entstehen soll   │                                   │ Speichern als Name Typ  │
│  Vorgabe             │                                   │ [Ordner…]               │
│  Komposition         │                                   │ was die Datei enthält   │
│  Himmelsregion       │                                   │ [Vorschau] [Start]      │
│  ▸ Erweitert         │ Statuszeile                       │ [Ergebnis speichern…]   │
└──────────────────────┴───────────────────────────────────┴─────────────────────────┘
```

**Klicken Sie auf einen Eintrag** in der Eingabeliste oder der
Einstellungsliste: Darunter erscheinen seine Optionen und eine Erklärung.

**Vorgaben** (über der Einstellungsliste) stellen alles für ein typisches
Motiv mit einem Klick ein: **Milchstraßen-Landschaft** (Vordergrund eingefroren,
Himmelsregion automatisch erkannt, Verzeichnungskorrektur,
Lichtverschmutzung), **Strichspuren** (Lücken gefüllt) und **Deep sky
(telescope)** (das ganze Bild ist Himmel, Hintergrundextraktion,
Farbkalibrierung, automatische Streckung). Jede Einstellung lässt sich
weiterhin ändern. Während eines Laufs zeigt ein Fortschrittsbalken unter der
Ansicht den Schritt, die vergangene Zeit und die geschätzte Restzeit. Am Ende
erscheint oben im rechten Bereich ein kurzer **Bericht**: wie viele Bilder von
wie vielen gestackt wurden (ausgelassene und ausgeschlossene mitgezählt), die
Kalibrierbilder, die benötigte Zeit, die Größe des Ergebnisses und die
gespeicherte Datei mit ihrer Größe, oder was schiefging. × schließt ihn.

### 8.1 Schnellstart

1. Markieren Sie **Lights**, klicken Sie auf **Hinzufügen…** und wählen Sie die
   Himmelsaufnahmen (oder tippen Sie einen Datei- oder Ordnerpfad in das
   Pfadfeld und drücken Sie Enter).
2. Markieren Sie **Himmelsregion**, wählen Sie **Grenzlinie** und ziehen Sie in
   der Basisbild-Ansicht eine Linie entlang des Horizonts, oder klicken Sie
   auf **Himmel erkennen** und korrigieren Sie die Maske mit dem Pinsel. Sterne
   werden nur im Himmel gesucht.
3. Klicken Sie auf **Schnellvorschau**: ein kleines, schnelles Ergebnis aus
   höchstens 10 Aufnahmen, um die Einstellungen zu prüfen. Es wird nichts
   gespeichert.
4. Sehen Sie sich den Kasten unten rechts an, der immer sichtbar bleibt: Unter
   **Speichern als** einen Dateinamen (oder einen ganzen Pfad) eintippen oder
   einen vorgeschlagenen Namen in der Liste daneben wählen, in der zweiten Liste
   den Dateityp, mit **Ordner…** den Ordner (Vorgabe: `stacked.tif` neben der
   ersten Himmelsaufnahme). Existiert die Datei schon, heißt die neue
   `stacked_2.tif`, und der Kasten sagt es (**sie ersetzen** überschreibt die
   alte). Ein Name, den Sie selbst eingeben oder wählen, bleibt, mit einer
   Warnung, wenn es ihn schon gibt; **nächster freier Name** hängt eine Nummer
   an. Das ist in allen Tabs gleich. Ein Satz sagt, was die Datei
   enthalten wird. Reicht der Platz für die Bilder nicht, erscheint eine orange
   Zeile (⚠); wie viel sie brauchen, steht im Hinweis, wenn die Maus auf
   **▶ Start** ruht. Dann klicken Sie auf **▶ Start**.
5. Passen Sie rechts die Nachbearbeitung an; das Ergebnis ändert sich sofort.
   **Ergebnis speichern…** speichert es erneut mit den neuen Einstellungen.
   Ist das Ergebnis nicht mehr das, was in der Datei steht, erscheint neben der
   Taste *seit dem Speichern geändert*.

### 8.2 Eingabedateien

| Eintrag | Was aufnehmen |
|---|---|
| **Lights** (*Sternbilder* im einfachen Modus) | Die Himmelsaufnahmen: gleiche Brennweite, Blende und Belichtung. RAW ist am besten; TIFF, FITS oder XISF nur, wenn die Daten noch linear (unbearbeitet) sind. **Normalisierung** und **Gradient jedes Bildes entfernen**: siehe unter der Tabelle. |
| **Basisbild** (*Basisbild* im einfachen Modus) | Das Bild, an dem die anderen ausgerichtet werden. Leer = das mittlere Light-Bild. Ein anderes wählen Sie in der Auswahlliste neben **Basisbild**, oder wählen Sie ein Light-Bild in dessen Liste und klicken Sie auf **Als Basis verwenden**. |
| **Darks** (*Rauschbilder* im einfachen Modus) | Dunkelbilder (Darks): Objektivdeckel drauf, gleiche ISO und Belichtungszeit, direkt vor oder nach den Himmelsaufnahmen. Entfernen thermisches Rauschen und Hotpixel. |
| **Bias-Bilder** (*Bias-Bilder* im einfachen Modus) | Kürzeste Belichtung, Objektivdeckel drauf, gleiche ISO. |
| **Flats** (*Vignettierungsbilder* im einfachen Modus) | Flats: eine gleichmäßig beleuchtete weiße Fläche, gleiche Brennweite und Blende. Korrigieren dunklere Ecken und Staubschatten. |
| **Flat-Darks** (*Flat-Darks* im einfachen Modus) | Darks für die Flats: gleiche ISO und Belichtungszeit wie die Vignettierungsbilder. |
| **Vordergrundbild** | Freiwillig: eine Aufnahme des Bodens vom selben Stativstandort – zur blauen Stunde, lang belichtet oder mit niedriger ISO. Sie ersetzt unterhalb der Himmelsregion den (verrauschten, dunklen) gestackten Vordergrund. **Helligkeit angleichen** passt sie an die Helligkeit des gestackten Vordergrunds an; **Belichtung (EV)** macht sie von dort aus heller oder dunkler. Braucht eine Himmelsregion. |
| **Ausgabe** | Wird in der Zeile **Speichern als** gesetzt: Name, Typ und Ordner. `.tif` / `.png` (16 Bit), `.jpg` (8 Bit) oder `.fits` / `.xisf` (32-Bit-Gleitkomma, linear, zur Weiterverarbeitung in Siril, PixInsight usw.). |

**Hochformatfotos** (Kamera hochkant gedreht) werden aufrecht gestackt: nach
dem Abziehen der Darks und Flats (die brauchen die Ausrichtung des Sensors) wird
jedes Bild so gedreht, wie die Kamera es beim Basisbild vermerkt hat. Vorschau,
die gezeichnete Himmelsregion und der gespeicherte Stack sind aufrecht. Ein vor
Version 0.4.1 gespeichertes Projekt oder eine Einstellung mit von Hand
gezeichneter Himmelsregion behält die alte (seitliche) Ausrichtung, damit die
gezeichnete Linie weiter passt.

Alle Kalibrierungsbilder sind freiwillig. Bei hoher ISO helfen schon wenige
Dunkelbilder viel.

**Normalisierung** bringt den Himmel jedes Bildes auf den des Basisbildes,
bevor die Bilder kombiniert werden: *Additiv* verschiebt das Niveau jedes
Bildes (für einen Hintergrund, der sich ändert: Lichtverschmutzung, der Mond,
Dämmerung), *Multiplikativ* skaliert es (für andere Belichtungen oder Nächte;
das frühere *Belichtung vereinheitlichen*), *Additiv mit Skalierung* verschiebt
es und skaliert es auf die Streuung des Basisbildes, wie Siril es
standardmäßig beim Stacken mit Ausreißerverwerfung tut. **Gradient jedes
Bildes entfernen** passt vor dem Stacken an den Himmel jedes Bildes eine Ebene
an (einen Gradienten erster Ordnung, wie *subsky 1* in Siril) und zieht sie ab,
das Niveau bleibt: für Lichtverschmutzung, die sich von Bild zu Bild ändert und
die das gestackte Bild nicht mehr loswürde. Sterne und Objekte bleiben bei der
Anpassung außen vor; bei Landschaften wird nur der Himmelsbereich korrigiert.

**Die Dateilisten:** Jede Gruppe zeigt ihre Dateien in einer Auswahlliste
neben ihrem Namen, sodass auch Hunderte von Light-Bildern kein Scrollen
brauchen. Wählen Sie dort eine Datei, um sie in der Vorschau zu sehen;
**Entfernen** und **Als Basis verwenden** wirken auf diese Datei, **Leeren** leert die
ganze Gruppe.

**Verrauschte Flats** (zu wenige, oder in einer Farbe zu dunkel, z. B. bei
einer blauen Lichtquelle) werden automatisch geglättet; das Ablaufprotokoll
meldet das, auch wie verrauscht sie waren. Sonst würde ihr Rauschen jedem Bild
aufgeprägt und beim Wandern der Sterne zu feinen Streifen.

**Temporäre Dateien:** Zwischenbilder werden nicht gespeichert. Die Bilder
liegen im Arbeitsspeicher oder – wenn sie mehr als die Hälfte des freien
Speichers brauchen – in einer temporären Datei im Ausgabeordner, die sofort
nach dem Lauf gelöscht wird (sie ist währenddessen nicht einmal sichtbar).
Das Ablaufprotokoll nennt, was zutrifft. Reicht der Platz nicht, hält der
Lauf schon vor dem Start mit einer Meldung an: **Halbe Größe** einschalten (ein
Viertel des Platzes) oder die Ausgabe auf einem Laufwerk mit mehr freiem
Platz speichern. Auch Master (Dark, Bias, Flat) werden nicht gespeichert.

**Darks, Flats, Bias und das Vordergrundbild** sind unter **Darks, Flats,
Vordergrund** eingeklappt, mit der Zahl der Dateien im Titel; die Gruppe öffnet
sich von selbst, wenn solche Dateien dazukommen. **Normalisierung** und
**Gradient jedes Bildes entfernen** sind unter **Bilder angleichen** eingeklappt,
unterhalb der Lights.

### 8.3 Einstellungen

**Komposition** und **Himmelsregion** sind immer sichtbar; die anderen Einstellungen stehen unter **Erweitert ▸**.

| Einstellung | Wirkung |
|---|---|
| **Komposition** | **Sterne ausrichten**: Die Aufnahmen werden an den Sternen ausgerichtet und vereint. **Akkumulation** mittelt sie; **Beste Pixel wählen** (Vorgabe) lässt Ausreißer weg (Flugzeuge, Satelliten); **Boden einfrieren** richtet nur den Himmel aus, sodass Himmel und Vordergrund scharf bleiben (braucht eine Himmelsregion); **Nur ausrichten** schreibt nur die ausgerichteten Aufnahmen. **Strichspuren**: keine Ausrichtung, der Himmel behält den hellsten Wert jedes Pixels. **Spuren ausblenden**: **Einblenden** (die Spuren beginnen schwach, Sequators Bewegungseffekt), **Ausblenden** oder **Beide Enden** (kometenartig an beiden Enden). **Lücken zwischen den Bildern füllen**: Die kurzen Pausen des Kamera-Intervalls werden entlang der gemessenen Sternbewegung gefüllt, sodass die Spuren durchgehende Linien statt Striche sind. |
| **Himmelsregion** | Wo der Himmel ist. **Ganzer Himmel**: das ganze Bild ist Himmel (kein Vordergrund, z. B. Teleskopaufnahmen). **Grenzlinie**: eine Linie entlang des Horizonts ziehen. **Verlauf**: die Linie mit weichem Übergang. **Unregelmäßige Maske**: den Himmel mit der linken Maustaste malen, mit der rechten radieren; **Pinselgröße** (Schieberegler oder Mausrad). **Himmel erkennen** malt eine erste Maske aus Helligkeit und Sternen – ungefähr, also prüfen und mit dem Pinsel korrigieren. Der Rand der Maske ist leicht weich, nur zum Himmel hin, sodass der Vordergrund nichts vom Himmel abbekommt (keine Säume am Horizont). **Gefundene Sterne zeigen** kreist die Sterne ein, die der letzte Lauf in der gezeigten Aufnahme gefunden hat. |
| **Sigma-Clipping** | Wie streng Ausreißer entfernt werden (unten / oben × σ). Üblich sind 2–3; kleinere Werte entfernen mehr, lassen aber mehr Rauschen. Braucht mindestens 4 Aufnahmen, am besten 10 und mehr. |
| **Aussortieren** | Lässt Aufnahmen weg, die deutlich schlechter als die typische sind: Wolken oder Tau (schwächere Sterne), wenige Sterne, unscharfe oder längliche Sterne (Fokus, Wind, angestoßenes Stativ). |
| **RAW-Konvertierung** | Weißabgleich (Kamera, Bilddurchschnitt, Tageslicht), Demosaicing (Vorgabe AHD; DHT oder AAHD haben bei hoher ISO oft weniger Farbrauschen) und **halbe Größe** (4× weniger Pixel, viel schneller). **EXIF-Ausrichtung ignorieren** stackt die Bilder so, wie der Sensor sie aufgenommen hat, statt sie nach der Marke des Basisbilds aufzurichten: nur für einen Satz mit falschen oder gemischten Marken (z. B. Kamera senkrecht nach oben) und vor dem Zeichnen einer Himmelsregion. |
| **Dynamisches Rauschen mindern** | Findet und entfernt Hotpixel auch ohne Dunkelbilder. |
| **Hotpixel entfernen** | Unter der Liste der Light-Bilder, nur solange keine Darks geladen sind (standardmäßig an). Eine Notlösung für Bilder ohne Darks, Bias und Flats: Das Ausrichten macht aus jedem Hotpixel einen kurzen farbigen Strich. Was in den meisten Bildern an derselben Stelle heraussticht (die Sterne wandern dazwischen), wird vor dem Stacken aus jedem Bild entfernt; das Protokoll nennt die Anzahl. Mit Darks ist es nicht nötig und wird nicht verwendet. `panocli stack --no-hot-pixels` schaltet es aus. |
| **Verzeichnungseffekte mindern** | Korrigiert Objektivverzeichnung, die in den Ecken langer Serien kurze Spuren hinterlässt: **Objektiv**, **Komplex** (Ultraweitwinkel, Refraktion am Horizont) oder **Auto**. |
| **4 Pixel zusammenfassen** | Addiert 2×2 Pixel: heller und rauschärmer, halbe Breite und Höhe. |
| **Zeitraffer** | Stackt jeweils N aufeinanderfolgende Aufnahmen zu einer; ergibt eine nummerierte Folge rauscharmer Bilder in einem Ordner neben der Ausgabe. |

### 8.4 Die Ansichten

Das Bild wird immer so gezeigt, **wie die Datei es enthalten wird**, und eine
Zeile unter den Tasten sagt das. Lineare Daten (ein FITS- oder XISF-Bild oder
ein als **Linear** gespeichertes Ergebnis) wären schwarz, deshalb werden sie
aufgehellt: Das Häkchen **Nur auf dem Bildschirm aufhellen** schaltet das aus
und ein. Die Datei ändert sich dadurch nie.

- **Basisbild**: das Bild, an dem ausgerichtet wird; hier wird die
  Himmelsregion eingezeichnet. Ein Klick auf eine Datei in der Eingabeliste
  zeigt sie an.
- **Ergebnis**: der Stack nach der Nachbearbeitung. Ziehen verschiebt, das
  Mausrad zoomt, **Einpassen** zeigt alles.
- **Bildbericht**: ein Diagramm aller Messwerte pro Aufnahme, jeweils durch
  ihren Median geteilt, sodass eine schlechte Aufnahme auffällt (rot =
  weggelassen, blau = Basisbild); darunter eine Zeile pro Himmelsaufnahme:
  gefundene Sterne, Sterngröße (FWHM), Elongation, Himmelshelligkeit, Licht
  (Helligkeit der Sterne gegenüber dem Basisbild), Ausrichtungsfehler, ob die
  Aufnahme verwendet wurde und warum nicht. Unter der Tabelle steht das
  **Verarbeitungsprotokoll**: jeder Schritt des Laufs, was er getan hat
  (Kalibrierung, Himmelsregion, verwendete Aufnahmen, Verzeichnung,
  Lückenfüllung, Vordergrund, Nachbearbeitung) und wie lange er gedauert hat.
  **Ein Klick auf eine Aufnahme** im Diagramm oder in der Tabelle schließt sie
  aus (oder wieder ein); danach erneut **Start** klicken.

### 8.5 Nachbearbeitung

Das rechte Feld heißt **Nach dem Stacken**: Seine Schritte laufen in der
Reihenfolge, in der sie untereinander stehen. **Stack bearbeiten** wendet sie
an; **Nur die reinen Stacks speichern** speichert nur die kalibrierten,
gestackten Daten, linear, für Siril oder PixInsight (mit Filtern den Stack
jedes Filters für sich).

Wird sofort auf das Ergebnis angewendet; **Start** speichert mit diesen
Einstellungen, **Ergebnis speichern…** speichert erneut.

Nach einem vollen Lauf erscheinen oben im rechten Feld **✎ In der Nachbearbeitung verwenden** und **⇄ Im Stitcher verwenden**.

| Einstellung | Wirkung |
|---|---|
| **Hintergrundextraktion** | Zieht ein glattes Modell des Himmelshintergrunds ab (Verläufe durch Lichtverschmutzung, Mond, Vignettierung); der Himmel behält seine mittlere Helligkeit. Für **Ganzer Himmel** (Deep Sky) kann das **Modell** **RBF** sein: eine biegsame Fläche durch Musterfelder des Himmels, die mehreren Lichtglocken oder einer hellen Ecke folgt, was ein Polynom nicht kann; **Muster pro Zeile** (Felder entlang der langen Seite) und **Glättung** bestimmen, wie eng sie folgt; **Rastertoleranz** bestimmt, wie weit ein Feld herausragen darf, bevor es als Objekt gilt (höher behält mehr), und **Muster zeigen** markiert sie auf dem Ergebnis (grün verwendet, rot weggelassen). Sterne, Galaxien, Nebel und die Milchstraße samt ihrer Umgebung bleiben automatisch außen vor. Landschaften (andere Himmelsbereiche) verwenden das **Polynom** des gewählten **Grads**. **Stärke** (auch in der Nachbearbeitung) legt fest, wie viel vom gefundenen Verlauf entfernt wird: Bei einem großen Nebel oder einer Galaxie, die das Bild füllt, hält das Modell einen Teil davon für Hintergrund und dunkelt ihn ab; eine geringere Stärke (z. B. 50 %) behält mehr davon. **Fisheye: nur innerhalb des Bildkreises** (für ein Zirkular-Fisheye) misst das Modell nur im hellen Bildkreis, der automatisch gefunden wird, und lässt das dunkle Außen, wie es ist, damit die schwarzen Ecken es nicht verbiegen. |
| **Farbkalibrierung** | **Auto**: macht den Himmelshintergrund neutral grau und den mittleren Stern weiß. **Manuell**: ziehen Sie auf dem Ergebnis **▭ Hintergrundbereich** über leeren Himmel und **▭ Weißreferenz** über etwas, das im Mittel weiß sein soll (ein Sternfeld, eine Galaxie, einen sonnenähnlichen Stern); **Temperatur** und **Tönung** passen zusätzlich an. Ohne Bereiche gelten nur Temperatur und Tönung. |
| **Farbrauschen mindern** | Entfernt farbige Pünktchen und Flecken: Wavelet-Rauschminderung nur auf den Farbebenen, die Helligkeit bleibt genau wie sie war. |
| **Lichtverschmutzung** | **Deep Sky**: entfernt ein glattes Glühen. **Ungleichmäßig**: folgt dem Glühen Kachel für Kachel (Lichtglocken von Städten im Weitwinkel). **Stärke** bestimmt, wie viel entfernt wird. Zuerst die Vignettierung korrigieren (Vignettierungsbilder), sonst wird es schlimmer. |
| **Sternlicht verstärken** | Hebt die Sterne über den Himmelshintergrund, ohne dessen Rauschen zu verstärken. |
| **Automatische Helligkeit** | Bringt den Himmel auf eine angenehme Helligkeit, ohne die hellsten Sterne zu beschneiden. |
| **Hoher Dynamikumfang** | Komprimiert helle Sterne und Lichter, statt sie zu beschneiden. |
| **Ton** | **sRGB-Kurve** (wie eine Kamera), **MTF-Streckung** (Schwarzpunkt, Mitteltöne, Weißpunkt; automatisch oder von Hand), **Arcsinh-Streckung** (Streckfaktor; erhält die Sternfarben), **GHS-Streckung** (generalisiert hyperbolisch: Stärke, lokale Intensität, Symmetriepunkt) oder **Linear** (keine Kurve). Bei Arcsinh und GHS werden der Schwarzpunkt (und bei GHS der Symmetriepunkt) am Himmelshintergrund gemessen, außer Sie wählen **Schwarzpunkt aus dem Hintergrund** ab. |
| **Farbraum** | sRGB oder Adobe RGB für TIFF- und JPEG-Ausgabe, mit dem passenden Farbprofil (ICC) in der Datei. |
| **Speichern: Linear / Gestreckt** | **Linear (zur Bearbeitung)**: die Datei erhält das Licht wie gemessen (nach Hintergrundextraktion, Farbkalibrierung und Helligkeit), für den Tab Nachbearbeitung, Siril oder PixInsight; in gewöhnlichen Betrachtern wirkt es dunkel, daher FITS, XISF oder TIFF. **Gestreckt (zum Ansehen)**: die Datei erhält das Bild wie gezeigt, bereit zum Ansehen und Teilen. Solange Sie nicht wählen, erhalten FITS / XISF lineare Daten und TIFF / PNG / JPEG das gestreckte Bild. Erhält die Datei lineare Daten, sind **Hoher Dynamikumfang**, **Ton** und **Farbraum** ausgegraut: sie formen nur eine gestreckte Datei. |
| **Im Stitcher verwenden** | Fügt das gespeicherte Ergebnis als ein Teilbild eines Panoramas in den Reiter Panorama-Stitcher ein (siehe 8.7). |

### 8.6 Projekte

**Projekt speichern…** schreibt eine `.stackproj`-Datei mit den Dateilisten, der
Himmelsregion und allen Einstellungen. **Projekt öffnen…** (oder `panostitch
nacht.stackproj`) lädt sie wieder. Dateien werden über ihren
vollständigen Pfad gefunden, oder relativ zur Projektdatei, wenn der Ordner
verschoben wurde.

### 8.7 Panoramen aus gestackten Teilbildern

Ein rauscharmes Milchstraßen-Panorama: Nehmen Sie an jeder Position des
Panoramas mehrere Aufnahmen auf (mit Überlappung zwischen den Positionen),
dann:

1. Stacken Sie die Aufnahmen der ersten Position (Start) und klicken Sie auf
   **Im Stitcher verwenden**.
2. Ersetzen Sie die Himmelsaufnahmen durch die der nächsten Position, geben
   Sie der Ausgabe einen neuen Namen, Start, wieder **Im Stitcher verwenden**;
   und so weiter.
3. Im Reiter Panorama stitcher fügt **Alle Schritte ausführen** die gestackten
   Teilbilder zusammen.

Speichern Sie jedes Teilbild als `.tif`; dieselbe Nachbearbeitung für alle
Teilbilder hält Helligkeit und Farben gleich.

### 8.8 Tipps

- Nehmen Sie mindestens 10–20 Himmelsaufnahmen mit gleichen Einstellungen
  auf, direkt danach 10–20 Dunkelbilder, ohne die Kamera zu bewegen.
- Setzen Sie die Himmelsregion sorgfältig: Bäume und Gebäude, die als Himmel
  zählen, verschmiert die Ausrichtung. **Himmel erkennen** ist ein schneller
  Anfang, nicht das letzte Wort.
- Sehen Sie nach einer Quick preview in den Frame report: Das Diagramm zeigt
  sofort, welche Aufnahmen schlechter sind (Wolken, Wind, Tau).
- Nehmen Sie **Boden einfrieren**, wenn der Vordergrund wichtig ist, sonst
  **Beste Pixel wählen**.
- Zur Weiterverarbeitung in anderen Programmen als `.fits` speichern und
  **Linear (zur Bearbeitung)** einschalten.
- Im Terminal stackt `panocli stack` ohne Fenster; `panocli stack --help`
  zeigt die Optionen (siehe [Verwendung ohne Fenster](#15-verwendung-ohne-fenster)).

### 8.9 Filter und Schmalband (Monokameras)

Eine Monokamera nimmt die Farbe durch Filter auf: L, R, G, B oder Schmalband
Hα, OIII und SII. Fügen Sie die ganze Nacht als Lights hinzu (ein Ordner
genügt):

- **Sortieren:** Dateien, deren FITS-Header (IMAGETYP) oder Name *Dark*,
  *Flat*, *Bias* oder *Flat-Dark* sagt, kommen von selbst in ihre Gruppen.
- **Filter:** Jedes Light und Flat bekommt seinen Filter aus dem Header
  (FILTER) oder dem Dateinamen (…_OIII_…, …FILTER-Ha…). Unter der
  Eingabeliste zeigt eine Zeile je Filter seine Bilder und welche Flats und
  Darks er bekommt. Einen Filter von Hand setzen: die Datei in der
  Auswahlliste ihrer Gruppe wählen, dann darunter **Filter von …** (und
  **… für die übrigen … ohne Filter**).
- **Filternamen, die das Programm nicht kennt:** ein Header wie *Ha 7nm*
  oder *Antlia SII 3nm* wird gelesen; ein Filterrad, das nur seine Position
  schreibt (*FILTER = '1'*), zeigt je Position eine orange Zeile, *FILTER „1“:
  42 Bilder*, in der Sie seinen Filter einmal für alle wählen.
- **Kalibrierung je Filter:** Die Zeile jedes Filters zeigt, woher seine
  Flats, Darks, Bias und Flat-Darks kommen, und jede ist eine Auswahl:
  **Auto** (seine eigenen, durch ihn aufgenommen, sonst die ohne Filter),
  **Eigene**, **Gemeinsame** (die ohne Filter), **die eines anderen Filters**
  (z. B. ein Satz Flats durch L für alle Filter) oder **Keine**. So gehen beide
  Arten: Flats je Filter oder ein Satz für alle. Ein Filter ohne Flats oder
  Darks wird orange angezeigt. Darks mehrerer Belichtungszeiten werden nach
  der Belichtung der Lights ausgewählt.
- **Wenige Frames eines Filters:** Ein Filter mit nur 2 oder 3 Frames wird
  gemittelt (das Verwerfen von Ausreißern braucht mindestens 4 Frames), die
  anderen werden wie eingestellt gestackt.

Mit zwei oder mehr Filtern stackt **Start** jeden Filter für sich (mono: ein
Drittel des Speichers und der Zeit), richtet die Stacks an ihren Sternen
zueinander aus (an Hα, sonst L), schneidet sie auf die Fläche zu, die alle
abdecken (die Ränder zeigten sonst farbige Streifen), und kombiniert sie.
Wie, legt der Schritt **Filter kombinieren** rechts fest:

| Element | Was es macht |
|---|---|
| **Palette** | **SHO** (die Hubble-Palette: SII rot, Hα grün, OIII blau), **HOO** (zwei Filter, nah an den echten Farben), **HSO**, **HOS**, **OHS**; **RGB**, **LRGB** (Helligkeit aus L), **HaRGB** (Hα im Rot ergänzt), **HaLRGB**. Angeboten werden nur Paletten, die die Filter erlauben; eine unpassende wird durch eine passende ersetzt. |
| **Pegel der Filter angleichen** | SII und OIII sind oft um ein Mehrfaches schwächer als Hα; jeder Filter wird so skaliert, dass sein helles Signal passt. Der gefundene Faktor steht neben dem Filter (*auto ×2,40*). |
| **Stärke** jedes Filters | Zusätzlich: einen schwachen Filter anheben, einen starken zähmen. |
| **Grün verringern** | Das starke Hα von SHO landet im Grün; es zu verringern macht das Bild gold und blau. |
| **Magenta verringern** | Säubert die magentafarbenen Sterne von SHO. |
| **Erweitert** | **Code**: beliebige drei Buchstaben für Rot, Grün und Blau (H, O, S, L, R, G, B); **Luminanz**: aus den Farben, dem L-Stack oder synthetisch (alle Filter); **Hα ins Rot**, **Hα in die Luminanz**; **Auf die Fläche zuschneiden, die alle Filter abdecken**; **Eigene Mischung**: Rot, Grün und Blau je als gewichtete Mischung der Filter. |

Das Ergebnis folgt jeder Änderung sofort, ohne erneutes Stacken. Die
Hintergrundextraktion läuft auf jedem Filter vor dem Kombinieren; die
Farbkalibrierung ist für Schmalband-Paletten aus (sie kämpfte gegen die
Palette) und für RGB an. Neben dem Farbbild wird der Stack jedes Filters
gespeichert, mono, ausgerichtet und zugeschnitten wie dieses
(*Name_Ha.fits*, *Name_OIII.fits* …). Anderswo gemachte Stacks kombiniert der
Reiter Nachbearbeitung ([Kanäle kombinieren](#9-nachbearbeitung)).

**Mono- und Filterdaten.** Die Vorgabe **Schmalband / Mono (Teleskop)**
setzt das ganze Bild als Himmel, Bilder, die sich nur verschieben und drehen
(aufeinander normalisiert), RBF-Hintergrundextraktion, keine
Farbkalibrierung, die automatische Streckung und eine zu den Filtern passende
Palette. Sobald die Lights mono sind oder Filter tragen, werden die
Einstellungen ausgeblendet, die nicht passen: Farbkalibrierung, Farbrauschen
und Farbraum bei einem einzelnen Monofilter (das Ergebnis ist grau),
Lichtverschmutzung, Vordergrundbild und Zeitraffer (Landschaftswerkzeuge)
sowie Weißabgleich und Demosaicing, wenn die Bilder kein Kamera-RAW sind.
Ausblenden schaltet nichts ab, und eine benutzte Einstellung bleibt sichtbar;
**Alles zeigen** (oben im rechten Feld) holt alles zurück.

---

## 9. Nachbearbeitung

Der Tab **Nachbearbeitung** erledigt die
letzten Schritte an einem gestackten oder zusammengefügten Bild, ohne dass
ein anderes Programm nötig ist: drehen und zuschneiden, lineare Daten
strecken, Weißabgleich, Licht, Kurven, Farbe, Rauschen, Sterne, Schärfen und
Speichern in der gewünschten Größe.

**Ein Bild hineinbringen:** **Öffnen…** (Strg+O) oder einen Pfad eingeben und
Enter drücken; **✎ In der Nachbearbeitung verwenden** im Tab Sterne stacken; oder
**✎ Nachbearbeiten** im Stitcher nach dem Speichern eines Panoramas. FITS- und
XISF-Dateien gelten als lineare Daten und beginnen mit der automatischen
Streckung; JPEG, TIFF und PNG als fertige Bilder (ohne Streckung). **Linear
data (needs stretching)** schaltet das von Hand um.

Die Vorschau arbeitet mit einer Kopie von höchstens 2000 px und folgt den
Reglern daher fast sofort. **Speichern** bearbeitet das ganze Bild im Hintergrund
mit genau denselben Einstellungen; vom Programm gemessene Werte (automatische
Streckung, neutraler Hintergrund) werden aus der Vorschau übernommen, sodass
die gespeicherte Datei wie die Vorschau aussieht.

Die Schritte laufen immer in dieser Reihenfolge, links von oben nach unten:

| Abschnitt | Was er tut |
|---|---|
| **Drehen und beschneiden** | ⟲ ⟳ Vierteldrehungen, **Spiegeln**, **Drehen** um einen beliebigen Winkel (fein um 0°, wie Yaw/Pitch/Roll im Stitcher), **Leere Ecken abschneiden** (leere Ecken nach dem Drehen abschneiden), von jeder Seite zuschneiden oder auf ein Format (3:2, 4:3, 16:9, 4:5, 1:1, 2:1). |
| **Fisheye** | Für ein Zirkular-Fisheye. **◯ Kreis finden** findet den hellen Bildkreis (dunkle Ecken darum); **✎ Kreis zeichnen**: in der Kreismitte drücken und bis zum Rand ziehen. Ein gelber Umriss zeigt ihn. Außerhalb des Kreises gilt keine Maske und kein Look, und Hintergrundextraktion, Farbkalibrierung und automatische Streckung messen nur darin, damit die schwarzen Ecken sie nicht verderben. **Schwarz außerhalb des Kreises** macht den Rest schwarz (Rauschen, Schein, der Rand des Objektivs). **Aus** wendet wieder alles auf das ganze Bild an. |
| **Strecken** (lineare Daten) | Zuerst **Hintergrundextraktion** und **Farbkalibrierung** (beide optional, auf den linearen Daten), dann die Streckmethode (siehe unten). Die Hintergrundextraktion hat zwei Modelle: **Polynom**, eine glatte Fläche für Landschaften, und **RBF**, eine flexible Fläche durch Stichproben über das ganze Bild, die ungleichmäßiger Lichtverschmutzung folgt, für Bilder, die ganz Himmel sind (Deep Sky oder ein Fisheye im Fisheye-Modus). |
| **Weißabgleich** | Auf linearem Licht, vor der Streckung. **◎ Grau messen**, dann ein Rechteck über etwas ziehen, das neutral sein soll (Himmelshintergrund, eine Wolke): Danach werden die Farbfaktoren gesetzt. **Neutraler Hintergrund** macht die dunklere Hälfte grau. **Temperatur** und **Tönung** (−100 … 100) beheben leichte bis schwere Farbstiche: Die Temperatur folgt den Lichtfarben von 2.000 K (Natriumdampflampen, bei −100) bis 25.000 K (bei 100). Mit **K** stellen Sie sie in Kelvin ein: die Farbe des Lichts, auf die das Bild korrigiert wird, z. B. macht 3200 K Glühlampenlicht neutral und 6500 K ändert nichts (die Wahl gilt für alle Reiter). Fertige Bilder werden dafür aus ihrer sRGB-Kurve genommen und zurückgesetzt, sodass der Abgleich bei jeder Helligkeit stimmt. |
| **Licht** | **Belichtung** (EV), **Kontrast**, **Lichter** (um 75 %), **Mitteltöne** (50 %), **Tiefen** (25 %), **Weiß** und **Schwarz** (die Endpunkte), wie in Fotoprogrammen. **Struktur** holt feine Strukturen heraus (Fels, Gras, die Körnung der Milchstraße) oder glättet sie; **Klarheit** stellt den Kontrast größerer Formen in den Mitteltönen ein (Staubbänder, Wolken); **Dunst entfernen** nimmt Dunst und den Schein der Lichtverschmutzung heraus oder fügt Dunst hinzu, wenn gesenkt. Starke Werte machen dünnen Dunst sehr dunkel, danach also die Farbe des Himmels prüfen. **Struktur**, **Klarheit** und **Dunst entfernen** sind unter *Struktur, Klarheit, Dunst entfernen* eingeklappt (• wenn benutzt). |
| **Kurven** | Eine Kurve für alle Farben (**RGB**) und je eine für **Rot**, **Grün**, **Blau**. Klicken fügt einen Punkt hinzu, Ziehen verschiebt ihn, Rechtsklick entfernt ihn. Das Histogramm hinter der Kurve zeigt, was in sie hineingeht. • markiert geänderte Kurven. |
| **Farbe** | **Sättigung** (0 = schwarzweiß) und **Dynamik** (blasse Farben mehr als kräftige). |
| **Farbmischer** (in Farbe) | **Farbton**, **Sättigung** und **Helligkeit** von acht Farben, jede für sich: Rot, Orange, Gelb, Grün, Aquamarin, Blau, Violett, Magenta; **Alle** zeigt die drei untereinander. Die Schiene jedes Reglers zeigt, was er aus seiner Farbe macht. Benachbarte Farben gehen ineinander über, damit im Himmel keine Kanten entstehen. **◎ Im Bild wählen**, dann im Bild auf einer Farbe nach oben oder unten ziehen: Die Regler der dort gefundenen Farben bewegen sich. Fast graue Bereiche bleiben unverändert, denn die Farbe eines dunklen Himmels ist meist nur Rauschen. Mit **Sättigung** auf 0 bestimmen die Helligkeitsregler, wie hell jede Farbe in Schwarzweiß wird. Ein dunkleres, kräftigeres Blau vertieft den Taghimmel; weniger gesättigtes Orange beruhigt das Licht von Straßenlampen. |
| **Details** | **Rauschminderung** (glättet flache Bereiche, erhält Kanten und Sterne), **Farbrauschen**, **Sternreduktion** (kleinere Sterne), **Schärfen** (0–5) und sein Radius (0,5–10 px). Radien sind in Pixeln des ganzen Bildes, daher entspricht die Vorschau dem gespeicherten Ergebnis. |
| **Himmel und Vordergrund** | Eigene Looks für Himmel und Vordergrund, zusätzlich zu allem oben, über eine Maske (siehe unten). **Maske 3**, **4** und **5** fügen eigene Looks hinzu, wo man sie malt. **✚ Maske** fügt sie einzeln hinzu (eine benutzte wird immer gezeigt). |

**Streckmethoden:**

| Methode | Verwendung |
|---|---|
| **Aus** | Das Bild ist schon fertig. |
| **sRGB-Kurve** | Wie eine Kamera: für lineare Daten, die nur die normale Gammakurve brauchen. |
| **MTF, automatisch** | Schwarzpunkt knapp unter dem Himmelshintergrund, Mitteltöne so, dass der Hintergrund die Helligkeit **Hintergrund** erhält (wie AutoStretch in Siril / STF in PixInsight). **Jede Farbe für sich** (Standard) misst Rot, Grün und Blau getrennt, sodass ein Farbstich des Stacks das Bild nicht verdeckt; die Daten selbst bleiben unverändert. **Automatisch → manuell** macht von Hand mit den gemessenen Werten weiter. |
| **MTF, manuell** | Schwarzpunkt, Mitteltöne und Weißpunkt (Midtones Transfer Function). |
| **Arcsinh** | Inverser hyperbolischer Sinus: starke Streckung, die Sternfarben erhält. **Streckfaktor** 1–10000; tiefe Stacks mit schwachem Hintergrund brauchen einige Tausend. |
| **Verallgemeinert hyperbolisch (GHS)** | **Strecken ln(D+1)** (Stärke), **Lokale Intensität b** (wie eng sich die Streckung um den Symmetriepunkt konzentriert), **Symmetriepunkt** (wo die Streckung am stärksten ist: auf den Himmelshintergrund legen), **Schatten schützen** und **Lichter schützen** (darunter / darüber eine Gerade). |

Bei Arcsinh und GHS: **Invers** verwendet die inverse Kurve (staucht statt
zu strecken, z. B. um eine zu starke Streckung zurückzunehmen); **Keep star
colours** streckt die Helligkeit und erhält die Farbe jedes Pixels (aus: jede
Farbe für sich, satterer Himmel, blassere Sterne); **Points from the
background** setzt den Schwarzpunkt knapp unter den Hintergrund der dunkelsten
Farbe und bei GHS den Symmetriepunkt auf den Hintergrund.

**Ansicht** (über der Vorschau) ändert nur die Anzeige der Vorschau, nie das
gespeicherte Bild, wie die Anzeigemodi in Siril: **Linear (wie gespeichert)**,
**Logarithmus**, **Quadratwurzel**, **Quadriert**, **Asinh**, **AutoStretch**,
**Histogrammausgleich**. Nützlich, um in die Schatten zu schauen oder den
Hintergrund zu prüfen, ohne etwas zu ändern. Solange nicht Linear gewählt
ist, steht „view only" daneben. Erhält die Datei im Nachtmodus lineare Daten (**Linear (zur Bearbeitung)** und FITS, XISF oder TIFF), sagt das eine orange Zeile unter dem Status: die Datei bekommt nur Drehen und Beschneiden, den Hintergrund, die Farbkalibrierung und den Weißabgleich, während die Vorschau das fertige Aussehen zeigt.

**◐ Vergleichen** (gedrückt halten, oder B halten) zeigt den Ausgangspunkt:
gedreht, zugeschnitten und gestreckt, sonst nichts.

**Speichern** (unten rechts, immer sichtbar): Dateiname (auch ein ganzer Pfad),
Typ und **Ordner…**, ein Satz dazu, was die Datei enthalten wird, mit ihrer
Größe in Pixeln, **⬇ Speichern** und **Speichern unter…**. Hat sich das Bild
seitdem geändert, steht dort *seit dem Speichern geändert*. Darüber **Größe der
Datei**: **Größe** (volle Größe oder eine längste Seite wie 2048 px für Foren),
**JPEG-Qualität** und die Kameradaten. Wie viel Speicher das Speichern braucht,
steht im Hinweis, wenn die Maus auf **⬇ Speichern** ruht; reicht er nicht, sagt
es eine orange Zeile. FITS / XISF erhalten das fertige (gestreckte) Bild als
32-Bit-Gleitkomma.

**Einstellungen für das nächste Bild behalten** (links) gibt mehreren Bildern
denselben Look, z. B. den Teilen eines Panoramas.

| Taste | Aktion |
|---|---|
| Strg+O | Bild öffnen |
| Strg+S | Speichern (unter dem angezeigten Namen) |
| Strg+Umschalt+S | Speichern unter… |
| F | Vorschau einpassen |
| B (halten) | Mit dem Ausgangspunkt vergleichen |
| Strg+Z, Strg+Y | Rückgängig, wiederholen |

**Himmel und Vordergrund** (Himmel und Vordergrund; anfangs zugeklappt): Eine
Landschaft unter den Sternen braucht oft für beide Teile Verschiedenes, z. B.
weniger Rauschen und kleinere Sterne am Himmel, einen helleren, wärmeren
Vordergrund. Die Maske arbeitet wie eine Ebenenmaske in GIMP oder Photoshop:
Jede Stelle kann alles sein, von Vordergrund (0) über Grau (beide Looks
gemischt) bis Himmel (1). Mit **✎ Malen** malen (linke Taste = Richtung
Himmel, rechte Taste = Richtung Vordergrund, Mausrad = Pinselgröße) oder von
**◎ Himmel erkennen** finden lassen (Himmel oben; mit dem Pinsel korrigieren;
für ein Zirkular-Fisheye **◯ Fisheye-Kreis**, Kapitel 10); **Ganzer Himmel**,
**Umkehren** und **Leeren** fangen neu an. Der Pinsel hat eine **Größe**, eine
**Weichheit** (wie viel vom Radius ausblendet: 0 = harter Rand, 100 = weich
schon ab der Mitte; der innere Kreis des Umrisses zeigt den harten Kern) und
eine **Stärke** (wie weit ein Strich die Maske verschiebt: bei 50 % macht ein
Strich aus Vordergrund halb Himmel; dieselbe Stelle im selben Strich nochmals
zu überstreichen addiert sich nicht, ein neuer Strich schon). Weiche, schwache
Striche mischen die Looks dort, wo Himmel und Land allmählich ineinander
übergehen, z. B. ein Leuchten über dem Horizont. Dann **Himmel** oder
**Vordergrund** wählen und Licht, Temperatur, Farbe und Detail einstellen.
**Maske zeigen** tönt den Himmel blau, den Vordergrund orange und das Grau
dazwischen gemischt (beim Malen immer). Die Maske liegt auf dem Bild
selbst und bleibt daher beim Drehen oder Zuschneiden an ihrem Platz. Die
gespeicherte Datei bekommt dieselben Looks; ein • hinter dem Namen des
Abschnitts zeigt, dass sie verwendet werden.

**Masken 3, 4 und 5** (im selben Abschnitt, neben Himmel und Vordergrund) sind anfangs leer und decken nichts ab, bis man sie malt. **✚ Maske** fügt sie einzeln hinzu (eine benutzte wird immer gezeigt). Jede hat einen eigenen Look, der zusätzlich zu den Looks für das ganze Bild, den Himmel und den Vordergrund gilt, nur wo sie gemalt ist: z. B. um einen schlechten Verlauf am Horizont zu beheben oder einen Baum aufzuhellen. Die Maske bei **Bearbeiten:** wählen, mit demselben Pinsel malen (linke Taste = wo ihr Look gilt, rechte Taste = radieren) und ihren Look einstellen; **Füllen** deckt das ganze Bild ab, **Leeren** leert sie. **Maske zeigen** tönt Maske 3 magenta, Maske 4 grün und Maske 5 rot. Im Fisheye-Modus gilt außerhalb des Kreises keine Maske.

**↶** (rückgängig) und **↷** (wiederholen) (Strg+Z, Strg+Y oder Strg+Umschalt+Z) gehen durch
die Änderungen zurück und vor; ein Reglerzug oder ein Pinselstrich zählt als
ein Schritt, und der Tooltip der Taste sagt, was sie rückgängig macht.

**✂ Zuschnitt** schneidet im Bild zu: Das ganze Bild wird mit einem Rahmen
gezeigt; ziehen zeichnet einen neuen Rahmen, Ziehen an Kanten oder Ecken
passt ihn an, Ziehen im Inneren verschiebt ihn. **✂ Zuschnitt: fertig** zeigt das
Ergebnis. Die Formattasten und Zuschnittregler in **Drehen und beschneiden** setzen
denselben Rahmen.

**Vorgaben** (oben, unter dem Bild): einen Namen eingeben und **Speichern**
speichert den aktuellen Look: Streckung, Weißabgleich, Licht, Kurven, Farbe,
Detail und die Looks für Himmel und Vordergrund, aber nicht Drehen, Zuschnitt
und Exportgröße (die gehören zu einem Bild). **Vorgabe** wendet einen
gespeicherten Look auf das offene Bild an (Strg+Z macht es rückgängig);
**Löschen** löscht die Vorgabe mit dem eingegebenen Namen. Vorgaben liegen im
Einstellungsordner (`presets`).

**Rauschminderung** arbeitet mit Wavelets: das Bild wird in Ebenen feiner bis
grober Details zerlegt, und in jeder werden die kleinen Schwankungen des
Rauschens verkleinert, während Sterne, Kanten und Strukturen bleiben. Das
Rauschen wird Bereich für Bereich gemessen, daher wirkt es auf linearen wie auf
gestreckten Bildern. **Rauschminderung** behandelt die Helligkeit,
**Farbrauschen** nur die Farbe (die Helligkeit bleibt genau wie sie war).

**Linear speichern.** Ist das Bild linear (eine Streckung ist gewählt),
speichert **Linear (zur Bearbeitung)** unter dem Dateinamen nur die linearen
Schritte: Drehen und Zuschneiden, Hintergrundextraktion, Farbkalibrierung und
Weißabgleich, zur Weiterverarbeitung anderswo. **Gestreckt (zum Ansehen)**
speichert alles wie gezeigt.

**Kanäle kombinieren** (Nacht-Modus, oben links) kombiniert Mono-Stacks
mehrerer Filter von hier oder aus einem anderen Programm (FITS, XISF, TIFF):
**Stacks hinzufügen…**, den Filter jedes Stacks prüfen (aus dem Header oder
dem Namen gelesen), dann **◐ Kombinieren**. Sie werden an ihren Sternen
ausgerichtet, auf die gemeinsame Fläche zugeschnitten, und das Farbbild
öffnet sich als lineare Daten, sodass jeder Schritt darunter darauf wirkt.
Palette, Stärken und Erweitert sind die des Reiters Sterne stacken
([8.9](#89-filter-und-schmalband-monokameras)); eine Änderung kombiniert das
Bild neu und behält die übrigen Einstellungen.

---

## 10. Zeitraffer

Der Tab **Zeitraffer** macht aus einer
Bildfolge ein Video: eine Landschaft unter dem Nachthimmel, vom Stativ
aufgenommen, mit dem Himmel, der über einem ruhigen Vordergrund zieht. Ein
langsamer Zoom oder eine Fahrt wie auf einem Slider bringt Kamerabewegung.

**Projekte:** **⬇ Projekt speichern…** speichert die Bilder, die Looks, die
Maske (samt Fisheye-Kreis) und alle Videoeinstellungen in einer
`.tlproj`-Datei; **⇪ Projekt öffnen…** (Strg+O) holt alles zurück, auch wenn
der Ordner verschoben wurde. Strg+S speichert sofort ins offene Projekt.
„Start from the Post-processing tab's look“ wird nur als Schalter
gespeichert: Es gilt das Bild, das dann in der Nachbearbeitung offen ist.

**Bilder:** Dateien oder einen Ordner hinzufügen; sie laufen in der
Reihenfolge der Dateinamen (Kameranummerierung). Ein Klick zeigt das Bild in
der Mitte; ◀ ▶ blättern. Bei Kamera-RAW-Bildern wählt **RAW über**, wie sie
gelesen werden: **eingebaut** (Standard) ist schnell und behandelt alle Bilder
gleich; **rawtherapee** übernimmt die Bearbeitungen aus den `.pp3`-Dateien
von RawTherapee neben den Bildern, braucht aber mehrere Sekunden pro Bild
(etwa zehnmal so lange); **auto** nimmt RawTherapee nur für Bilder mit einer
`.pp3`-Datei. Der Tab zeigt, wie viele Bilder eine haben. RawTherapee legt
für jedes Foto, das in seinem Dateibrowser geöffnet wurde, eine `.pp3` an;
sie bedeutet also nicht, dass das Foto bearbeitet wurde.

**Bild und Videovorschau** (über dem Bild): **Bild** zeigt das gewählte Bild, für
Look, Maske und Bereinigung. Die **Videovorschau** zeigt das Video, wie es
werden wird: Form, Kamerafahrt, Deflicker und Look (ohne die Bereinigung).
**▶ Abspielen** (Leertaste) spielt es ab. Die Bilder werden zuerst einmal
verkleinert im Hintergrund gelesen: etwa 45 Sekunden für 300 RAW-Bilder
(24 MP) auf einem Desktop-PC. Danach sieht man Änderungen an Look, Deflicker
und Kamerafahrt sofort.

**Enden abschneiden und Bilder auslassen** (unter dem Bild): Der Streifen zeigt
alle Bilder der Folge; Klicken oder Ziehen führt zu einem davon.
**⇤ Hier Anfang** und **Hier Ende ⇥** lassen alles vor oder nach dem gewählten
Bild aus, z. B. Sie beim Einrichten der Kamera. **Auslassen** nimmt ein
einzelnes Bild heraus, z. B. mit einer Lampe darin, **Alle verwenden** holt
alle zurück. Ausgelassene Bilder sind in der Liste durchgestrichen und im
Streifen schattiert; ihre Dateien bleiben unverändert, und das Projekt merkt
sie sich. Die dünne Linie im Streifen ist die Helligkeit der Bilder wie
aufgenommen, die kräftige die nach dem Deflicker; so sieht man, was er tut.

| Taste | |
|---|---|
| Leertaste | Abspielen oder anhalten |
| ← → | Voriges, nächstes Bild |
| Pos1, Ende | Erstes, letztes Bild |
| I, O | Hier Anfang, hier Ende |
| X | Dieses Bild auslassen oder wieder verwenden |
| F | Ganzes Bild im Fenster |

**Look:** dieselben Licht- und Farbregler wie in der Nachbearbeitung (Belichtung,
Kontrast, Lichter, Mitteltöne, Schatten, Weiß, Schwarz, Temperatur, Tönung,
Sättigung, Dynamik, Farbmischer), getrennt für **Ganzes Bild** (das ganze Bild), **Himmel**
(Himmel) und **Vordergrund**. Himmel und Vordergrund kommen zum
Look des ganzen Bildes hinzu, nur in ihrem Teil der Maske; • markiert
geänderte Teile. Das gewählte Bild zeigt den Look (**Look zeigen**; aus =
das Bild, wie es ist). Entflackern und Kamerabewegung zeigt die **Videovorschau**. **Maske 3**, **4** und **5** fügen eigene Looks hinzu, wo man sie malt (anfangs leer), z. B. um einen Verlauf am Horizont zu beheben; **Maske zeigen** tönt sie magenta, grün und rot. **✚ Maske** fügt sie einzeln hinzu (eine benutzte wird immer gezeigt).

**Maske:** wie in der Nachbearbeitung (Kapitel 9): **✎ Malen**,
**◎ Himmel erkennen**, **Ganzer Himmel**, **Umkehren**, **Leeren**, Größe,
Weichheit und Stärke des Pinsels, **Maske zeigen**. Eine Maske gilt für alle Bilder, denn auf dem Stativ bewegt
sich der Vordergrund nicht.

Für einen Allsky-Zeitraffer mit einem nach oben gerichteten
Zirkular-Fisheye findet **◯ Fisheye-Kreis** den hellen Bildkreis und macht
den Himmel zu einer Scheibe in seiner Mitte; der Ring außen (Horizont, Bäume,
Lichter) ist Vordergrund. **Himmelskreis** legt fest, wie viel des Kreisradius
Himmel ist, und **Kreisrand** (% seines Radius) macht die Grenze zu einem
radialen Verlauf. Den Rest mit dem Pinsel korrigieren, z. B. ein Teleskop oder
eine Person, die in den Himmel ragt.

**Video:**

| Einstellung | Was sie tut |
|---|---|
| **Deflicker** | Gleicht Helligkeits- und Farbsprünge zwischen Bildern aus (Belichtungsstufen, wechselndes Licht, der Weißabgleich der Kamera). **Leicht** vergleicht jedes Bild mit seinen Nachbarn (**Glättung**, in Bildern); **Stark** nimmt dreimal so viele. Langsame Änderungen wie die Dämmerung bleiben. **Auch die Farbe** gleicht jede Farbe für sich aus; **Bereichsweise** tut es auf einem groben Raster über das Bild, sodass großräumige Änderungen in einem Teil (Lichtverschmutzung, ein vorbeiziehendes Licht, Dämmerung auf einer Seite) dort ausgeglichen werden, wo sie entstehen. Beides funktioniert für normale Objektive und Fisheye. Das Messen liest jedes Bild ein weiteres Mal. |
| **Mit dem Look aus dem Tab Nachbearbeitung beginnen** | Jedes Bild bekommt zuerst die Einstellungen des in der Nachbearbeitung geöffneten Bildes (Streckung, Weißabgleich, Licht, Kurven, Farbe, Detail; nicht dessen Drehen und Zuschnitt), dann den hier eingestellten Look. Werte der automatischen Streckung werden am ersten Bild gemessen und gelten für alle, sodass das Video nicht flackert. |
| **Slider-Fahrt** | Als liefe die Kamera auf einem motorisierten Slider: Das Video zeigt einen um so viele Prozent kleineren Ausschnitt (bis 20 %) und bewegt ihn über das Bild, **Links → rechts** (von links nach rechts), **Rechts → links**, **Nach oben** oder **Nach unten**. Die Bewegung ist fließend, nicht in ganzen Pixeln. |
| **Langsamer Zoom** | Zoomt langsam über das ganze Video hinein; mit der Slider-Fahrt kombinierbar. |
| **Sanft anfahren und anhalten** | Fahrt und Zoom laufen am Anfang sanft an und bremsen am Ende; aus: immer gleich schnell. Die Vorschau umrandet, wo das Video beginnt (hell) und endet (schwach). |

**Bereinigung** (unter Video, im Nachtmodus): Jedes Bild wird mit seinen
Nachbarn verglichen, die Bilder müssen also in gleichmäßigem Abstand
aufeinander folgen.

| Einstellung | Wirkung |
|---|---|
| **Hotpixel entfernen** | Helle Punkte an derselben Stelle in jedem Bild. Die Sterne wandern, sie bleiben also. |
| **Satelliten, Flugzeuge und Meteore entfernen** | Was am Himmel nur in einem Bild hell ist, wird aus den Bildern davor und danach ersetzt, an den Sternen ausgerichtet. Spuren, die im nächsten Bild an derselben Stelle liegen, können bleiben. Auch Meteore verschwinden: Wer sie behalten will, lässt es aus. |
| **Himmel glätten** | Mittelt den Himmel über 3–9 an den Sternen ausgerichtete Bilder: weniger Rauschen, weniger Funkeln. |
| **Vordergrund glätten** | Mittelt den unbewegten Vordergrund über 3–9 Bilder: weniger Rauschen. |

**Am gewählten Bild zeigen** liest die benachbarten Bilder und zeigt das
Ergebnis nach einigen Sekunden; zum Vergleichen das Häkchen entfernen. Himmel
und Vordergrund kommen aus der Maske; ohne Maske werden sie selbst gefunden.
Mit der Bereinigung braucht das Video länger.

**Ausgabe:**

| Einstellung | Was sie tut |
|---|---|
| **Format** | **MP4** (H.264) und **WebM** (VP9) macht ffmpeg. Installieren (ffmpeg.org; Windows: `winget install ffmpeg`; Linux: Paketverwaltung; macOS: Homebrew) oder neben das Programm legen; der Tab zeigt, wo er es gefunden hat. **Animiertes GIF** und **Nummerierte Bilder** (nummerierte Bilder TIFF oder PNG 16 Bit, JPEG) brauchen nichts weiter. GIFs von Sternfeldern sind groß (etwa 1 MB pro Bild bei 720p; MP4 ist 5–10-mal kleiner), sie eignen sich also für kurze Clips. |
| **Bildrate** | 12–60 Bilder pro Sekunde. |
| **Auflösung** | Wie die Bilder, 4K, 1440p, 1080p oder 720p; nie vergrößert. Bis 1080p werden Kamera-RAWs in halber Größe gelesen, das ist schneller und immer noch scharf genug. |
| **Form** | Die Form des Videos; das Bild wird darauf zugeschnitten, die Vorschau umrandet den Zuschnitt. **Wie die Bilder** (kein Zuschnitt), **16:9**, **3:2** und **4:3** (richten sich nach der Ausrichtung der Bilder), **1:1 quadratisch** (der ganze Kreis eines Allsky-Fisheyes) oder **9:16 hochkant** (Handys). Bei 1080p: 1920 × 1080, 1620 × 1080, 1440 × 1080, 1080 × 1080 und 1080 × 1920. Mit Fisheye-Kreis warnt der Tab, wenn eine Form Himmel abschneidet. Bei Bildern eines Zirkular-Fisheyes stellt sich die Form von selbst auf 1:1, bis Sie eine wählen. |
| **Qualität** | Für MP4, WebM und JPEG-Bilder: höher = besseres Bild, größere Datei. |
| **Vorwärts, dann zurück abspielen** | Am Ende die Bilder noch einmal rückwärts, sodass das Video nahtlos in Schleife läuft. |
| **Letztes Bild halten** | Lässt das letzte Bild einige Sekunden stehen. |

Unter den Einstellungen: wie viele Bilder, wie lange das Video läuft und seine
Größe in Pixeln. **▶ Video erstellen** bleibt unten rechts sichtbar. Es arbeitet im Hintergrund, bis zu acht
Bilder gleichzeitig (weniger, wenn der Speicher knapp ist), mit Fortschrittsbalken (vergangene und verbleibende Zeit) und
**✖ Abbrechen** (nichts bleibt erhalten). Danach zeigt ein Bericht die Bilder,
Größe, Bildrate und Länge des Videos, die benötigte Zeit und die Datei mit
ihrer Größe, oder was schiefging. Zum Beispiel wurden 69 RAW-Bilder (24 MP)
mit Entflackern in etwa einer halben Minute auf einem Desktop-PC zu einem
1080p-MP4.

---

## 11. RAW-Dateien

Unterstützt: **Canon CR2 und CR3, Nikon NEF und NRW, Sony ARW und SRF, DNG,
Fuji RAF, Olympus ORF, Panasonic RW2, Pentax PEF, Samsung SRW** und weitere.
Die genaue Kameraunterstützung hängt vom Decoder ab; der eingebaute kennt die
meisten Kameras der letzten zwei Jahrzehnte, LibRaw (falls installiert) etwa
1250 Kameras.

**RAW über** wählt den Decoder:

| Option | Decoder | Eigenschaften |
|---|---|---|
| **auto** | der erste, der funktioniert, in der Reihenfolge unten; hat ein Foto eine `.pp3`-Datei, zuerst RawTherapee | empfohlen |
| **eingebaut** | der eigene Decoder des Programms | immer verfügbar, schnell; neutrale Umwandlung mit den Farben und dem Weißabgleich der Kamera, ohne automatisches Aufhellen, sodass alle Bilder dieselbe Belichtung behalten |
| **libraw** | `dcraw_emu` (LibRaw) | ähnlich wie built-in; für Kameras, die der eingebaute Decoder nicht kennt |
| **rawtherapee** | `rawtherapee-cli` | **verwendet Ihre RawTherapee-Bearbeitungen** aus `foto.NEF.pp3`; sonst das Standard-Aussehen von RawTherapee |
| **darktable** | `darktable-cli` | Standard-Umwandlung von darktable (einschließlich Objektivkorrektur, wo verfügbar); am langsamsten |
| **dcraw** | `dcraw` | Notlösung; kann kein CR3 lesen |

Nur built-in ist immer verfügbar; die anderen erscheinen, wenn das jeweilige
Programm auf dem Computer installiert ist. Das Sterne-Stacken braucht lineare
Daten und verwendet daher nur built-in, libraw oder dcraw.

Die externen Decoder schreiben ein 16-Bit-Bild in einen temporären Ordner,
der danach gelöscht wird. Neben Ihre Fotos wird nichts geschrieben.

**Tipp:** Für einheitliche Farben im ganzen Panorama verwenden Sie für alle
Bilder dieselben Bearbeitungen (dasselbe `.pp3`-Profil), oder nehmen Sie
**eingebaut** und korrigieren Sie die Farben anschließend.

---

## 12. FITS-Dateien (Astronomie)

Dateien mit der Endung **`.fits`, `.fit` oder `.fts`** werden direkt gelesen,
ohne zusätzliche Software. Unterstützt:

| Inhalt | Beispiele | Wie es gelesen wird |
|---|---|---|
| **8-, 16-, 32- und 64-Bit-Ganzzahlen, 32- und 64-Bit-Gleitkomma** | Kameraaufnahmen, Stacking-Ergebnisse | auf 0…1 skaliert (16 Bit vorzeichenlos: 0…65535) |
| **Farbe (3 Ebenen)** | gestackte Ergebnisse aus Siril, PixInsight, DSS | als RGB |
| **Mono** | Monochromkameras, einzelne Filter | als Grau |
| **Rohdaten von Farbkameras (Bayer)** | Bilder von ZWO, ToupTek, QHY … mit Header `BAYERPAT` (RGGB, BGGR, GRBG, GBRG) | Debayering; mit **halbe Größe** ein Farbpixel pro 2×2-Zelle (schnell, sauber), sonst Interpolation in voller Größe |
| **Zeilenreihenfolge** | `ROWORDER` = `TOP-DOWN` oder `BOTTOM-UP` (FITS-Standard) | das Bild wird richtig herum angezeigt |

Nicht unterstützt: **kachelkomprimierte Dateien (`.fz`)**. Entpacken Sie diese
zuerst, z. B. mit `funpack`. Weitere Teile einer Datei (Tabellen,
ICC-Profile) werden ignoriert; verwendet wird das erste Bild.

**Hinweise zu Deep-Sky-Mosaiken:**

- Verwenden Sie die Voreinstellung **Deep-Sky-Mosaik**. Teleskop-Kacheln
  verschieben und drehen sich nur (Bildfeldrotation), was das Modell
  *similarity* genau beschreibt.
- **Gestackte, kalibrierte Kacheln** lassen sich am besten zusammenfügen.
  Einzelne kurze Aufnahmen haben wenige sichtbare Sterne und viel Rauschen.
- Rohdaten von Farbkameras sind nicht weißabgeglichen und wirken daher grün;
  die Streckung ändert die Farbbalance nicht.
- Speichern Sie als **FITS**, um in Siril oder PixInsight weiterzuarbeiten
  (Gradientenentfernung, Farbkalibrierung, endgültige Streckung). Die
  FITS-Ausgabe behält die linearen Werte.

**Farbfilter-Matrix.** Bilder farbiger Astrokameras werden nach dem Muster
debayert, das ihr Header nennt (BAYERPAT). In Sterne stacken setzt
**RAW-Konvertierung** (Erweitert) → **Farbfilter-Matrix (FITS / XISF)** es von
Hand: **Aus der Datei**, ein Muster (RGGB, BGGR, GRBG, GBRG) für Dateien ohne
eines, oder **Mono (kein Debayer)** für eine Monokamera, deren Dateien ein
Muster angeben. **Halbe Größe** debayert als Superpixel: ein Farbpixel je
2×2, ohne Interpolation. Mono-Bilder werden in FITS und XISF als eine Ebene
gespeichert.

---

## 13. Speichern

Klicken Sie auf **Panorama speichern…** und wählen Sie einen Dateinamen. Der
Dateityp richtet sich nach der Endung:

| Endung | Ergebnis |
|---|---|
| `.tif` / `.tiff` | 16 Bit pro Kanal, am besten für die Weiterbearbeitung; gespeichert **wie angezeigt** (mit Belichtung und Streckung) |
| `.png` | 16 Bit pro Kanal; wie angezeigt |
| `.jpg` | 8 Bit pro Kanal, kleinere Datei; wie angezeigt |
| `.fits` / `.fit` / `.fts` | 32-Bit-Gleitkomma, drei Farbebenen; **linear** (Belichtung und Helligkeitsfaktoren angewendet, aber **keine Streckung** und kein Beschneiden), für Astronomie-Software |

**Format** (über **Ausgabegröße**) wählt den Typ. **automatisch** richtet sich
nach den Fotos und zeigt, was es wählt: JPEG, wenn alle Fotos JPEG sind
(Handys), FITS oder XISF, wenn alle Bilder es sind, sonst 16-Bit-TIFF. Der
Speichern-Dialog bietet dieselben Typen (unter Windows bei *Dateityp*); ein
ohne Typ eingetippter Name bekommt den gewählten.

**Ausgabegröße** (über der Speichern-Schaltfläche) legt die Größe des
gespeicherten Panoramas fest, in % der vollen Kameraauflösung; die Zeile
darunter zeigt die Größe in Pixeln (nach einer Vorschau). ¼, ½ und full
sind Schnellwahlen (**2× Ausgabegröße** steht in Schritt 4 unter **Erweitert**). 100 % behält alle Details; mit **halbe Größe** geladene
RAW-Dateien werden beim Speichern erneut in voller Größe gelesen, das braucht
mehr Zeit und Speicher. 50 % oder 25 % ergeben schnell eine kleinere Datei,
über 100 % wird vergrößert (ohne neue Details). Unter 100 % ist jedes Pixel des Panoramas der Mittelwert der Fotopixel, die es abdeckt: ein kleineres Panorama rauscht also auch weniger, statt nur kleiner zu sein. Eine Mercator- oder Zylinderansicht vergrößert den Himmel aber nach oben hin: weit oben werden die Fotos auch bei 25–50 % in ihrer eigenen Größe oder größer gezeigt, dort wird der Himmel also nicht glatter.

Würden Teile des Panoramas über die Pixel der Kamera hinaus vergrößert (um mehr
als 1,25×, auf mehr als 2 % der Fläche), sagt eine orange Zeile ⚠ unter der
Größe, wie stark: dort weicher und verrauschter, und eine größere Datei ohne
mehr Details. Eine kleinere Größe hilft; bei einem Panorama bis zum Zenit
vergrößert die Projektion stereographisch oder Fisheye den oberen Himmel viel
weniger als Mercator, zylindrisch oder sphärisch.

Darunter zeigt eine Schätzung, wie viel Speicher das Speichern braucht und wie
groß die Datei werden kann, neben dem freien Platz. Passt es nicht, wird sie
orange (⚠); der Tooltip sagt, was zu tun ist. Das Speichern lehnt dann mit
demselben Rat ab, statt den Speicher zu füllen, wodurch der ganze Computer
nicht mehr reagieren würde. Das Laden hält bei fast vollem Speicher früher an
und meldet es.

Ein großes Panorama, das nicht auf einmal in den Speicher passt, wird in
Streifen von Zeilen berechnet; die Statuszeile zählt dann die Streifen. Ganz
gehalten wird nur das fertige Panorama, im Format der Datei (3 Byte pro Pixel
für JPEG, 6 für 16-Bit-TIFF und PNG), und Fotos, die in voller Größe neu
gelesen werden, in halber Genauigkeit. Ein 16-Bit-TIFF mit 20 000 × 8 000 px
braucht so etwa 1 GB plus einen Streifen und die Fotos, wo es früher etwa
8 GB brauchte. Beim Überblenden **Smart** wird jeder Streifen mit Überlappung
berechnet, sodass die Streifen ohne sichtbare Stufe aneinander anschließen.
Das Speichern nutzt nie mehr als 85 % des Speichers.

Panoramen, die breiter oder höher als 60 000 px würden, werden abgelehnt. Das
bedeutet fast immer, dass ein Paar falsch zugeordnet ist oder die Projektion
ungeeignet ist; probieren Sie cylindrical oder spherical.

Während der Arbeit zeigt die Statuszeile die vergangene Zeit. Nach dem
Speichern fasst ein kurzer **Bericht** unter dem Save-Knopf alles zusammen:
wie viele Fotos im Panorama sind (und wie viele nicht passten), die Zeit zum
Zusammenfügen (Laden, Zuordnen und Vorschauen seit dem ersten Foto), die Zeit
zum Speichern, die Größe in Pixeln und die Datei mit ihrer Größe, oder den
Fehler, falls das Speichern scheiterte. × schließt ihn.

**Linear oder gestreckt.** Über **Panorama speichern…** speichert **Linear
(zur Bearbeitung)** das Panorama ohne Streckung (mit Belichtung und
Helligkeitsfaktoren), für Astronomie-Software, und **Gestreckt (zum Ansehen)**
so, wie es gezeigt wird. Solange Sie nicht wählen, sind FITS und XISF linear
und TIFF, PNG und JPEG gestreckt. Lineare Daten brauchen viele Stufen:
speichern Sie sie als FITS, XISF oder TIFF, nicht als JPEG oder PNG. Bei JPEG und PNG wird die Wahl nicht gezeigt: sie werden immer so gespeichert, wie sie zu sehen sind.

**Was Sie sehen und was gespeichert wird.** Eine lineare Datei enthält das
Licht wie gemessen: richtig für die Weiterverarbeitung, aber in gewöhnlichen
Betrachtern fast schwarz. Damit der Bildschirm nicht täuscht:

- **Ansicht: Wie gespeichert** (Voreinstellung in Panorama; das Sternstacking zeigt es immer) zeigt, was die
  Datei enthalten wird. Eine lineare Datei wird nur für den Bildschirm
  aufgehellt gezeigt; die Datei bleibt linear.
- Eine Zeile unter dem Bild sagt, was die Datei enthalten wird: das gestreckte
  Bild oder die linearen Daten.
- Die übrigen Einträge von **Ansicht** (die Anzeigemodi von Siril) ändern nur den
  Bildschirm. Solange einer gewählt ist, steht der orange Hinweis **nur Ansicht**
  daneben.
- Erhält die Datei lineare Daten, ist ausgegraut, was nicht in ihr wäre:
  **5 · Strecken** im Panorama, **Hoher Dynamikumfang**, **Ton** und **Farbraum** im Sternstacking. Die
  Nachbearbeitung zeigt stattdessen eine orange Zeile, weil ihre Vorschau das
  fertige Aussehen zeigt.
- Um das Bild so zu speichern, wie Sie es sehen, wählen Sie **Gestreckt (zum Ansehen)**.

**Farbprofil und Kameradaten.** TIFF-, PNG- und JPEG-Dateien enthalten ein
Farbprofil (ICC), sodass Editoren und Betrachter wie darktable, GIMP oder
Lightroom sie in den richtigen Farben zeigen. Ein Bild behält den Farbraum
dessen, woraus es entstand: Ein Stack in Adobe RGB bleibt Adobe RGB (siehe 8),
ein Handyfoto in Display P3 bleibt Display P3. RAW-Fotos und Fotos ohne Profil
ergeben sRGB, lineare Daten aus FITS- oder XISF-Fotos lineares sRGB (gestreckt
sRGB); ein Panorama aus Fotos mit verschiedenen Profilen ist sRGB. Bilder
enthalten auch die Kameradaten (EXIF) des Referenzfotos: Kamera, Objektiv,
Belichtungszeit, Blende, ISO, Brennweite, Datum und Uhrzeit; das Panorama ist
als aufrecht und als mit PanoStitch erstellt markiert. Die Nachbearbeitung
behält Farbraum und Kameradaten der geöffneten Datei. Stacks enthalten nur das
Profil. FITS und XISF behalten ihre eigenen Astronomie-Schlüsselwörter.

Entfernen Sie den Haken bei **Kameradaten (EXIF)** über der Schaltfläche
Speichern (Panorama und Nachbearbeitung), um ohne sie zu speichern. Die
**GPS-Position**, die Kamera oder Telefon aufgezeichnet haben, kommt nur mit,
wenn ihr eigenes Kästchen angehakt ist, damit ein geteiltes Bild den Ort nicht
verrät. Beide Einstellungen werden gemerkt.

---

## 14. Fehlerbehebung

| Problem | Lösungsansatz |
|---|---|
| **Kein Fenster erscheint** | Unter Windows nennt eine Meldung den Grund; unter Linux und macOS das Programm im Terminal starten und die Fehlermeldung dort lesen. Das Fenster braucht OpenGL 2.0 oder neuer: Grafiktreiber aktualisieren (bei alten PCs den des Grafikchip-Herstellers). |
| **Das Programm wurde unerwartet beendet** | Beim nächsten Start meldet es die Statuszeile. Die Details stehen in `crash.log` im Einstellungsordner (Linux `~/.config/panostitch`, Windows `%APPDATA%\panostitch`, macOS `~/Library/Application Support/panostitch`); bitte beim Melden des Problems anhängen. |
| **Bedienelemente am Rand abgeschnitten** | Den Rand zwischen Seitenleiste und Bild breiter ziehen. |
| **„Busy – wait…“** | Ein Schritt läuft noch; warten Sie, bis sich die Statuszeile ändert. |
| **Ein Bild wird beim Laden übersprungen** | Die Statuszeile nennt Datei und Grund. Bei RAW einen anderen Konverter unter **RAW über** probieren. `.fz`-FITS-Dateien zuerst entpacken. |
| **Panorama ist fast schwarz** | Fotos: **Automatische Belichtung** klicken oder **Belichtung (EV)** erhöhen (Nachtaufnahmen brauchen oft +1,5 bis +4), oder die Fotos in RawTherapee bearbeiten (deren `.pp3`-Dateien werden dann verwendet). FITS und andere lineare Daten: **Automatisch strecken** klicken. |
| **FITS-Bilder sind nach dem Laden schwarz oder weiß** | Die automatische Streckung beim Laden beruht auf allen FITS-Bildern; ein stark über- oder unterbelichtetes Bild kann sie verfälschen. Solche Bilder entfernen, dann **Automatisch strecken** klicken (oder **Strecken zurücksetzen** und von Hand einstellen). |
| **FITS-Bilder wirken grün** | Rohdaten von Farbkameras sind nicht weißabgeglichen. Zuerst stacken und farbkalibrieren, oder die Farben des Ergebnisses in Astronomie-Software korrigieren. |
| **Wenige gelbe Punkte** | **Eckenschwelle** senken; **Max. Merkmale** erhöhen; **Erkennungsgröße** erhöhen. |
| **Punkte vor allem auf Gras, Himmel oder Rauschen** | **Entrauschen** auf 2–3 erhöhen. |
| **Bilder mit `NICHT VERBUNDEN` markiert** | Ansehen: Überlappen sie wirklich mit einem anderen Bild? Aus der Hand fotografiert (Handy): Vorgabe **aus der Hand / Handy / innen** wählen und erneut **Zuordnen**. **Verhältnistest** (0,85–0,9) und **Max. Abstand** (0,4) erhöhen, **Min. Inlier** senken, **Entrauschen** erhöhen, dann erneut **Zuordnen**. Klappt es weiterhin nicht, **nicht verbundene Bilder zeigen** einschalten und die Bilder mit **Strg + Ziehen** platzieren. |
| **Ein Loch im Zenit, oder Bilder nur mit Himmel `NICHT VERBUNDEN`** | Die RAW-Dateien verwenden (ihre Brennweite und Aufnahmezeit werden gebraucht), **alle Paare** beibehalten und erneut **Zuordnen**: Bilder nur mit Himmel werden dann über ihre Sterne zugeordnet. Jedes Himmelsbild braucht einige Dutzend Sterne und eine gute Überlappung mit seinen Nachbarn. |
| **Reihen nach unten (oder der Nadir) `NICHT VERBUNDEN`** | Boden aus der Nähe verschiebt sich bei der kleinsten Bewegung der Kamera (Parallaxe), und Gras ist nachts dunkel und vor allem Rauschen. Ausgelassene Fotos werden von selbst noch einmal versucht, mit den schwachen Details der dunklen Stellen. Bleiben trotzdem welche übrig: die Bodenreihen mit einem Panoramakopf aufnehmen, der sich um das Objektiv dreht, oder den Nadir später abdecken. |
| **Wolken, Wasser oder andere bewegte Dinge** | Sie verändern sich zwischen den Aufnahmen und lassen sich daher nicht zuverlässig zuordnen (Bilder nur mit Wolken bleiben meist unverbunden). Solche Teile schnell nacheinander aufnehmen oder von Hand platzieren. |
| **Ein falsches Paar wird verwendet** (Linien in alle Richtungen, Bilder am falschen Platz) | Im Menü **Paar** auswählen und **Paar verwerfen** klicken. Mit eingeschaltetem **verfeinern** werden die meisten solchen Paare automatisch verworfen. |
| **Geisterbilder (doppelte Objekte)** | **verfeinern** eingeschaltet lassen und **Blend → smart** (Standard) verwenden. Verbleibende Probleme stammen von Dingen, die sich zwischen den Aufnahmen verändert haben (z. B. eine Taschenlampe, die nur auf einem Foto leuchtet), oder von **Parallaxe**: Nahe Objekte verschieben sich gegenüber dem Hintergrund, wenn die Kamera nicht um ihr Objektiv (den „Nodalpunkt“) gedreht wird. |
| **Sichtbare Helligkeitssprünge** | **◌ Vignettierung** (Streifen im klaren Himmel) oder **Angleichen**, dann einzelne Bilder mit **Helligkeit (Ausw.)** feinjustieren. Flecken in anderer Farbe: **Angleichen** (es gleicht auch die Farbe an). |
| **Eine Naht, an der ein Foto auf einer Seite heller ist** | **◌ Vignettierung** mit eingeschalteten **Verläufen je Foto**: Der Himmel wurde während der Aufnahme heller (Stadtlichter, Dämmerung, Mond), oder ein Reflex. |
| **Gebogener Horizont** | **Neigung** anpassen (und **Rollen**, wenn er schief ist). |
| **Oben oder unten stark gedehnt** | Projektion **sphärisch** verwenden; die Statuszeile schlägt sie vor, wenn das Panorama weit nach oben oder unten reicht. |
| **Panorama gestaucht oder gedehnt** | **Brennweite (× auto)** anpassen. |
| **Riesiges, verzerrtes Panorama** | Ein falsches Paar (Paare prüfen), oder **sphärisch** / **zylindrisch** statt rectilinear verwenden. |
| **Langsam oder Speicher reicht nicht** | Vor dem Laden **halbe Größe** einschalten; **Vorschaugröße** senken. Bilder in voller Auflösung brauchen etwa 12 Byte pro Pixel, rund 300 MB für ein 24-MP-Bild (75 MB in halber Größe). Bei vielen Bildern dauert die Zuordnung *all pairs* länger; *grid* ist schneller, wenn Sie die Anordnung kennen. Braucht das Speichern mehr Speicher als frei ist, nennt die Meldung die **Ausgabegröße**, die passt. |
| **Auto crop lässt nur einen schmalen Streifen übrig** | Das Panorama ist gebogen. Zuerst mit **Neigung** und **Rollen** begradigen (und eine passende Projektion wählen), dann erneut **Automatisch beschneiden**. |
| **Ein Projekt öffnet sich ohne einige Bilder** | Die Statuszeile listet die fehlenden Dateien auf. Sie wurden verschoben oder umbenannt, und nicht zusammen mit der Projektdatei. Zurücklegen oder erneut hinzufügen und zuordnen. |
| **Rückgängig tut nichts** | Rückgängig wirkt auf abgeschlossene Änderungen; nach der letzten Änderung kurz warten. Während ein Schritt läuft (*Busy*), wartet es. |
| **Alles ist langsam** | Vor dem Laden **halbe Größe** einschalten (RAW und FITS von Farbkameras); **Vorschaugröße** verringern. Im Stacking-Tab **Halbe Größe** unter RAW conversion. |

---

## 15. Verwendung ohne Fenster

`panocli` (`panocli.exe`) erledigt, was die Tabs tun, ohne Fenster: auf einem
Server, über SSH, in einem Skript oder für einen Stapel Panoramen über Nacht.
Es führt den Code des Fensters selbst aus, die Ergebnisse sind also dieselben,
und es ändert nie die Einstellungen des Fensters. `panocli --help` listet die
Befehle, `panocli BEFEHL --help` die Optionen eines Befehls. Der Fortschritt
erscheint im Terminal (`--quiet`: keiner); der Rückgabewert ist 0, wenn die
Datei geschrieben wurde, sonst 1 mit einer Fehlermeldung.

| Befehl | Was er tut |
|---|---|
| `panocli pano BILDER…` | Ein Panorama, wie der Tab Panorama (Bilder, ein Ordner oder eine `.ppr`). |
| `panocli stack LIGHTS…` | Sterne stacken, wie der Tab Sterne stacken (auch `panostack`). |
| `panocli combine STACKS…` | Mono-Stacks mehrerer Filter zu Farbe kombiniert (Nachbearbeitung, Kanäle kombinieren). |
| `panocli finish BILD` | Nachbearbeitung: eine gespeicherte Vorgabe, Streckung, Licht, Farbe, Größe. |
| `panocli timelapse FRAMES…` | Ein Zeitraffervideo (MP4, WebM, GIF) oder nummerierte Bilder. |
| `panocli run PROJEKT` | Ein gespeichertes Projekt, erstellt wie im Fenster (`.ppr`, `.stackproj`, `.tlproj`). |

**Panoramen:**

```
panocli pano fotos/ -o pano.tif                           # alle Bilder eines Ordners
panocli pano *.NEF --preset astro --projection spherical --auto-horizon \
        --vignetting --crop -o milchstrasse.tif
panocli pano fotos/ --size 50 --save-project pano.ppr -o klein.jpg
panocli run pano.ppr -o pano.tif                     # ein im Fenster eingerichtetes Projekt
```

`--preset` day, handheld, astro, deep-sky, macro oder scan; `--projection` jede der
[Projektionen](#6-projektionen) (z. B. `cylindrical`, `fisheye`,
`little_planet`); `--blend` smart, feather, seam oder average; `--yaw`,
`--pitch`, `--roll` in Grad; `--auto-horizon`; `--no-even-out` (Helligkeit und Farbe der Fotos wie aufgenommen lassen); `--vignetting` (mit Verläufen
je Foto, `--no-gradients` ohne), oder `--corners EV` von Hand; `--crop`
(automatischer Zuschnitt); `--fill` (leere Bereiche füllen); `--size PROZENT`;
`--no-solve` (keine Astrometrie). `--pairs` gibt jedes Bildpaar aus: zugeordnete Punkte, Inlier und ob es angenommen wurde oder warum nicht. Ein Projekt behält seine Zuordnungen;
Einstellungen, die eine angegebene Option nicht ändert, bleiben wie im Projekt; `--rematch` ordnet neu zu. Die Kameradaten (EXIF) der Fotos kommen ins Panorama: `--no-exif` lässt sie weg, `--gps` behält auch die GPS-Position (`finish` kennt dieselben beiden Optionen; die Kästchen des Fensters gelten hier nicht).

`--pre-ev EV`, `--pre-temperature X` (−100…100 oder Kelvin: `5500K`) und `--pre-tint X` bearbeiten jedes
Foto vor dem Zusammenfügen vor (siehe [Fotos vorbearbeiten](#41-bilder-images)); die Gruppen eines Projekts behalten ihre eigene. `--ignore-orientation`: wie **EXIF-Ausrichtung ignorieren** (ein Projekt behält seine Wahl). `--pre-hot-pixels` entfernt die Hotpixel, `--remove-trails` findet Satelliten- und Flugzeugspuren und übermalt sie; die Ausgabegröße wird gemeldet, wenn sie Teile des Panoramas vergrößert.

**Sterne stacken:**

```
panocli stack --preset milky-way --darks darks/ -o nacht.tif lights/
panocli stack --mode trails --fade in --fill-gaps --auto-sky -o spuren.jpg lights/
panocli stack --preset narrowband --darks darks/ --flats flats/ -o m16.fits lights/
panocli stack --preview lights/                          # schnelle Kontrolle, nichts wird gespeichert
```

Alle Einstellungen des Tabs haben eine Option: die Vorgaben (`milky-way`,
`trails`, `deep-sky`, `narrowband`), Kalibrierbilder, der Himmelsbereich
(`--horizon`, `--auto-sky`, `--all-sky`), Verwerfen, Normalisierung,
Hintergrundextraktion (`--bgx`, `--bg-model rbf`, `--bg-strength`),
Farbkalibrierung, die Streckung, und für Filter: `--filter 1=Ha` (ein
Filterrad, das nur seine Position schreibt), `--palette SHO`,
`--strength SII=2`, `--green`, `--magenta`, `--cal OIII:flats=Ha` (die
Kalibrierung eines Filters von einem anderen), `--plain` (nur die Stacks,
kein Farbbild). `--ignore-orientation` stackt die Bilder so, wie der Sensor sie aufgenommen hat. Optionen neben `--preset` ändern die Voreinstellung, in beliebiger Reihenfolge (`--preset milky-way --mode accumulation` akkumuliert). Der Bildbericht und das Prozessprotokoll erscheinen am Ende.
`panostack` ist derselbe Befehl (`panostack OPTIONEN LIGHTS…`).

**Kombinieren, Nachbearbeitung, Zeitraffer:**

```
panocli combine m16_Ha.fits m16_OIII.fits m16_SII.fits --palette SHO --green 0.6 -o m16.fits
panocli combine rot.fits=R gruen.fits=G blau.fits=B --stretch auto -o rgb.tif
panocli finish pano.tif --preset "Mein Nachtlook" --long-edge 2048 -o forum.jpg
panocli finish stack.fits --stretch auto --bgx --colorcal --saturation 1.2 --mix blue=0,20,-30 -o ergebnis.tif
panocli timelapse frames/ --fps 25 --resolution 4k --deflicker strong --zoom 10 -o nacht.mp4
```

Der Filter eines Stacks kommt aus seinem FILTER-Schlüsselwort oder Namen,
oder wird nach `=` angegeben. `--preset` verwendet eine im Tab
Nachbearbeitung gespeicherte Vorgabe; `--look DATEI` liest eine
Vorgabedatei. Das Format des Zeitraffers folgt dem Ausgabenamen (`.mp4`,
`.webm`, `.gif`, sonst nummerierte Bilder); MP4 und WebM brauchen ffmpeg.

Weitere Optionen von `finish`: `--texture`, `--clarity` und `--dehaze` (−1 … 1), `--temperature` (−100 … 100, oder in Kelvin wie `3200K`) und `--tint` (−100 … 100), `--mix FARBE=FARBTON,SÄTTIGUNG,HELLIGKEIT` (der Farbmischer, je −100 … 100; `red`, `orange`, `yellow`, `green`, `aqua`, `blue`, `purple` oder `magenta`; für mehrere Farben wiederholen), `--sharpen` (0 … 5) mit `--sharpen-radius`, `--bg-rbf` (das RBF-Modell für `--bgx`) und `--fisheye` für den Fisheye-Modus: ohne Wert wird der Bildkreis im Bild gefunden, oder man gibt ihn als `CX,CY,R` an (Anteile der Breite); `--fisheye-black` macht das Außen schwarz. Beim Stacken misst `--bg-fisheye` den Hintergrund nur im Bildkreis.

**Kamerafahrt und abgeschnittene Enden eines Zeitraffers:** `--zoom` und `--pan` sind Prozentwerte wie im Tab (`--zoom 10`; ein Wert bis 0.5 gilt als Anteil, `0.1` ist also auch 10 %). `--skip-first N` und `--skip-last N` lassen die ersten und letzten N Bilder aus.

**Einen Zeitraffer mit seinen Nachbarbildern säubern** (im Tab Zeitraffer: **Bereinigung**, Kapitel 10): `--hot-pixels` entfernt Hotpixel (helle Punkte an derselben Stelle in jedem Bild); `--remove-trails` entfernt die Spuren von Flugzeugen, Satelliten und Meteoren aus dem Himmel; `--sky-frames N` mittelt den Himmel über N an den Sternen ausgerichtete Bilder (3, 5, 7 oder 9: weniger Sternflackern und Himmelsrauschen), `--foreground-frames N` den Vordergrund über N Bilder (weniger Rauschen). `--sky-mask DATEI` gibt dafür den Himmel vor (weiß = Himmel, schwarz = Vordergrund, grau = gemischt; beliebige Größe); ohne sie wird der Himmel selbst gefunden.

**Weniger Speicher:** Ein Server, ein geteilter Rechner oder ein Container
kann dem Programm weniger Speicher geben, als die Maschine hat.
Container-Grenzen (Linux-cgroups) werden von selbst beachtet;
`PANOSTITCH_MAX_MEMORY=6` hält das Programm auf jedem System bei 6 GB (auch
im Fenster). Bilder werden dann zu weniger auf einmal geladen, und eine zum
Speichern zu große Datei nennt die Ausgabegröße, die passt.

**Zusammenfügen aus einem eigenen Rust-Programm:** PanoStitch als Abhängigkeit
eintragen (`panostitch = { path = "…/PanoStitch" }` in der `Cargo.toml`), dann:

```rust
use panostitch::io;
use panostitch::stitcher::{self, Projection, StitchParams};

fn main() -> Result<(), String> {
    let paths = vec!["a.NEF".to_string(), "b.NEF".into(), "c.NEF".into()];
    let p = StitchParams { projection: Projection::Spherical, ..Default::default() };
    let pano = stitcher::stitch_files(&paths, &p, true, &mut |m| println!("{m}"))?;
    io::save_panorama("pano.tif", &pano)
}
```

Ein vollständiges Beispiel ist `examples/scripted.rs`
(`cargo run --release --example scripted -- a.NEF b.NEF c.NEF`).
`stitch_files(pfade, parameter, raw_half, log)` lädt die Bilder und fügt sie
zusammen; `stitch(bilder, parameter, log)` fügt Bilder zusammen, die schon im
Speicher sind. Die Felder von `StitchParams` mit ihren Standardwerten:

| Feld | Standard | Bedeutung |
|---|---|---|
| `layout` | Layout::All | welche Paare zugeordnet werden: `All`, `Sequential`, `Grid` |
| `cols`, `snake` | 0 (all images), `false` | Gitteranordnung |
| `refine` | `true` | globale Verfeinerung |
| `feature_scale` | `0.5` | Maßstab der Merkmalsuche |
| `nkeypoints` | `5000` |  |
| `denoise` | `1.5` |  |
| `ratio` | `0.8` |  |
| `max_distance` | `0.35` |  |
| `model` | `Model::Homography` | `Homography`, `Affine`, `Similarity`, `Translation` |
| `ransac_thresh` | `5.0` |  |
| `min_inliers` | `20` |  |
| `projection` | `Projection::Cylindrical` | jede aus [Projektionen](#6-projektionen), z. B. `Fisheye`, `LittlePlanet`, `Mollweide` |
| `blend` | `Blend::Smart` | `Smart`, `Feather`, `Seam`, `Average` |
| `sharpness` | `3.0` | Modus feather: höher = schmalere Übergänge |

**FITS-Mosaik mit gestrecktem TIFF und linearem FITS-Ergebnis:**

```rust
use panostitch::stitcher::{Model, Projection, StitchParams};

let p = StitchParams { model: Model::Similarity, refine: false,
                       projection: Projection::Rectilinear, denoise: 0.75, ..Default::default() };
let mosaic = stitcher::stitch_files(&tiles, &p, false, &mut |_| {})?;
io::save_panorama("mosaic.fits", &mosaic)?;                          // linear
let (black, mid, white) = stitcher::auto_stretch(&mosaic, 0.25, 2.8);
io::save_panorama("mosaic.tif", &stitcher::hist_stretch(&mosaic, black, mid, white))?;
```

Sterne stacken im Code: einen `stacker::StackConfig` füllen (ausgehend von
`StackConfig::default()`) und `stacker::stack(&config, false, &progress, None)` aufrufen.

---

## 16. Dateien

| Datei | Zweck |
|---|---|
| `panostitch` (`panostitch.exe`, `PanoStitch.app`) | Das Programm (das Fenster). |
| `panocli` (`panocli.exe`) | Alles von der Kommandozeile, ohne Fenster (`panocli --help`). |
| `panostack` (`panostack.exe`) | Sterne stacken von der Kommandozeile (`panostack --help`, dasselbe wie `panocli stack`). |
| `*.ppr`, `*.stackproj`, `*.tlproj` | Ihre Projektdateien (wo immer Sie sie speichern). |
| `ui.toml` im Einstellungsordner | Die Schalter für das Aussehen (siehe [Programm starten](#12-programm-starten)). |
| `remembered/`, `recent_projects.txt`, `last_folder.txt` im Einstellungsordner | Die für den nächsten Start gemerkten Einstellungen, die letzten Projekte, der Ordner, in dem Dateidialoge beginnen. Löschen, um frisch anzufangen. |
| `docs/manual_de.md` | Dieses Handbuch (Deutsch). |
| `docs/manual_en.md`, `docs/manual_cs.md`, `docs/manual_es.md`, `docs/manual_fr.md`, `docs/manual_pl.md` | Das Handbuch auf Englisch, Tschechisch, Spanisch, Französisch und Polnisch. |

Quellcode (um das Programm selbst zu bauen):

| Pfad | Inhalt |
|---|---|
| `Cargo.toml` | Das Projekt und die verwendeten Bibliotheken. |
| `src/image.rs`, `src/io/` | Bilder; Laden und Speichern (JPEG, PNG, TIFF, BMP, RAW, FITS, XISF). |
| `src/stitcher/` | Zusammenfügen: Merkmale, Zuordnung, Platzierung, Verfeinerung, Projektionen, Überblendung. |
| `src/stacker/` | Sterne stacken. |
| `src/finish.rs` | Nachbearbeitung: Geometrie, Streckungen (MTF, Arcsinh, GHS), Weißabgleich, Licht, Kurven, Farbe, Detail. |
| `src/gui/` | Das Fenster: die vier Tabs, die Dateidialoge, das eingebaute Handbuch und die Texte des Fensters in sechs Sprachen (`i18n_*.rs`). |
| `src/cli.rs` | Die Kommandozeile (`panocli`). |
| `src/bin/` | Die Programme: `panostitch` (das Fenster), `panocli` und `panostack`. |
| `tests/` | Tests: Stacken mit künstlichen Nachtszenen, Zusammenfügen, Nachbearbeitung, Dateiformate, die Tabs des Fensters (auch wie von einem Benutzer angeklickt) und die Kommandozeile. Ausführen mit `cargo test --release`. |
| `examples/scripted.rs` | Das Zusammenfügen aus eigenem Rust-Code verwenden. |

---

## 17. Häufige Fragen

**Ist es kostenlos? Schickt es meine Fotos irgendwohin?**
Es ist kostenlos und quelloffen (GNU GPL 3 oder neuer): ohne Konto, ohne Werbung, ohne Abo. Es verbindet sich nie mit dem Internet; Ihre Fotos bleiben auf Ihrem Computer.

**Windows oder macOS warnt beim Start.**
Die Downloads sind noch nicht signiert (Signaturzertifikate kosten Geld). Die Warnung betrifft die fehlende Signatur, nicht etwas, das im Programm gefunden wurde. Wie Sie es trotzdem starten: [Programm starten](#12-programm-starten).

**Wo ist der Tab Sterne stacken (oder die Astrometrie, FITS)?**
Im Modus **☀ Tag** sind die Werkzeuge für den Nachthimmel ausgeblendet. Klicken Sie oben rechts auf **★ Nacht**. Das Ausblenden ändert keine Einstellung.

**Mein Ergebnis ist schwarz, grau oder flau.**
Nachtfotos und Astro-Aufnahmen sind *linear*: das Licht, wie es gemessen wurde, und das sieht dunkel aus, bis es gestreckt wird. Klicken Sie auf **Automatisch strecken** (im Tab Panorama auch **Automatische Belichtung**). Eine Datei, gespeichert als **Linear (zur Bearbeitung)** (FITS, XISF, TIFF), sieht in gewöhnlichen Bildbetrachtern dunkel aus; das ist normal, sie ist für die Weiterbearbeitung gedacht. Für ein Bild zum Ansehen speichern Sie **Gestreckt (zum Ansehen)** oder JPEG / PNG. **Ansicht** → **Wie gespeichert** zeigt, was die Datei enthalten wird; siehe [Speichern](#13-speichern).

**Einige Fotos bleiben `NICHT VERBUNDEN`.**
Prüfen Sie, ob sich jedes wirklich mit einem Nachbarn überlappt (um ein Drittel oder mehr). Fotos aus der Hand oder vom Handy: Wählen Sie die Vorgabe **aus der Hand / Handy / innen** und dann erneut **Zuordnen**. Bilder nur mit Himmel brauchen die RAW-Dateien und **alle Paare**: Dann werden sie anhand ihrer Sterne zugeordnet. Boden nahe der Kamera verschiebt sich zwischen den Aufnahmen (Parallaxe) und passt womöglich gar nicht. Mehr unter [Fehlerbehebung](#14-fehlerbehebung); als letzter Ausweg **nicht verbundene Bilder zeigen** einschalten und die Bilder mit **Strg+Ziehen** platzieren.

**Mein Stack zeigt kleine farbige Striche oder Punkte.**
Hotpixel des Sensors: Das Ausrichten der Bilder an den Sternen zieht jedes zu einem kurzen roten, grünen oder blauen Strich. Am besten nehmen Sie Darks auf (gleiche Belichtung, ISO und Temperatur, mit Objektivdeckel) und fügen sie hinzu. Ohne Darks entfernt sie **Hotpixel entfernen** (Sterne stacken, unter den Light-Bildern).

**Es ist langsam oder der Speicher reicht nicht.**
Schalten Sie vor dem Laden **halbe Größe** ein (Panorama: **Erweitert** in der linken Spalte; Sterne stacken: **Halbe Größe**): 4× schneller, ein Viertel des Speichers. Im Tab Panorama werden RAW-Dateien zum Speichern erneut in voller Größe gelesen. Braucht das Speichern mehr Speicher als frei ist, nennt die Meldung die passende **Ausgabegröße**.

**Die RAW-Dateien meiner Kamera werden nicht gelesen oder sind gedreht.**
Versuchen Sie einen anderen Konverter unter **RAW über**; für eine Kamera, die der eingebaute Decoder nicht kennt, installieren Sie LibRaw und wählen **libraw**. Falsch gedrehte Fotos (senkrecht nach oben aufgenommen, gemischte Ausrichtungs-Tags): **EXIF-Ausrichtung ignorieren**. Siehe [RAW-Dateien](#11-raw-dateien).

**In welchem Format soll ich speichern?**
Zum Teilen oder Drucken: JPEG (klein) oder 16-Bit-TIFF (beste Qualität). Zur Weiterbearbeitung im Tab Nachbearbeitung, in Siril oder PixInsight: FITS oder XISF, **Linear (zur Bearbeitung)**. Siehe [Speichern](#13-speichern).

**Geht es auch ohne Fenster?**
Ja: `panocli` erledigt im Terminal, was die Tabs tun (`panocli --help`), und `panocli run` führt ein im Fenster gespeichertes Projekt erneut aus, etwa mit anderen Fotos. Siehe [Verwendung ohne Fenster](#15-verwendung-ohne-fenster).

**Etwas funktioniert nicht, oder Sie haben eine Idee?**
Melden Sie es auf der [Issue-Seite](https://github.com/AstroGibbon363/panostitch/issues): was Sie getan haben, was passiert ist, die PanoStitch-Version und Ihr System. Screenshots helfen; wenn sich das Programm geschlossen hat, hängen Sie `crash.log` an (siehe [Fehlerbehebung](#14-fehlerbehebung)). Ein kostenloses GitHub-Konto ist nötig.
