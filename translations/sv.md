<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <a href="es.md">Español</a> · <a href="ca.md">Català</a> · <a href="eu.md">Euskara</a> · <a href="gl.md">Galego</a> · <a href="fr.md">Français</a> · <a href="de.md">Deutsch</a> · <a href="it.md">Italiano</a> · <a href="pt.md">Português</a> · <a href="nl.md">Nederlands</a> · <a href="pl.md">Polski</a> · <strong>Svenska</strong> · <a href="tr.md">Türkçe</a> · <a href="ru.md">Русский</a> · <a href="uk.md">Українська</a></p>

Luma är en skrivbordsapp för att skriva och organisera Markdown-anteckningar. Anteckningarna är textfiler som du kan synkronisera med Git.

## Ladda ner

Officiella versioner för Windows och macOS finns på [Releases](../../../releases). Öppna den senaste versionen och ladda ner filen för ditt system under **Assets**. Packa upp den vid behov och öppna appen.

## Funktioner

- Ordna anteckningar i mappar och dra dem.
- Länka anteckningar med `[[anteckningens namn]]`.
- Sök i en anteckning eller hela samlingen.
- Använd uppgifter, teman och egna ikoner.
- Spara automatiskt och synkronisera med Git om du vill.
- Välj bland 15 språk.

## Bygg från grunden

### 1. Installera kraven

Installera [Rust med rustup](https://rustup.rs/) (1.89 eller senare) och [Git](https://git-scm.com/downloads). Kör `xcode-select --install` på macOS. På Windows installerar du Visual Studio Build Tools med C++-verktygen för skrivbordet.

### 2. Hämta koden

Kopiera projektets URL från **Code** och ersätt platshållaren nedan.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Kontrollera verktygen

```bash
rustc --version
cargo --version
git --version
```

### 4. Bygg

```bash
cargo build --release --locked
```

Det första bygget hämtar beroenden och kan ta flera minuter.

### 5. Öppna appen

Öppna `target/release/notes.exe` på Windows. Kör skriptet på macOS för att skapa `target/release/Notas.app`. De gamla namnen finns kvar tills vidare.

```bash
./scripts/macos-app.sh
```

## Datalagring

| System | Sökväg |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Utveckling

Luma använder Rust och egui.

```bash
cargo test --locked
cargo run --profile fast
```
