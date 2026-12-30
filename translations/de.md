<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <a href="es.md">Español</a> · <a href="ca.md">Català</a> · <a href="eu.md">Euskara</a> · <a href="gl.md">Galego</a> · <a href="fr.md">Français</a> · <strong>Deutsch</strong> · <a href="it.md">Italiano</a> · <a href="pt.md">Português</a> · <a href="nl.md">Nederlands</a> · <a href="pl.md">Polski</a> · <a href="sv.md">Svenska</a> · <a href="tr.md">Türkçe</a> · <a href="ru.md">Русский</a> · <a href="uk.md">Українська</a></p>

Luma ist eine Desktop-App zum Schreiben und Organisieren von Markdown-Notizen. Die Notizen sind Textdateien und lassen sich optional mit Git synchronisieren.

## Herunterladen

Die offiziellen Versionen für Windows und macOS sind unter [Releases](../../../releases) verfügbar. Öffne die neueste Version und lade die Datei für dein System unter **Assets** herunter. Entpacke sie bei Bedarf und öffne die Anwendung.

## Funktionen

- Ordne Notizen in Ordnern und verschiebe sie per Drag-and-drop.
- Verknüpfe Notizen mit `[[Notizname]]`.
- Suche in einer Notiz oder der gesamten Sammlung.
- Nutze Aufgaben, Designs und eigene Symbole.
- Speichere automatisch und synchronisiere bei Bedarf mit Git.
- Wähle aus 15 Sprachen.

## Von Grund auf kompilieren

### 1. Voraussetzungen installieren

Installiere [Rust mit rustup](https://rustup.rs/) (ab 1.89) und [Git](https://git-scm.com/downloads). Führe auf macOS `xcode-select --install` aus. Installiere auf Windows Visual Studio Build Tools mit den C++-Desktoptools.

### 2. Quellcode herunterladen

Kopiere die Repository-URL aus **Code** und ersetze den Platzhalter unten.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Werkzeuge prüfen

```bash
rustc --version
cargo --version
git --version
```

### 4. Kompilieren

```bash
cargo build --release --locked
```

Beim ersten Build werden Abhängigkeiten heruntergeladen. Das kann einige Minuten dauern.

### 5. App öffnen

Öffne unter Windows `target/release/notes.exe`. Führe auf macOS das Skript aus, um `target/release/Notas.app` zu erstellen. Die bisherigen Namen bleiben vorerst erhalten.

```bash
./scripts/macos-app.sh
```

## Datenordner

| System | Pfad |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Entwicklung

Luma verwendet Rust und egui.

```bash
cargo test --locked
cargo run --profile fast
```
