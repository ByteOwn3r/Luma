<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <a href="es.md">Español</a> · <a href="ca.md">Català</a> · <a href="eu.md">Euskara</a> · <a href="gl.md">Galego</a> · <strong>Français</strong> · <a href="de.md">Deutsch</a> · <a href="it.md">Italiano</a> · <a href="pt.md">Português</a> · <a href="nl.md">Nederlands</a> · <a href="pl.md">Polski</a> · <a href="sv.md">Svenska</a> · <a href="tr.md">Türkçe</a> · <a href="ru.md">Русский</a> · <a href="uk.md">Українська</a></p>

Luma est une application de bureau pour écrire et organiser des notes Markdown. Les notes sont des fichiers texte que vous pouvez modifier partout et synchroniser avec Git.

## Télécharger

Les versions officielles pour Windows et macOS sont dans [Releases](../../../releases). Ouvrez la dernière version et téléchargez le fichier de votre système dans **Assets**. Décompressez-le si nécessaire et ouvrez l’application.

## Fonctions

- Organisez les notes en dossiers et déplacez-les par glisser-déposer.
- Reliez les notes avec `[[nom de la note]]`.
- Recherchez dans une note ou toute la collection.
- Utilisez des tâches, thèmes et icônes personnalisées.
- Enregistrez automatiquement et synchronisez avec Git si vous le souhaitez.
- Choisissez parmi 15 langues.

## Compiler depuis zéro

### 1. Installer les prérequis

Installez [Rust avec rustup](https://rustup.rs/) (1.89 ou ultérieur) et [Git](https://git-scm.com/downloads). Sur macOS, lancez `xcode-select --install`. Sur Windows, installez Visual Studio Build Tools avec les outils de bureau C++.

### 2. Télécharger le code

Copiez l’URL du dépôt depuis **Code** et remplacez le texte ci-dessous.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Vérifier les outils

```bash
rustc --version
cargo --version
git --version
```

### 4. Compiler

```bash
cargo build --release --locked
```

La première compilation télécharge les dépendances et peut prendre plusieurs minutes.

### 5. Ouvrir l’application

Sur Windows, ouvrez `target/release/notes.exe`. Sur macOS, lancez le script pour créer `target/release/Notas.app`. Les anciens noms sont conservés pour le moment.

```bash
./scripts/macos-app.sh
```

## Emplacement des données

| Système | Chemin |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Développement

Luma utilise Rust et egui.

```bash
cargo test --locked
cargo run --profile fast
```
