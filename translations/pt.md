<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <a href="es.md">Español</a> · <a href="ca.md">Català</a> · <a href="eu.md">Euskara</a> · <a href="gl.md">Galego</a> · <a href="fr.md">Français</a> · <a href="de.md">Deutsch</a> · <a href="it.md">Italiano</a> · <strong>Português</strong> · <a href="nl.md">Nederlands</a> · <a href="pl.md">Polski</a> · <a href="sv.md">Svenska</a> · <a href="tr.md">Türkçe</a> · <a href="ru.md">Русский</a> · <a href="uk.md">Українська</a></p>

Luma é uma aplicação de ambiente de trabalho para escrever e organizar notas Markdown. As notas são ficheiros de texto que pode sincronizar com Git.

## Descarregar

As versões oficiais para Windows e macOS estão em [Releases](../../../releases). Abra a versão mais recente e descarregue o ficheiro do seu sistema em **Assets**. Extraia-o se necessário e abra a aplicação.

## Funcionalidades

- Organize notas em pastas e arraste-as.
- Ligue notas com `[[nome da nota]]`.
- Pesquise numa nota ou em toda a coleção.
- Use tarefas, temas e ícones personalizados.
- Guarde automaticamente e sincronize com Git se quiser.
- Escolha entre 15 idiomas.

## Compilar do zero

### 1. Instalar os requisitos

Instale [Rust com rustup](https://rustup.rs/) (1.89 ou posterior) e [Git](https://git-scm.com/downloads). No macOS execute `xcode-select --install`. No Windows instale Visual Studio Build Tools com as ferramentas C++ para desktop.

### 2. Descarregar o código

Copie o URL do repositório em **Code** e substitua o marcador abaixo.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Verificar ferramentas

```bash
rustc --version
cargo --version
git --version
```

### 4. Compilar

```bash
cargo build --release --locked
```

A primeira compilação descarrega dependências e pode demorar vários minutos.

### 5. Abrir a aplicação

No Windows abra `target/release/notes.exe`. No macOS execute o script para criar `target/release/Notas.app`. Os nomes antigos mantêm-se por agora.

```bash
./scripts/macos-app.sh
```

## Localização dos dados

| Sistema | Caminho |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Desenvolvimento

Luma usa Rust e egui.

```bash
cargo test --locked
cargo run --profile fast
```
