<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <strong>Español</strong> · <a href="ca.md">Català</a> · <a href="eu.md">Euskara</a> · <a href="gl.md">Galego</a> · <a href="fr.md">Français</a> · <a href="de.md">Deutsch</a> · <a href="it.md">Italiano</a> · <a href="pt.md">Português</a> · <a href="nl.md">Nederlands</a> · <a href="pl.md">Polski</a> · <a href="sv.md">Svenska</a> · <a href="tr.md">Türkçe</a> · <a href="ru.md">Русский</a> · <a href="uk.md">Українська</a></p>

Luma es una aplicación de escritorio para escribir y organizar notas Markdown. Las notas son archivos de texto que puedes editar en cualquier lugar y sincronizar con Git si lo deseas.

## Descargar

Las versiones oficiales para Windows y macOS están en [Releases](../../../releases). Abre la versión más reciente y descarga el archivo de tu sistema en **Assets**. Descomprímelo si hace falta. Abre el ejecutable en Windows o la aplicación en macOS.

## Funciones

- Organiza notas en carpetas y arrástralas.
- Enlaza notas con `[[nombre de la nota]]`.
- Busca en una nota o en toda la colección.
- Usa tareas, temas e iconos personalizados.
- Guarda automáticamente y sincroniza con Git si quieres.
- Elige entre 15 idiomas.

## Compilar desde cero

### 1. Instala los requisitos

Instala [Rust con rustup](https://rustup.rs/) (1.89 o posterior) y [Git](https://git-scm.com/downloads). En macOS ejecuta `xcode-select --install`. En Windows instala Visual Studio Build Tools con las herramientas de escritorio C++.

### 2. Descarga el código

Copia la URL del repositorio desde **Code** y sustituye el marcador de abajo.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Comprueba las herramientas

```bash
rustc --version
cargo --version
git --version
```

### 4. Compila

```bash
cargo build --release --locked
```

La primera compilación descarga dependencias y puede tardar varios minutos.

### 5. Abre la aplicación

En Windows abre `target/release/notes.exe`. En macOS ejecuta el script para crear `target/release/Notas.app`. El paquete y el ejecutable conservan sus nombres anteriores por ahora.

```bash
./scripts/macos-app.sh
```

## Ubicación de datos

| Sistema | Ruta |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Desarrollo

Luma utiliza Rust y egui.

```bash
cargo test --locked
cargo run --profile fast
```
