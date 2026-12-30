<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <a href="es.md">Español</a> · <a href="ca.md">Català</a> · <a href="eu.md">Euskara</a> · <a href="gl.md">Galego</a> · <a href="fr.md">Français</a> · <a href="de.md">Deutsch</a> · <a href="it.md">Italiano</a> · <a href="pt.md">Português</a> · <strong>Nederlands</strong> · <a href="pl.md">Polski</a> · <a href="sv.md">Svenska</a> · <a href="tr.md">Türkçe</a> · <a href="ru.md">Русский</a> · <a href="uk.md">Українська</a></p>

Luma is een desktopapp om Markdown-notities te schrijven en te ordenen. De notities zijn tekstbestanden die je overal kunt bewerken en met Git kunt synchroniseren.

## Downloaden

De officiële versies voor Windows en macOS staan op [Releases](../../../releases). Open de nieuwste versie en download het bestand voor je systeem onder **Assets**. Pak het zo nodig uit en open de app.

## Functies

- Orden notities in mappen en sleep ze rond.
- Verbind notities met `[[naam van notitie]]`.
- Zoek in één notitie of de hele verzameling.
- Gebruik taken, thema’s en eigen pictogrammen.
- Sla automatisch op en synchroniseer desgewenst met Git.
- Kies uit 15 talen.

## Zelf compileren

### 1. Vereisten installeren

Installeer [Rust met rustup](https://rustup.rs/) (1.89 of nieuwer) en [Git](https://git-scm.com/downloads). Voer op macOS `xcode-select --install` uit. Installeer op Windows Visual Studio Build Tools met de C++-desktoptools.

### 2. Broncode downloaden

Kopieer de repository-URL via **Code** en vervang de tijdelijke tekst hieronder.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Controleer de tools

```bash
rustc --version
cargo --version
git --version
```

### 4. Compileren

```bash
cargo build --release --locked
```

De eerste build downloadt afhankelijkheden en kan enkele minuten duren.

### 5. App openen

Open op Windows `target/release/notes.exe`. Voer op macOS het script uit om `target/release/Notas.app` te maken. De oude namen blijven voorlopig bestaan.

```bash
./scripts/macos-app.sh
```

## Datalocaties

| Systeem | Pad |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Ontwikkeling

Luma gebruikt Rust en egui.

```bash
cargo test --locked
cargo run --profile fast
```
