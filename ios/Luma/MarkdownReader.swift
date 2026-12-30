import SwiftUI
import WebKit

/// Renders the same block Markdown syntax used by the desktop reader.
struct MarkdownReader: UIViewRepresentable {
    let source: String
    let title: String
    let theme: LumaTheme
    let baseURL: URL
    let fontSize: CGFloat
    var openLink: (URL) -> Void

    static func toggledTask(in source: String, at offset: Int) -> String? {
        var bytes = Array(source.utf8)
        guard offset >= 0, offset + 2 < bytes.count,
              bytes[offset] == 91, bytes[offset + 2] == 93,
              [UInt8(32), 120, 88].contains(bytes[offset + 1]) else { return nil }
        bytes[offset + 1] = bytes[offset + 1] == 32 ? 120 : 32
        return String(decoding: bytes, as: UTF8.self)
    }

    private static let fontFaces: String = {
        let fonts = [("Inter-Regular", "400", "normal"),
                     ("Inter-Bold", "700", "normal"),
                     ("Inter-Italic", "400", "italic")]
        return fonts.compactMap { name, weight, style in
            guard let url = Bundle.main.url(forResource: name, withExtension: "ttf"),
                  let data = try? Data(contentsOf: url) else { return nil }
            return "@font-face { font-family: LumaInter; font-weight: \(weight); font-style: \(style); src: url(data:font/ttf;base64,\(data.base64EncodedString())) format('truetype'); }"
        }.joined(separator: "\n")
    }()

    private var document: String {
        let body: String
        if let result = luma_markdown_html(source) {
            defer { luma_markdown_free(result) }
            body = String(cString: result)
        } else {
            body = "<p>Unable to render this note.</p>"
        }
        let escapedTitle = title
            .replacingOccurrences(of: "&", with: "&amp;")
            .replacingOccurrences(of: "<", with: "&lt;")
            .replacingOccurrences(of: ">", with: "&gt;")
        let c = theme.cssColor
        return """
        <!doctype html>
        <html><head><meta name="viewport" content="width=device-width, initial-scale=1">
        <style>
        \(Self.fontFaces)
        :root { color-scheme: \(theme.dark ? "dark" : "light"); }
        * { box-sizing: border-box; }
        html, body { margin: 0; background: \(c(1)); color: \(c(7)); }
        body {
            padding: 20px 20px 40px;
            font: \(fontSize)px/1.65 LumaInter, -apple-system, BlinkMacSystemFont, sans-serif;
            overflow-wrap: anywhere;
            -webkit-text-size-adjust: none;
        }
        h1,h2,h3,h4,h5,h6 { line-height: 1.25; margin: 1.2em 0 .45em; font-weight: 700; }
        h1 { font-size: 1.8em; color: \(c(18)); }
        h2 { font-size: 1.55em; color: \(c(14)); }
        h3 { font-size: 1.35em; color: \(c(13)); }
        h4 { font-size: 1.2em; color: \(c(17)); }
        h5 { font-size: 1.1em; color: \(c(15)); }
        h6 { font-size: 1em; color: \(c(16)); }
        body > :first-child { margin-top: 0; }
        .note-title { font-size: 2.06em; line-height: 1.25; font-weight: 700; color: \(c(6)); margin: 0 0 .55em; }
        p { margin: .65em 0; }
        ul,ol { padding-left: 1.7em; margin: .6em 0; }
        li { margin: .18em 0; }
        li > p { margin: .3em 0; }
        li:has(> .task-toggle), li:has(> p > .task-toggle) { list-style: none; }
        .task-toggle { display: inline-flex; vertical-align: middle; line-height: 0; margin-right: .4em; text-decoration: none; }
        .task-box { position: relative; display: block; flex: none; width: 1.15em; height: 1.15em; border: 1.5px solid \(c(10)); border-radius: .24em; line-height: 1; }
        .task-toggle[aria-checked="true"] .task-box { background: \(c(13)); border-color: \(c(13)); }
        .task-toggle[aria-checked="true"] .task-box::after { content: "✓"; position: absolute; inset: 0; display: grid; place-items: center; color: \(c(1)); font-size: .85em; font-weight: 700; line-height: 1; }
        blockquote { margin: .9em 0; padding: .15em 1em; border-left: 3px solid \(c(14)); color: \(c(9)); }
        a { color: \(c(15)); text-decoration: underline; text-underline-offset: 2px; }
        a[href^="luma-note:"] { color: \(c(17)); }
        strong { color: \(c(6)); }
        del { color: \(c(11)); }
        code { color: \(c(17)); }
        pre code { color: \(c(8)); }
        code, pre { font-family: ui-monospace, Menlo, monospace; font-size: .88em; }
        code { background: \(c(2)); padding: .12em .3em; border-radius: 4px; }
        pre { background: \(c(2)); padding: 12px; border-radius: 8px; overflow-x: auto; overflow-wrap: normal; }
        pre code { padding: 0; background: transparent; font-size: 1em; white-space: pre; }
        table { display: block; overflow-x: auto; border-collapse: collapse; margin: 1em 0; }
        th,td { border: 1px solid \(c(4)); padding: .4em .65em; text-align: left; }
        th { background: \(c(2)); }
        hr { border: 0; border-top: 1px solid \(c(4)); margin: 1.4em 0; }
        img { max-width: 100%; height: auto; border-radius: 6px; }
        </style></head><body><header class="note-title">\(escapedTitle)</header>\(body)</body></html>
        """
    }

    func makeCoordinator() -> Coordinator { Coordinator(openLink: openLink) }

    func makeUIView(context: Context) -> WKWebView {
        let configuration = WKWebViewConfiguration()
        configuration.defaultWebpagePreferences.allowsContentJavaScript = false
        let view = WKWebView(frame: .zero, configuration: configuration)
        view.navigationDelegate = context.coordinator
        view.isOpaque = false
        return view
    }

    func updateUIView(_ view: WKWebView, context: Context) {
        let coordinator = context.coordinator
        coordinator.openLink = openLink
        let html = document
        let appearance = "\(theme.id)|\(fontSize)|\(baseURL.absoluteString)|\(title)"
        if let offset = coordinator.pendingTaskOffset,
           let previous = coordinator.lastSource,
           coordinator.lastAppearance == appearance,
           Self.toggledTask(in: previous, at: offset) == source {
            coordinator.pendingTaskOffset = nil
            coordinator.lastSource = source
            coordinator.lastDocument = html
            let checked = Array(source.utf8)[offset + 1] != 32
            let scrollOffset = view.scrollView.contentOffset
            Task { @MainActor [weak view, weak coordinator] in
                guard let view, let coordinator else { return }
                let result = try? await view.callAsyncJavaScript("""
                    const task = document.querySelector('a[href="luma-task:' + offset + '"]');
                    if (!task) return false;
                    task.setAttribute('aria-checked', checked ? 'true' : 'false');
                    return true;
                    """, arguments: ["offset": offset, "checked": checked], in: nil,
                    contentWorld: .defaultClient)
                guard coordinator.lastDocument == html else { return }
                if result as? Bool == true { return }
                coordinator.restoreOffset = scrollOffset
                view.loadHTMLString(html, baseURL: baseURL)
            }
            return
        }
        coordinator.pendingTaskOffset = nil
        coordinator.lastSource = source
        coordinator.lastAppearance = appearance
        guard coordinator.lastDocument != html else { return }
        coordinator.lastDocument = html
        view.loadHTMLString(html, baseURL: baseURL)
    }

    final class Coordinator: NSObject, WKNavigationDelegate {
        var lastDocument: String?
        var lastSource: String?
        var lastAppearance: String?
        var pendingTaskOffset: Int?
        var restoreOffset: CGPoint?
        var openLink: (URL) -> Void
        init(openLink: @escaping (URL) -> Void) { self.openLink = openLink }

        func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
                     decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
            if action.navigationType == .linkActivated, let url = action.request.url {
                decisionHandler(.cancel)
                if url.scheme == "luma-task" {
                    pendingTaskOffset = Int(url.absoluteString.dropFirst("luma-task:".count))
                }
                openLink(url)
            } else {
                decisionHandler(.allow)
            }
        }

        func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
            if let offset = restoreOffset {
                webView.scrollView.setContentOffset(offset, animated: false)
                restoreOffset = nil
            }
        }
    }
}
