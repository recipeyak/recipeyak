import Foundation
import Testing
import WebKit

struct CaptureTests {
  private func capture(_ html: String) async throws -> (
    page: PageCapture, before: String, after: String
  ) {
    let webView = WKWebView()
    webView.loadHTMLString(html, baseURL: URL(string: "https://example.com/pie"))
    while webView.isLoading {
      try await Task.sleep(for: .milliseconds(10))
    }
    let script = try String(
      contentsOf: #require(
        Bundle(for: FakeProtocol.self).url(forResource: "capture", withExtension: "js")),
      encoding: .utf8)
    let result = try await webView.callAsyncJavaScript(
      """
      \(script)
      const before = document.documentElement.outerHTML
      const page = capturePage()
      return { ...page, before, after: document.documentElement.outerHTML }
      """, contentWorld: .defaultClient)
    let values = try #require(result as? [String: Any])
    return (
      try #require(PageCapture(values)), try #require(values["before"] as? String),
      try #require(values["after"] as? String)
    )
  }

  @Test
  func `keeps what the backend reads and drops the rest`() async throws {
    let recipe = #"{"@type": "Recipe", "name": "Pie"}"#
    let kept = [
      #"<meta property="og:image" content="/pie.jpg">"#,
      #"<link rel="canonical" href="https://example.com/pie">"#,
      #"<script type="application/ld+json">\#(recipe)</script>"#,
      #"<script id="__NEXT_DATA__" type="application/json">{"tips": ["Chill"]}</script>"#,
      #"<h4 class="wprm-recipe-group-name">Crust</h4>"#,
      #"<li class="wprm-recipe-ingredient">2 cups flour</li>"#,
      #"<time itemprop="totalTime" datetime="PT5M">5 minutes</time>"#,
    ]
    let dropped = [
      "<style>.secret-style {}</style>",
      #"<link rel="stylesheet" href="secret-sheet.css">"#,
      #"<script>window.secretScript = 1</script>"#,
      #"<svg><path d="secret-path"></path></svg>"#,
      #"<input name="email" value="secret-input">"#,
      "<textarea>secret-text</textarea>",
      "<select><option>secret-option</option></select>",
      #"<p style="color: secret-color">Serves 4</p>"#,
    ]
    let result = try await capture(
      "<!DOCTYPE html><html><head></head><body>\((kept + dropped).joined())</body></html>")
    #expect(result.page.url == "https://example.com/pie")
    #expect(result.page.html.hasPrefix("<!DOCTYPE html><html>"))
    for html in kept {
      #expect(result.page.html.contains(html))
    }
    #expect(!result.page.html.contains("secret"))
    #expect(result.page.html.contains("<p>Serves 4</p>"))
    #expect(result.before == result.after)
  }

  @Test
  func `does not run the page's custom elements`() async throws {
    let result = try await capture(
      """
      <html><body><x-counter></x-counter><script>
      customElements.define("x-counter", class extends HTMLElement {
        constructor() {
          super()
          document.body.dataset.count = Number(document.body.dataset.count ?? 0) + 1
        }
      })
      </script></body></html>
      """)
    #expect(result.before == result.after)
    #expect(result.after.contains(#"data-count="1""#))
  }
}
