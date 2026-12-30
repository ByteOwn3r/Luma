<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <a href="es.md">Español</a> · <strong>Català</strong> · <a href="eu.md">Euskara</a> · <a href="gl.md">Galego</a> · <a href="fr.md">Français</a> · <a href="de.md">Deutsch</a> · <a href="it.md">Italiano</a> · <a href="pt.md">Português</a> · <a href="nl.md">Nederlands</a> · <a href="pl.md">Polski</a> · <a href="sv.md">Svenska</a> · <a href="tr.md">Türkçe</a> · <a href="ru.md">Русский</a> · <a href="uk.md">Українська</a></p>

Luma és una aplicació d'escriptori per escriure i organitzar notes Markdown. Les notes són fitxers de text que pots editar arreu i sincronitzar amb Git si vols.

## Baixa

Les versions oficials per a Windows i macOS són a [Releases](../../../releases). Obre la versió més recent i baixa el fitxer del teu sistema a **Assets**. Descomprimeix-lo si cal i obre l'aplicació.

## Funcions

- Organitza notes en carpetes i arrossega-les.
- Enllaça notes amb `[[nom de la nota]]`.
- Cerca en una nota o en tota la col·lecció.
- Fes servir tasques, temes i icones personalitzades.
- Desa automàticament i sincronitza amb Git si vols.
- Tria entre 15 idiomes.

## Compila des de zero

### 1. Instal·la els requisits

Instal·la [Rust amb rustup](https://rustup.rs/) (1.89 o posterior) i [Git](https://git-scm.com/downloads). A macOS executa `xcode-select --install`. A Windows instal·la Visual Studio Build Tools amb les eines d'escriptori C++.

### 2. Baixa el codi

Copia la URL del repositori des de **Code** i substitueix el marcador següent.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Comprova les eines

```bash
rustc --version
cargo --version
git --version
```

### 4. Compila

```bash
cargo build --release --locked
```

La primera compilació baixa dependències i pot trigar uns minuts.

### 5. Obre l’aplicació

A Windows obre `target/release/notes.exe`. A macOS executa l'script per crear `target/release/Notas.app`. Els noms antics es mantenen de moment.

```bash
./scripts/macos-app.sh
```

## Ubicació de les dades

| Sistema | Ruta |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Desenvolupament

Luma utilitza Rust i egui.

```bash
cargo test --locked
cargo run --profile fast
```
