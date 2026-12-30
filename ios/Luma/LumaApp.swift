import SwiftUI

@main
struct LumaApp: App {
    @StateObject private var vault = NoteStore()
    @StateObject private var themes = ThemeStore()

    var body: some Scene {
        WindowGroup {
            NoteListView()
                .environmentObject(vault)
                .environmentObject(themes)
                .lumaAppearance(themes.current)
                .alert("Luma", isPresented: Binding(
                    get: { vault.error != nil },
                    set: { if !$0 { vault.error = nil } }
                )) {
                    Button("OK", role: .cancel) { vault.error = nil }
                } message: {
                    Text(vault.error ?? "")
                }
        }
    }
}

struct Note: Identifiable, Hashable {
    let url: URL
    var id: URL { url }
    var title: String { url.deletingPathExtension().lastPathComponent }
}

@MainActor
final class NoteStore: ObservableObject {
    @Published private(set) var notes: [Note] = []
    @Published var error: String?
    @Published private(set) var syncing = false
    @Published var syncMessage: String?
    @Published var remoteURL: String {
        didSet { UserDefaults.standard.set(remoteURL, forKey: "gitRemoteURL") }
    }
    // Kept in memory for the current session.
    var token = ""
    let root: URL

    init() {
        remoteURL = UserDefaults.standard.string(forKey: "gitRemoteURL") ?? ""
        root = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("Luma", isDirectory: true)
        do {
            try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
            reload()
        } catch {
            self.error = error.localizedDescription
        }
    }

    func sync() async {
        guard !syncing, !remoteURL.isEmpty else { return }
        syncing = true
        defer { syncing = false }
        let path = root.path
        let url = remoteURL.trimmingCharacters(in: .whitespacesAndNewlines)
        let credential = token
        let failure = await Task.detached {
            let result = luma_git_sync(path, url, credential)
            guard let result else { return nil as String? }
            defer { luma_git_error_free(result) }
            return String(cString: result)
        }.value
        if let failure {
            syncMessage = failure
        } else {
            syncMessage = "Sync complete."
            reload()
        }
    }

    func reload() {
        guard let enumerator = FileManager.default.enumerator(
            at: root, includingPropertiesForKeys: [.isRegularFileKey],
            options: [.skipsHiddenFiles]
        ) else { return }
        let files = enumerator.compactMap { $0 as? URL }
        notes = files.filter { $0.pathExtension.lowercased() == "md" }
            .map { Note(url: $0) }
            .sorted { $0.title.localizedStandardCompare($1.title) == .orderedAscending }
    }

    func resolveLink(_ target: String) -> Note? {
        let name = target.components(separatedBy: "#").first?
            .components(separatedBy: "|").first?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        let normalized = name.hasSuffix(".md") ? String(name.dropLast(3)) : name
        return notes.first { note in
            let relative = note.url.path.replacingOccurrences(of: root.path + "/", with: "")
            let path = (relative as NSString).deletingPathExtension
            return path.caseInsensitiveCompare(normalized) == .orderedSame ||
                note.title.caseInsensitiveCompare(normalized) == .orderedSame
        }
    }

    func create() -> Note? {
        var url = root.appendingPathComponent("Untitled.md")
        var index = 1
        while FileManager.default.fileExists(atPath: url.path) {
            url = root.appendingPathComponent("Untitled \(index).md")
            index += 1
        }
        do {
            try Data().write(to: url, options: .atomic)
            reload()
            return Note(url: url)
        } catch {
            self.error = error.localizedDescription
            return nil
        }
    }

    func read(_ note: Note) -> String {
        do { return try String(contentsOf: note.url, encoding: .utf8) }
        catch { self.error = error.localizedDescription; return "" }
    }

    func save(_ text: String, note: Note) {
        do { try Data(text.utf8).write(to: note.url, options: .atomic) }
        catch { self.error = error.localizedDescription }
    }

    func rename(_ note: Note, to name: String) {
        let title = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !title.isEmpty, title != ".", title != "..",
              title.rangeOfCharacter(from: CharacterSet(charactersIn: "/:\\").union(.controlCharacters)) == nil
        else { error = "Enter a valid note name."; return }
        let url = note.url.deletingLastPathComponent().appendingPathComponent(title).appendingPathExtension("md")
        if url == note.url { return }
        do {
            try FileManager.default.moveItem(at: note.url, to: url)
            reload()
        } catch { self.error = error.localizedDescription }
    }

    func delete(_ note: Note) {
        do {
            try FileManager.default.removeItem(at: note.url)
            reload()
        } catch { self.error = error.localizedDescription }
    }
}

struct NoteListView: View {
    @EnvironmentObject private var vault: NoteStore
    @EnvironmentObject private var themes: ThemeStore
    @State private var showSettings = false
    @State private var query = ""
    @State private var path: [Note] = []
    @State private var renaming: Note?
    @State private var deleting: Note?
    @State private var newName = ""
    @Environment(\.scenePhase) private var scenePhase

    private var results: [Note] {
        guard !query.isEmpty else { return vault.notes }
        return vault.notes.compactMap { note -> (Note, Int32)? in
            let score = luma_search_score(query, note.title)
            return score < 0 ? nil : (note, score)
        }.sorted { $0.1 > $1.1 }.map { $0.0 }
    }

    private func createNote() {
        guard let note = vault.create() else { return }
        query = ""
        path.append(note)
    }

    var body: some View {
        NavigationStack(path: $path) {
            List(results) { note in
                NavigationLink(value: note) {
                    Label(note.title, systemImage: "doc.text")
                }
                .listRowBackground(themes.current.surface)
                .foregroundStyle(themes.current.text)
                .swipeActions(edge: .trailing, allowsFullSwipe: false) {
                    Button(role: .destructive) {
                        deleting = note
                    } label: { Label("Delete", systemImage: "trash") }
                    .tint(themes.current.deleteColor)
                    Button {
                        newName = note.title
                        renaming = note
                    } label: { Label("Rename", systemImage: "pencil") }
                    .tint(themes.current.renameColor)
                }
                .contextMenu {
                    Button("Rename") {
                        newName = note.title
                        renaming = note
                    }
                    Button("Delete", role: .destructive) { deleting = note }
                }
            }
            .scrollContentBackground(.hidden)
            .background(themes.current.background)
            .disabled(vault.syncing)
            .overlay {
                if vault.syncing { ProgressView("Synchronizing…").padding().background(.regularMaterial).clipShape(RoundedRectangle(cornerRadius: 12)) }
            }
            .navigationTitle("Luma")
            .searchable(text: $query, prompt: "Search notes")
            .toolbar {
                ToolbarItem(placement: .topBarLeading) {
                    Button { showSettings = true } label: {
                        Label("Settings", systemImage: "gearshape")
                    }.disabled(vault.syncing)
                }
                ToolbarItem(placement: .topBarTrailing) {
                    Button(action: createNote) {
                        Label("New note", systemImage: "square.and.pencil")
                    }
                }
            }
            .navigationDestination(for: Note.self) { note in
                NoteEditor(note: note)
            }
            .overlay {
                if vault.notes.isEmpty {
                    ContentUnavailableView("No notes yet", systemImage: "doc.text",
                                           description: Text("Create a note to get started."))
                }
            }
            .sheet(isPresented: $showSettings) {
                LumaSettingsView()
                    .environmentObject(vault)
                    .environmentObject(themes)
            }
            .onChange(of: path) { _, value in
                if value.isEmpty && !showSettings {
                    Task { await vault.sync() }
                }
            }
            .onChange(of: scenePhase) { _, phase in
                if phase == .active && path.isEmpty && !showSettings {
                    Task { await vault.sync() }
                }
            }
            .task {
                if path.isEmpty { await vault.sync() }
            }
            .alert("Rename note", isPresented: Binding(
                get: { renaming != nil },
                set: { if !$0 { renaming = nil } }
            )) {
                TextField("Name", text: $newName)
                Button("Cancel", role: .cancel) { renaming = nil }
                Button("Save") {
                    if let note = renaming { vault.rename(note, to: newName) }
                    renaming = nil
                }
            }
            .alert("Delete note?", isPresented: Binding(
                get: { deleting != nil },
                set: { if !$0 { deleting = nil } }
            )) {
                Button("Cancel", role: .cancel) { deleting = nil }
                Button("Delete", role: .destructive) {
                    if let note = deleting { vault.delete(note) }
                    deleting = nil
                }
            } message: {
                Text("Delete \(deleting?.title ?? "this note")? This removes the file from your vault.")
            }
        }
    }
}

struct NoteEditor: View {
    @EnvironmentObject private var vault: NoteStore
    @EnvironmentObject private var themes: ThemeStore
    let note: Note
    @State private var text = ""
    @State private var loaded = false
    @State private var preview = false
    @State private var linkedNote: Note?
    @Environment(\.openURL) private var openURL
    @ScaledMetric(relativeTo: .body) private var readerFontSize = 17.0

    var body: some View {
        Group {
            if preview {
                MarkdownReader(source: text, theme: themes.current,
                               baseURL: note.url.deletingLastPathComponent(),
                               fontSize: readerFontSize) { url in
                    if url.scheme == "luma-note" {
                        let target = String(url.absoluteString.dropFirst("luma-note:".count))
                            .removingPercentEncoding ?? ""
                        if let found = vault.resolveLink(target) { linkedNote = found }
                        else { vault.error = "Note not found: \(target)" }
                    } else if url.isFileURL {
                        let target = url.deletingPathExtension().lastPathComponent
                        if let found = vault.resolveLink(target) { linkedNote = found }
                    } else if ["https", "http", "mailto"].contains(url.scheme?.lowercased() ?? "") {
                        openURL(url)
                    }
                }
            } else {
                TextEditor(text: $text)
                    .scrollContentBackground(.hidden)
                    .foregroundStyle(themes.current.text)
                    .font(.system(.body, design: .monospaced))
                    .padding(.horizontal, 12)
            }
        }
        .background(themes.current.background)
        .navigationDestination(item: $linkedNote) { NoteEditor(note: $0) }
        .navigationTitle(note.title)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            Button {
                preview.toggle()
            } label: {
                Label(preview ? "Edit" : "Reader", systemImage: preview ? "pencil" : "book")
            }
        }
        .onAppear {
            if !loaded {
                text = vault.read(note)
                loaded = true
            }
        }
        .onChange(of: text) { _, value in
            if loaded { vault.save(value, note: note) }
        }
    }
}


struct LumaSettingsView: View {
    @EnvironmentObject private var vault: NoteStore
    @EnvironmentObject private var themes: ThemeStore
    @Environment(\.dismiss) private var dismiss
    @State private var destination: Destination?

    private enum Destination: String, Identifiable {
        case themes, git
        var id: String { rawValue }
    }

    var body: some View {
        NavigationStack {
            List {
                Section("Appearance") {
                    Button { destination = .themes } label: {
                        LabeledContent {
                            Text(themes.current.name).foregroundStyle(themes.current.secondary)
                        } label: {
                            Label("Themes", systemImage: "paintpalette")
                        }
                    }
                }
                Section("Synchronization") {
                    Button { destination = .git } label: {
                        Label("Git settings", systemImage: "point.topleft.down.to.point.bottomright.curvepath")
                    }
                    Button {
                        Task { await vault.sync() }
                    } label: {
                        Label("Sync now", systemImage: "arrow.triangle.2.circlepath")
                    }
                    .disabled(vault.syncing || vault.remoteURL.isEmpty)
                    if vault.syncing { ProgressView("Synchronizing…") }
                    if let message = vault.syncMessage {
                        Text(message).font(.footnote).foregroundStyle(themes.current.secondary)
                    }
                }
            }
            .scrollContentBackground(.hidden)
            .background(themes.current.background)
            .navigationTitle("Settings")
            .toolbar { Button("Done") { dismiss() } }
            .sheet(item: $destination) { item in
                switch item {
                case .themes:
                    ThemePickerView().environmentObject(themes)
                case .git:
                    GitSettingsView().environmentObject(vault).environmentObject(themes)
                }
            }
        }
        .lumaAppearance(themes.current)
    }
}

struct GitSettingsView: View {
    @EnvironmentObject private var vault: NoteStore
    @EnvironmentObject private var themes: ThemeStore
    @Environment(\.dismiss) private var dismiss
    @State private var url = ""
    @State private var token = ""

    var body: some View {
        NavigationStack {
            Form {
                Section("Repository") {
                    TextField("https://github.com/user/repo.git", text: $url)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                    SecureField("GitHub token (optional for public repos)", text: $token)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                }
                Section {
                    Button("Save and sync") {
                        vault.remoteURL = url.trimmingCharacters(in: .whitespacesAndNewlines)
                        vault.token = token
                        Task {
                            await vault.sync()
                            if vault.syncMessage == "Sync complete." { dismiss() }
                        }
                    }.disabled(vault.syncing || !url.hasPrefix("https://"))
                    if vault.syncing { ProgressView("Synchronizing…") }
                    if let message = vault.syncMessage { Text(message).font(.footnote) }
                } footer: {
                    Text("Connect an existing repository before creating local notes. The token is kept in memory until the app closes.")
                }
            }
            .scrollContentBackground(.hidden)
            .background(themes.current.background)
            .lumaAppearance(themes.current)
            .navigationTitle("Git sync")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { Button("Done") { dismiss() }.disabled(vault.syncing) }
            .onAppear { url = vault.remoteURL; token = vault.token }
        }
        .interactiveDismissDisabled(vault.syncing)
    }
}
