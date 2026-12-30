<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <a href="es.md">Español</a> · <a href="ca.md">Català</a> · <a href="eu.md">Euskara</a> · <a href="gl.md">Galego</a> · <a href="fr.md">Français</a> · <a href="de.md">Deutsch</a> · <a href="it.md">Italiano</a> · <a href="pt.md">Português</a> · <a href="nl.md">Nederlands</a> · <strong>Polski</strong> · <a href="sv.md">Svenska</a> · <a href="tr.md">Türkçe</a> · <a href="ru.md">Русский</a> · <a href="uk.md">Українська</a></p>

Luma to aplikacja komputerowa do pisania i organizowania notatek Markdown. Notatki są plikami tekstowymi i można je synchronizować przez Git.

## Pobierz

Oficjalne wersje dla Windows i macOS są w [Releases](../../../releases). Otwórz najnowszą wersję i pobierz plik dla swojego systemu z **Assets**. W razie potrzeby rozpakuj go i otwórz aplikację.

## Funkcje

- Porządkuj notatki w folderach i przeciągaj je.
- Łącz notatki przez `[[nazwa notatki]]`.
- Szukaj w jednej notatce lub całej kolekcji.
- Korzystaj z zadań, motywów i własnych ikon.
- Zapisuj automatycznie i opcjonalnie synchronizuj przez Git.
- Wybierz jeden z 15 języków.

## Kompilacja od podstaw

### 1. Zainstaluj wymagania

Zainstaluj [Rust przez rustup](https://rustup.rs/) (1.89 lub nowszy) i [Git](https://git-scm.com/downloads). Na macOS uruchom `xcode-select --install`. Na Windows zainstaluj Visual Studio Build Tools z narzędziami C++ dla pulpitu.

### 2. Pobierz kod

Skopiuj URL repozytorium z **Code** i zastąp tekst poniżej.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Sprawdź narzędzia

```bash
rustc --version
cargo --version
git --version
```

### 4. Skompiluj

```bash
cargo build --release --locked
```

Pierwsza kompilacja pobiera zależności i może potrwać kilka minut.

### 5. Otwórz aplikację

Na Windows otwórz `target/release/notes.exe`. Na macOS uruchom skrypt, aby utworzyć `target/release/Notas.app`. Stare nazwy pozostają na razie bez zmian.

```bash
./scripts/macos-app.sh
```

## Lokalizacja danych

| System | Ścieżka |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Rozwój

Luma używa Rust i egui.

```bash
cargo test --locked
cargo run --profile fast
```
