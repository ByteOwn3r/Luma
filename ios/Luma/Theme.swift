import SwiftUI

struct LumaTheme: Identifiable {
    let index: Int
    var id: String { String(cString: luma_theme_id(index)) }
    var name: String { String(cString: luma_theme_name(index)) }
    var dark: Bool { luma_theme_dark(index) }

    func color(_ slot: Int) -> Color {
        let rgb = luma_theme_color(index, slot)
        return Self.colorFromRGB(rgb)
    }

    private static func colorFromRGB(_ rgb: UInt32) -> Color {
        return Color(red: Double((rgb >> 16) & 255) / 255,
                     green: Double((rgb >> 8) & 255) / 255,
                     blue: Double(rgb & 255) / 255)
    }

    private func actionColor(slot: Int, anchor: UInt32) -> Color {
        let themed = luma_theme_color(index, slot)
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
        String(format: "#%06X", luma_theme_color(index, slot))
    }

    var background: Color { color(1) }
    var surface: Color { color(2) }
    var text: Color { color(7) }
    var secondary: Color { color(10) }
    var accent: Color { color(15) }
}

@MainActor
final class ThemeStore: ObservableObject {
    static let all = (0..<Int(luma_theme_count())).map { LumaTheme(index: $0) }
    @Published var selectedID: String {
        didSet { UserDefaults.standard.set(selectedID, forKey: "selectedTheme") }
    }

    init() {
        selectedID = UserDefaults.standard.string(forKey: "selectedTheme") ?? "gruvbox-dark"
    }

    var current: LumaTheme {
        Self.all.first { $0.id == selectedID } ?? Self.all[0]
    }
}

struct ThemePickerView: View {
    @EnvironmentObject private var themes: ThemeStore
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            List(ThemeStore.all) { theme in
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
            }
            .scrollContentBackground(.hidden)
            .background(themes.current.background)
            .navigationTitle("Themes")
            .toolbar { Button("Done") { dismiss() } }
        }
        .lumaAppearance(themes.current)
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
