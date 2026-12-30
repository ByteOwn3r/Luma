<p align="center">
  <img src="assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><strong>English</strong> · <a href="translations/es.md">Español</a> · <a href="translations/ca.md">Català</a> · <a href="translations/eu.md">Euskara</a> · <a href="translations/gl.md">Galego</a> · <a href="translations/fr.md">Français</a> · <a href="translations/de.md">Deutsch</a> · <a href="translations/it.md">Italiano</a> · <a href="translations/pt.md">Português</a> · <a href="translations/nl.md">Nederlands</a> · <a href="translations/pl.md">Polski</a> · <a href="translations/sv.md">Svenska</a> · <a href="translations/tr.md">Türkçe</a> · <a href="translations/ru.md">Русский</a> · <a href="translations/uk.md">Українська</a></p>

Luma is a desktop app for writing and organizing Markdown notes. Your notes are plain text files that you can edit anywhere and optionally sync with Git.

## Download

Official Windows and macOS builds are available on [Releases](../../releases). Open the latest release and download the file for your system under **Assets**. Extract it if needed. Open the executable on Windows or the app on macOS.

## Features

- Organize notes in folders and drag them around.
- Link notes with `[[note name]]`.
- Search one note or the whole collection.
- Use tasks, themes and custom icons.
- Autosave and optionally sync with Git.
- Choose from 15 interface languages.

## Build from scratch

### 1. Install prerequisites

Install [Rust with rustup](https://rustup.rs/) (1.89 or newer) and [Git](https://git-scm.com/downloads). On macOS, run `xcode-select --install`. On Windows, install Visual Studio Build Tools with the C++ desktop workload.

### 2. Download the source

Copy the repository URL from **Code**, then replace the placeholder below.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Check your tools

```bash
rustc --version
cargo --version
git --version
```

### 4. Compile

```bash
cargo build --release --locked
```

The first build downloads dependencies and may take several minutes.

### 5. Open the app

On Windows, open `target/release/notes.exe`. On macOS, run the script below to create `target/release/Notas.app`. The package and executable retain their old names for now.

```bash
./scripts/macos-app.sh
```

## Data locations

| System | Path |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Development

Luma uses Rust and egui.

```bash
cargo test --locked
cargo run --profile fast
```
