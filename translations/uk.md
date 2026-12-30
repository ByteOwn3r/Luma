<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <a href="es.md">Español</a> · <a href="ca.md">Català</a> · <a href="eu.md">Euskara</a> · <a href="gl.md">Galego</a> · <a href="fr.md">Français</a> · <a href="de.md">Deutsch</a> · <a href="it.md">Italiano</a> · <a href="pt.md">Português</a> · <a href="nl.md">Nederlands</a> · <a href="pl.md">Polski</a> · <a href="sv.md">Svenska</a> · <a href="tr.md">Türkçe</a> · <a href="ru.md">Русский</a> · <strong>Українська</strong></p>

Luma — настільна програма для написання й упорядкування нотаток Markdown. Нотатки є текстовими файлами, які можна синхронізувати через Git.

## Завантажити

Офіційні версії для Windows і macOS доступні в [Releases](../../../releases). Відкрийте останню версію та завантажте файл для своєї системи в **Assets**. За потреби розпакуйте його й відкрийте програму.

## Можливості

- Упорядковуйте нотатки в теках і перетягуйте їх.
- Зв’язуйте нотатки через `[[назва нотатки]]`.
- Шукайте в нотатці або всій колекції.
- Використовуйте завдання, теми й власні піктограми.
- Зберігайте автоматично й за бажанням синхронізуйте через Git.
- Вибирайте з 15 мов.

## Збірка з нуля

### 1. Установити вимоги

Установіть [Rust через rustup](https://rustup.rs/) (1.89 або новіший) і [Git](https://git-scm.com/downloads). На macOS виконайте `xcode-select --install`. На Windows установіть Visual Studio Build Tools з інструментами C++ для робочого столу.

### 2. Завантажити код

Скопіюйте URL репозиторію з **Code** і замініть текст нижче.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Перевірка інструментів

```bash
rustc --version
cargo --version
git --version
```

### 4. Зібрати

```bash
cargo build --release --locked
```

Перша збірка завантажує залежності й може тривати кілька хвилин.

### 5. Відкрити програму

На Windows відкрийте `target/release/notes.exe`. На macOS запустіть скрипт для створення `target/release/Notas.app`. Старі назви поки зберігаються.

```bash
./scripts/macos-app.sh
```

## Розташування даних

| Система | Шлях |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Розробка

Luma використовує Rust і egui.

```bash
cargo test --locked
cargo run --profile fast
```
