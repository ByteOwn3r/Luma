<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <a href="es.md">Español</a> · <a href="ca.md">Català</a> · <a href="eu.md">Euskara</a> · <a href="gl.md">Galego</a> · <a href="fr.md">Français</a> · <a href="de.md">Deutsch</a> · <a href="it.md">Italiano</a> · <a href="pt.md">Português</a> · <a href="nl.md">Nederlands</a> · <a href="pl.md">Polski</a> · <a href="sv.md">Svenska</a> · <a href="tr.md">Türkçe</a> · <strong>Русский</strong> · <a href="uk.md">Українська</a></p>

Luma — настольное приложение для создания и организации заметок Markdown. Заметки хранятся в текстовых файлах и могут синхронизироваться через Git.

## Скачать

Официальные версии для Windows и macOS доступны в [Releases](../../../releases). Откройте последнюю версию и скачайте файл для своей системы в разделе **Assets**. При необходимости распакуйте его и откройте приложение.

## Возможности

- Организуйте заметки в папки и перетаскивайте их.
- Связывайте заметки через `[[название заметки]]`.
- Ищите в заметке или во всей коллекции.
- Используйте задачи, темы и свои значки.
- Сохраняйте автоматически и при желании синхронизируйте через Git.
- Выбирайте из 15 языков.

## Сборка с нуля

### 1. Установить зависимости

Установите [Rust через rustup](https://rustup.rs/) (1.89 или новее) и [Git](https://git-scm.com/downloads). На macOS выполните `xcode-select --install`. На Windows установите Visual Studio Build Tools с инструментами C++ для настольных приложений.

### 2. Скачать исходный код

Скопируйте URL репозитория из **Code** и замените текст ниже.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Проверка инструментов

```bash
rustc --version
cargo --version
git --version
```

### 4. Собрать

```bash
cargo build --release --locked
```

Первая сборка скачивает зависимости и может занять несколько минут.

### 5. Открыть приложение

На Windows откройте `target/release/notes.exe`. На macOS запустите скрипт для создания `target/release/Notas.app`. Старые названия пока сохраняются.

```bash
./scripts/macos-app.sh
```

## Расположение данных

| Система | Путь |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Разработка

Luma использует Rust и egui.

```bash
cargo test --locked
cargo run --profile fast
```
