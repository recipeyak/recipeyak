import Foundation
import Synchronization
import Testing

struct SaveRecipeModelTests {
  private let page = PageCapture(url: "https://example.com/pie", html: "<p>Pie</p>")
  private let session = Session(
    key: "abc", email: "a@example.com", team: Team(id: 3, name: "Home"))

  @Test
  func `saves a page`() async {
    let server = FakeServer { _, _ in FakeResponse(body: #"{"id": 7, "name": "Pie"}"#) }
    let model = SaveRecipeModel(client: server.client, store: FakeSessionStore(session))
    await model.save { page }
    #expect(model.state == .saved(Recipe(id: 7, name: "Pie")))
  }

  @Test
  func `saves a page once when clicked twice`() async {
    let requests = Mutex(0)
    let server = FakeServer { _, _ in
      requests.withLock { $0 += 1 }
      Thread.sleep(forTimeInterval: 0.2)
      return FakeResponse(body: #"{"id": 7, "name": "Pie"}"#)
    }
    let model = SaveRecipeModel(client: server.client, store: FakeSessionStore(session))
    async let first: Void = model.save { page }
    async let second: Void = model.save { page }
    _ = await (first, second)
    #expect(model.state == .saved(Recipe(id: 7, name: "Pie")))
    #expect(requests.withLock { $0 } == 1)
  }

  @Test
  func `asks to open the app without a session or team`() async {
    let server = FakeServer { _, _ in
      Issue.record("unexpected request")
      return FakeResponse(body: "")
    }
    let noTeam = Session(key: "abc", email: "a@example.com", team: nil)
    for session in [nil, noTeam] {
      let model = SaveRecipeModel(client: server.client, store: FakeSessionStore(session))
      await model.save { page }
      guard case .needsApp = model.state else {
        Issue.record("unexpected state \(model.state)")
        continue
      }
    }
  }

  @Test
  func `says when the page has no recipe`() async {
    let server = FakeServer { _, _ in
      FakeResponse(
        status: 400, body: #"{"error": {"code": "invalid_url", "message": "Invalid url."}}"#)
    }
    let model = SaveRecipeModel(client: server.client, store: FakeSessionStore(session))
    await model.save { page }
    #expect(model.state == .failed(message: "No recipe found on this page."))
  }

  @Test
  func `says when the page cannot be read`() async {
    let server = FakeServer { _, _ in FakeResponse(body: "") }
    let model = SaveRecipeModel(client: server.client, store: FakeSessionStore(session))
    await model.save { throw SaveError.pageUnavailable }
    #expect(
      model.state == .failed(message: "Could not read this page. Reload it and try again."))
  }
}
