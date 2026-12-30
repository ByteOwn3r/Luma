<p align="center">
  <img src="../assets/AppIcon.png" width="96" height="96" alt="Luma">
</p>

<h1 align="center">Luma</h1>

<p align="center"><a href="../README.md">English</a> · <a href="es.md">Español</a> · <a href="ca.md">Català</a> · <a href="eu.md">Euskara</a> · <a href="gl.md">Galego</a> · <a href="fr.md">Français</a> · <a href="de.md">Deutsch</a> · <a href="it.md">Italiano</a> · <a href="pt.md">Português</a> · <a href="nl.md">Nederlands</a> · <a href="pl.md">Polski</a> · <a href="sv.md">Svenska</a> · <strong>Türkçe</strong> · <a href="ru.md">Русский</a> · <a href="uk.md">Українська</a></p>

Luma, Markdown notları yazmak ve düzenlemek için bir masaüstü uygulamasıdır. Notlar düz metin dosyalarıdır ve Git ile eşitlenebilir.

## İndir

Windows ve macOS için resmi sürümler [Releases](../../../releases) sayfasındadır. En son sürümü açın ve **Assets** altında sisteminize uygun dosyayı indirin. Gerekirse arşivden çıkarıp uygulamayı açın.

## Özellikler

- Notları klasörlerde düzenleyin ve sürükleyin.
- Notları `[[not adı]]` ile bağlayın.
- Bir notta veya tüm koleksiyonda arayın.
- Görevleri, temaları ve özel simgeleri kullanın.
- Otomatik kaydedin ve isterseniz Git ile eşitleyin.
- 15 dil arasından seçin.

## Kaynak koddan derleme

### 1. Gereksinimleri kurun

[Rust’ı rustup ile](https://rustup.rs/) (1.89 veya üzeri) ve [Git’i](https://git-scm.com/downloads) kurun. macOS’ta `xcode-select --install` çalıştırın. Windows’ta C++ masaüstü araçlarıyla Visual Studio Build Tools kurun.

### 2. Kaynak kodu indirin

Depo adresini **Code** bölümünden kopyalayıp aşağıdaki yer tutucuyu değiştirin.

```bash
git clone REPOSITORY_URL luma
cd luma
```

### 3. Araçları kontrol edin

```bash
rustc --version
cargo --version
git --version
```

### 4. Derleyin

```bash
cargo build --release --locked
```

İlk derleme bağımlılıkları indirir ve birkaç dakika sürebilir.

### 5. Uygulamayı açın

Windows’ta `target/release/notes.exe` dosyasını açın. macOS’ta `target/release/Notas.app` oluşturmak için betiği çalıştırın. Eski adlar şimdilik korunur.

```bash
./scripts/macos-app.sh
```

## Veri konumları

| Sistem | Yol |
| --- | --- |
| macOS | `~/Library/Application Support/NotesApp/` |
| Windows | `%APPDATA%\NotesApp\` |
| Linux | `~/.local/share/notes-app/` |

## Geliştirme

Luma Rust ve egui kullanır.

```bash
cargo test --locked
cargo run --profile fast
```
