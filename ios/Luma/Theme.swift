import SwiftUI
import UIKit

struct LumaTheme: Identifiable {
    let index: Int
    var custom: CustomTheme? = nil
    init(index: Int) { self.index = index }
    init(custom: CustomTheme) { self.index = 0; self.custom = custom }
    var id: String { custom?.id ?? String(cString: luma_theme_id(index)) }
    var name: String { custom?.name ?? String(cString: luma_theme_name(index)) }
    var dark: Bool { custom?.dark ?? luma_theme_dark(index) }

    func rgb(_ slot: Int) -> UInt32 {
        if let custom, custom.colors.indices.contains(slot) { return custom.colors[slot] }
        return luma_theme_color(index, slot)
    }

    func color(_ slot: Int) -> Color {
        let rgb = self.rgb(slot)
        return Self.colorFromRGB(rgb)
    }

    private static func colorFromRGB(_ rgb: UInt32) -> Color {
        return Color(red: Double((rgb >> 16) & 255) / 255,
                     green: Double((rgb >> 8) & 255) / 255,
                     blue: Double(rgb & 255) / 255)
    }

    private func actionColor(slot: Int, anchor: UInt32) -> Color {
        let themed = rgb(slot)
        func mix(_ shift: UInt32) -> UInt32 {
            let a = (themed >> shift) & 255
            let b = (anchor >> shift) & 255
            return (a * 7 + b * 3) / 10
        }
        return Self.colorFromRGB((mix(16) << 16) | (mix(8) << 8) | mix(0))
    }

    var renameColor: Color { actionColor(slot: 15, anchor: 0x2878D4) }
    var deleteColor: Color { actionColor(slot: 12, anchor: 0xD43B45) }

    func cssColor(_ slot: Int) -> String {
        String(format: "#%06X", rgb(slot))
    }

    var background: Color { color(1) }
    var surface: Color { color(2) }
    var text: Color { color(7) }
    var secondary: Color { color(10) }
    var accent: Color { color(15) }
}

struct CustomTheme: Codable, Identifiable {
    var id: String
    var name: String
    var dark: Bool
    var colors: [UInt32]
}

@MainActor
final class ThemeStore: ObservableObject {
    static let all = (0..<Int(luma_theme_count())).map { LumaTheme(index: $0) }
    @Published var selectedID: String {
        didSet { UserDefaults.standard.set(selectedID, forKey: "selectedTheme") }
    }
    @Published private(set) var customThemes: [CustomTheme]

    init() {
        selectedID = UserDefaults.standard.string(forKey: "selectedTheme") ?? "gruvbox-dark"
        let data = UserDefaults.standard.data(forKey: "customThemes")
        customThemes = data.flatMap { try? JSONDecoder().decode([CustomTheme].self, from: $0) } ?? []
    }

    var available: [LumaTheme] { Self.all + customThemes.map { LumaTheme(custom: $0) } }

    var current: LumaTheme {
        available.first { $0.id == selectedID } ?? Self.all[0]
    }

    func save(_ theme: CustomTheme) {
        if let index = customThemes.firstIndex(where: { $0.id == theme.id }) {
            customThemes[index] = theme
        } else {
            customThemes.append(theme)
        }
        persist()
    }

    func remove(_ theme: CustomTheme) {
        customThemes.removeAll { $0.id == theme.id }
        if selectedID == theme.id { selectedID = Self.all[0].id }
        persist()
    }

    private func persist() {
        if let data = try? JSONEncoder().encode(customThemes) {
            UserDefaults.standard.set(data, forKey: "customThemes")
        }
    }
}

struct ThemePickerView: View {
    @EnvironmentObject private var themes: ThemeStore
    @Environment(\.dismiss) private var dismiss
    @State private var draft: CustomTheme?
    @State private var deleting: CustomTheme?

    private func newTheme() {
        let current = themes.current
        draft = CustomTheme(id: UUID().uuidString, name: "My theme", dark: current.dark,
                            colors: (0..<19).map { current.rgb($0) })
    }

    var body: some View {
        NavigationStack {
            List(themes.available) { theme in
                Button {
                    themes.selectedID = theme.id
                } label: {
                    HStack(spacing: 12) {
                        HStack(spacing: 3) {
                            ForEach([1, 2, 6, 15, 16, 13], id: \.self) { slot in
                                RoundedRectangle(cornerRadius: 3)
                                    .fill(theme.color(slot))
                                    .frame(width: 14, height: 28)
                            }
                        }
                        .padding(4)
                        .background(theme.surface)
                        .clipShape(RoundedRectangle(cornerRadius: 6))
                        Text(theme.name).foregroundStyle(themes.current.text)
                        Spacer()
                        if themes.selectedID == theme.id {
                            Image(systemName: "checkmark").foregroundStyle(themes.current.accent)
                        }
                    }
                }
                .listRowBackground(themes.current.surface)
                .contextMenu {
                    if let custom = theme.custom {
                        Button("Edit") { draft = custom }
                        Button("Delete", role: .destructive) { deleting = custom }
                    }
                }
            }
            .scrollContentBackground(.hidden)
            .background(themes.current.background)
            .navigationTitle("Themes")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Done") { dismiss() } }
                ToolbarItem(placement: .primaryAction) { Button(action: newTheme) { Image(systemName: "plus") } }
            }
            .sheet(item: $draft) { theme in
                CustomThemeEditor(theme: theme).environmentObject(themes)
            }
            .alert("Delete theme?", isPresented: Binding(
                get: { deleting != nil }, set: { if !$0 { deleting = nil } }
            )) {
                Button("Cancel", role: .cancel) { deleting = nil }
                Button("Delete", role: .destructive) {
                    if let theme = deleting { themes.remove(theme) }
                    deleting = nil
                }
            }
        }
        .lumaAppearance(themes.current)
    }
}

struct CustomThemeEditor: View {
    @EnvironmentObject private var themes: ThemeStore
    @Environment(\.dismiss) private var dismiss
    @State private var draft: CustomTheme
    private let slots = [
        "Deep background", "Background", "Surface", "Border", "Muted border", "Strong border",
        "Title", "Text", "Secondary text", "Quote text", "Muted text", "Gray",
        "Red", "Green", "Yellow", "Blue", "Purple", "Aqua", "Orange"
    ]

    init(theme: CustomTheme) { _draft = State(initialValue: theme) }

    var body: some View {
        NavigationStack {
            Form {
                Section("Theme") {
                    TextField("Name", text: $draft.name)
                    Toggle("Dark appearance", isOn: $draft.dark)
                }
                Section("Colors") {
                    ForEach(slots.indices, id: \.self) { slot in
                        NavigationLink {
                            RGBColorEditor(name: slots[slot], rgb: $draft.colors[slot])
                        } label: {
                            HStack {
                                Text(slots[slot])
                                Spacer()
                                Text(String(format: "#%06X", draft.colors[slot]))
                                    .font(.caption.monospaced())
                                RoundedRectangle(cornerRadius: 5)
                                    .fill(LumaTheme(custom: draft).color(slot))
                                    .frame(width: 26, height: 22)
                            }
                        }
                    }
                }
            }
            .navigationTitle("Edit theme")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") {
                        draft.name = draft.name.trimmingCharacters(in: .whitespacesAndNewlines)
                        themes.save(draft)
                        themes.selectedID = draft.id
                        dismiss()
                    }.disabled(draft.name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                }
            }
        }
        .lumaAppearance(themes.current)
    }
}

struct RGBColorEditor: View {
    let name: String
    @Binding var rgb: UInt32

    private func channel(_ shift: UInt32) -> Binding<Int> {
        Binding(
            get: { Int((rgb >> shift) & 255) },
            set: { value in
                let component = UInt32(min(255, max(0, value)))
                rgb = (rgb & ~(UInt32(255) << shift)) | (component << shift)
            }
        )
    }

    private var pickerColor: Binding<Color> {
        Binding(
            get: {
                Color(red: Double((rgb >> 16) & 255) / 255,
                      green: Double((rgb >> 8) & 255) / 255,
                      blue: Double(rgb & 255) / 255)
            },
            set: { color in
                var r: CGFloat = 0, g: CGFloat = 0, b: CGFloat = 0, a: CGFloat = 0
                guard UIColor(color).getRed(&r, green: &g, blue: &b, alpha: &a) else { return }
                func byte(_ value: CGFloat) -> UInt32 { UInt32(min(255, max(0, Int((value * 255).rounded())))) }
                rgb = (byte(r) << 16) | (byte(g) << 8) | byte(b)
            }
        )
    }

    var body: some View {
        Form {
            Section("Color") {
                ColorPicker("Choose color", selection: pickerColor, supportsOpacity: false)
                Text(String(format: "#%06X", rgb)).font(.body.monospaced())
            }
            Section("RGB") {
                TextField("Red", value: channel(16), format: .number.grouping(.never)).keyboardType(.numberPad)
                TextField("Green", value: channel(8), format: .number.grouping(.never)).keyboardType(.numberPad)
                TextField("Blue", value: channel(0), format: .number.grouping(.never)).keyboardType(.numberPad)
            }
        }
        .navigationTitle(name)
        .navigationBarTitleDisplayMode(.inline)
    }
}

extension View {
    func lumaAppearance(_ theme: LumaTheme) -> some View {
        self
            .tint(theme.accent)
            .preferredColorScheme(theme.dark ? .dark : .light)
            .toolbarBackground(theme.surface, for: .navigationBar)
            .toolbarBackground(.visible, for: .navigationBar)
    }
}
