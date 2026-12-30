<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <a href="es.md">Español</a> · <a href="ca.md">Català</a> · <a href="eu.md">Euskara</a> · <strong>Galego</strong> · <a href="fr.md">Français</a> · <a href="de.md">Deutsch</a> · <a href="it.md">Italiano</a> · <a href="pt.md">Português</a> · <a href="nl.md">Nederlands</a> · <a href="pl.md">Polski</a> · <a href="sv.md">Svenska</a> · <a href="tr.md">Türkçe</a> · <a href="ru.md">Русский</a> · <a href="uk.md">Українська</a></p>

Luma é unha aplicación de escritorio para escribir e organizar notas Markdown. As notas son ficheiros de texto que podes sincronizar con Git.

## Descargar

As versións oficiais para Windows e macOS están en [Releases](../../../releases). Abre a versión máis recente e descarga o ficheiro do teu sistema en **Assets**. Descomprímeo se cómpre e abre a aplicación.

## Funcións

- Organiza notas en cartafoles e arrástraas.
- Enlaza notas con `[[nome da nota]]`.
- Busca nunha nota ou en toda a colección.
- Usa tarefas, temas e iconas personalizadas.
- Garda automaticamente e sincroniza con Git se queres.
- Escolle entre 15 idiomas.

## Compilar desde cero

### 1. Instala os requisitos

Instala [Rust con rustup](https://rustup.rs/) (1.89 ou posterior) e [Git](https://git-scm.com/downloads). En macOS executa `xcode-select --install`. En Windows instala Visual Studio Build Tools coas ferramentas de escritorio C++.

### 2. Descarga o código

Copia a URL do repositorio desde **Code** e substitúe o marcador seguinte.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Comproba as ferramentas

```bash
rustc --version
cargo --version
git --version
```

### 4. Compila

```bash
cargo build --release --locked
```

A primeira compilación descarga dependencias e pode tardar varios minutos.

### 5. Abre a aplicación

En Windows abre `target/release/notes.exe`. En macOS executa o script para crear `target/release/Notas.app`. Os nomes anteriores mantéñense polo de agora.

```bash
./scripts/macos-app.sh
```

## Localización dos datos

| Sistema | Ruta |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Desenvolvemento

Luma usa Rust e egui.

```bash
cargo test --locked
cargo run --profile fast
```
