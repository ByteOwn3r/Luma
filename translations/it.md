<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <a href="es.md">Español</a> · <a href="ca.md">Català</a> · <a href="eu.md">Euskara</a> · <a href="gl.md">Galego</a> · <a href="fr.md">Français</a> · <a href="de.md">Deutsch</a> · <strong>Italiano</strong> · <a href="pt.md">Português</a> · <a href="nl.md">Nederlands</a> · <a href="pl.md">Polski</a> · <a href="sv.md">Svenska</a> · <a href="tr.md">Türkçe</a> · <a href="ru.md">Русский</a> · <a href="uk.md">Українська</a></p>

Luma è un’app desktop per scrivere e organizzare note Markdown. Le note sono file di testo che puoi modificare ovunque e sincronizzare con Git.

## Scarica

Le versioni ufficiali per Windows e macOS sono in [Releases](../../../releases). Apri l’ultima versione e scarica il file per il tuo sistema in **Assets**. Estrailo se necessario e apri l’app.

## Funzioni

- Organizza le note in cartelle e trascinale.
- Collega le note con `[[nome della nota]]`.
- Cerca in una nota o nell’intera raccolta.
- Usa attività, temi e icone personalizzate.
- Salva automaticamente e sincronizza con Git se vuoi.
- Scegli tra 15 lingue.

## Compilare da zero

### 1. Installa i requisiti

Installa [Rust con rustup](https://rustup.rs/) (1.89 o successivo) e [Git](https://git-scm.com/downloads). Su macOS esegui `xcode-select --install`. Su Windows installa Visual Studio Build Tools con gli strumenti desktop C++.

### 2. Scarica il codice

Copia l’URL del repository da **Code** e sostituisci il segnaposto qui sotto.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Verifica gli strumenti

```bash
rustc --version
cargo --version
git --version
```

### 4. Compila

```bash
cargo build --release --locked
```

La prima compilazione scarica le dipendenze e può richiedere alcuni minuti.

### 5. Apri l’app

Su Windows apri `target/release/notes.exe`. Su macOS esegui lo script per creare `target/release/Notas.app`. I nomi precedenti rimangono per ora.

```bash
./scripts/macos-app.sh
```

## Posizione dei dati

| Sistema | Percorso |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Sviluppo

Luma usa Rust ed egui.

```bash
cargo test --locked
cargo run --profile fast
```
