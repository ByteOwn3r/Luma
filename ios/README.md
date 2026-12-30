# Luma for iOS

The iOS client uses SwiftUI for navigation and editing, and Rust for fuzzy search and Git synchronization through libgit2.

## Build locally

1. Install Xcode and open it once to finish setup.
2. Install Rust 1.89 or newer with rustup.
3. Add the target for a physical iPhone:

   ```bash
   rustup target add aarch64-apple-ios
   ```

   For an Apple silicon simulator, add `aarch64-apple-ios-sim`. For an Intel simulator, add `x86_64-apple-ios`.

4. Open `ios/Luma.xcodeproj` in Xcode.
5. Connect your iPhone, select it as the run destination, and choose your development team under **Signing & Capabilities**. Press Run. Xcode builds the Rust library automatically.

For a command-line simulator build on Apple silicon

```bash
xcodebuild -project ios/Luma.xcodeproj -scheme Luma \
  -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath target/xcode-derived CODE_SIGNING_ALLOWED=NO ARCHS=arm64 build
```

## Connect notes

1. Use a Git repository containing your Markdown notes and at least one commit. Use the same repository on desktop.
2. Before creating notes in the iPhone app, open **Git sync** and enter its HTTPS URL.
3. For a private GitHub repository, enter a token with access to that repository. The token stays in memory for the current app session and must be entered again after restarting.
4. Tap **Save and sync**. The first sync clones the repository. Later syncs commit local changes, fetch remote changes, merge when possible, and push.

The app syncs when returning to the note list and when the app becomes active with the list visible. Open Git sync to retry or see the last result. Notes live in the app's Documents/Luma folder, accessible through Files.

## Limitations

If both devices change the same lines, sync stops and keeps the local commit. The app does not yet provide a conflict editor. Preserve the affected notes through Files before resolving them on desktop. A populated local folder without a Git repository cannot be connected directly. Nested notes are listed, but folder navigation and internal links are still in development.
