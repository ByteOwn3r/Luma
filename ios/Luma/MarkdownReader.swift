import SwiftUI
import WebKit

/// Renders the same block Markdown syntax used by the desktop reader.
struct MarkdownReader: UIViewRepresentable {
    let source: String
    let theme: LumaTheme
    let baseURL: URL
    let fontSize: CGFloat
    var openLink: (URL) -> Void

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
        p { margin: .65em 0; }
        ul,ol { padding-left: 1.7em; margin: .6em 0; }
        li { margin: .18em 0; }
        li > p { margin: .3em 0; }
        li input { margin-right: .4em; accent-color: \(c(13)); }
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
        </style></head><body>\(body)</body></html>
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
        context.coordinator.openLink = openLink
        let html = document
        guard context.coordinator.lastDocument != html else { return }
        context.coordinator.lastDocument = html
        view.loadHTMLString(html, baseURL: baseURL)
    }

    final class Coordinator: NSObject, WKNavigationDelegate {
        var lastDocument: String?
        var openLink: (URL) -> Void
        init(openLink: @escaping (URL) -> Void) { self.openLink = openLink }

        func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
                     decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
            if action.navigationType == .linkActivated, let url = action.request.url {
                decisionHandler(.cancel)
                openLink(url)
            } else {
                decisionHandler(.allow)
            }
        }
    }
}
