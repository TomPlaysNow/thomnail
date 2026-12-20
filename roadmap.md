# Thomnail – Roadmap

Stand: 20. Dezember 2026, Version 1.7.1 (zuletzt auf GitHub veröffentlicht: 1.7.0)

Ziel: macOS-App, die Videos in einem Ordner mit einem Frame aus dem Video als
Finder-Icon versieht. Die Position des Frames ist wählbar (Standard: Videomitte).

Repository: [TomPlaysNow/thomnail](https://github.com/TomPlaysNow/thomnail)

---

## Tech Stack

| Komponente | Umsetzung |
|---|---|
| App | Tauri 2 mit Rust (bis 1.3.0: Electron) |
| Oberfläche | React und TypeScript, gebaut mit Vite |
| Video | direkter Aufruf von ffmpeg und ffprobe, separat installiert |
| Finder-Icon | Swift-Helfer mit `NSWorkspace.setIcon` |
| Verteilung | ZIP für Apple Silicon, ad-hoc signiert |

Architektur, Projektstruktur und Build-Anleitung stehen im
[README](README.md).

---

## Erledigt

### Verarbeitung
- [x] Videos im Ordner finden, auf Wunsch mit Unterordnern
- [x] 12 Videoformate (1.7.0)
- [x] Frame-Position von 1 bis 99 % wählbar
- [x] Icons mit 512 × 512 Pixeln und transparentem Rand (1.5.0)
- [x] Bereits verarbeitete Dateien überspringen, passend zur Frame-Position (1.7.1)
- [x] Laufenden Job abbrechen (1.7.0)
- [x] FFmpeg automatisch finden oder Pfad selbst festlegen

### Oberfläche
- [x] Ordner per Dialog oder Drag-and-drop wählen
- [x] Fortschritt, Status pro Datei und Zusammenfassung
- [x] Verständliche Fehlermeldungen mit technischen Details
- [x] Aurora-Design mit passendem App-Icon
- [x] Sechs Sprachen: Englisch, Deutsch, Chinesisch, Hindi, Spanisch, Französisch (1.6.0)
- [x] Tastaturbedienung und Screenreader-Ansagen verbessert (1.7.0)

### Technik und Veröffentlichung
- [x] Umstieg von Electron auf Tauri und Rust (1.4.0)
- [x] Übernahme der Einstellungen aus älteren Versionen
- [x] Lizenztexte aller Abhängigkeiten im App-Paket
- [x] GitHub-Release mit ZIP

---

## Offen

Die Reihenfolge ist ein Vorschlag, Termine sind nicht festgelegt.

### 1. Installation vereinfachen
- [ ] Mit Developer ID signieren und notarisieren, damit macOS den ersten Start
      nicht mehr blockiert (braucht einen kostenpflichtigen Apple-Developer-Account)
- [ ] Intel-Version bauen und auf einem Intel-Mac testen
- [ ] DMG statt ZIP anbieten (optional)

### 2. Bedienung
- [ ] Finder-Schnellaktion, um Ordner direkt aus dem Finder zu verarbeiten (optional)
- [ ] Chinesische, hindi, spanische und französische Texte von Muttersprachlern
      prüfen lassen (bisher maschinell übersetzt)

### 3. Qualität
- [ ] Typprüfung, Clippy und Tests automatisch auf GitHub ausführen
- [ ] `docs/platforms.md` auf den aktuellen Versionsstand bringen (nennt noch 1.4.0)

### 4. Weitere Plattformen
Der Rust-Kern und die Oberfläche sind vorbereitet, die Anbindung an den jeweiligen
Dateimanager fehlt. Details: [Plattformplan](docs/platforms.md).

- [ ] Linux: entscheiden, ob Vorschaubilder oder feste Datei-Icons entstehen sollen,
      danach umsetzen
- [ ] Windows: Explorer-Integration planen und umsetzen

---

## Bekannte Grenzen

- FFmpeg muss separat installiert werden. Vor einer Bündelung müssten die Lizenzen
  neu geprüft werden.
- Icons liegen in den macOS-Metadaten und können beim Kopieren oder auf manchen
  Netzlaufwerken verloren gehen.
