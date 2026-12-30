<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <a href="es.md">Español</a> · <a href="ca.md">Català</a> · <strong>Euskara</strong> · <a href="gl.md">Galego</a> · <a href="fr.md">Français</a> · <a href="de.md">Deutsch</a> · <a href="it.md">Italiano</a> · <a href="pt.md">Português</a> · <a href="nl.md">Nederlands</a> · <a href="pl.md">Polski</a> · <a href="sv.md">Svenska</a> · <a href="tr.md">Türkçe</a> · <a href="ru.md">Русский</a> · <a href="uk.md">Українська</a></p>

Luma Markdown oharrak idazteko eta antolatzeko mahaigaineko aplikazioa da. Oharrak testu fitxategiak dira eta Git bidez sinkroniza daitezke.

## Deskargatu

Windows eta macOS sistemetarako bertsio ofizialak [Releases](../../../releases) atalean daude. Ireki azken bertsioa eta deskargatu zure sistemaren fitxategia **Assets** atalean. Deskonprimitu behar izanez gero eta ireki aplikazioa.

## Ezaugarriak

- Antolatu oharrak karpetetan eta arrastatu.
- Lotu oharrak `[[oharraren izena]]` erabiliz.
- Bilatu ohar batean edo bilduma osoan.
- Erabili zereginak, gaiak eta ikono pertsonalizatuak.
- Gorde automatikoki eta sinkronizatu Git bidez nahi izanez gero.
- Aukeratu 15 hizkuntzaren artean.

## Konpilatu hutsetik

### 1. Instalatu beharrezkoak

Instalatu [Rust rustup bidez](https://rustup.rs/) (1.89 edo berriagoa) eta [Git](https://git-scm.com/downloads). macOSen exekutatu `xcode-select --install`. Windowsen instalatu Visual Studio Build Tools C++ mahaigaineko tresnekin.

### 2. Deskargatu kodea

Kopiatu biltegiaren URLa **Code** ataletik eta ordeztu beheko tokia.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Egiaztatu tresnak

```bash
rustc --version
cargo --version
git --version
```

### 4. Konpilatu

```bash
cargo build --release --locked
```

Lehen konpilazioak mendekotasunak deskargatzen ditu eta minutu batzuk har ditzake.

### 5. Ireki aplikazioa

Windowsen ireki `target/release/notes.exe`. macOSen exekutatu script-a `target/release/Notas.app` sortzeko. Izen zaharrak mantentzen dira oraingoz.

```bash
./scripts/macos-app.sh
```

## Datuen kokapena

| Sistema | Bidea |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Garapena

Lumak Rust eta egui erabiltzen ditu.

```bash
cargo test --locked
cargo run --profile fast
```
