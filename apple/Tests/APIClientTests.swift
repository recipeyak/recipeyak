import Foundation
import Testing

struct APIClientTests {
  @Test(arguments: [(Int?.some(2), 2), (nil, 1), (9, 1)])
  func `signing in picks the scheduling team, or the first one`(
    scheduleTeam: Int?, expected: Int
  ) async throws {
    let server = FakeServer { request, body in
      switch request.url?.path() {
      case "/api/v1/auth/login/":
        #expect(
          String(decoding: body, as: UTF8.self).contains(#""password":"pass""#))
        return FakeResponse(
          headers: ["Set-Cookie": "sessionid=abc; HttpOnly; Secure; Path=/; Max-Age=100"],
          body: """
            {"user": {"email": "a@example.com", "schedule_team": \
            \(scheduleTeam.map(String.init) ?? "null")}}
            """)
      default:
        #expect(request.value(forHTTPHeaderField: "Cookie") == "sessionid=abc")
        return FakeResponse(body: #"[{"id": 1, "name": "Home"}, {"id": 2, "name": "Work"}]"#)
      }
    }
    let session = try await server.client.logIn(email: "a@example.com", password: "pass")
    #expect(session.key == "abc")
    #expect(session.email == "a@example.com")
    #expect(session.team?.id == expected)
  }

  @Test
  func `saving sends the page with the session`() async throws {
    let server = FakeServer { request, body in
      #expect(request.httpMethod == "POST")
      #expect(request.url?.path() == "/api/v1/recipes/")
      #expect(request.value(forHTTPHeaderField: "Cookie") == "sessionid=abc")
      let json = try? JSONSerialization.jsonObject(with: body) as? NSDictionary
      #expect(json == ["team": 3, "from_url": "https://example.com/pie", "html": "<p>Pie</p>"])
      return FakeResponse(body: #"{"id": 7, "name": "Pie", "steps": []}"#)
    }
    let recipe = try await server.client.saveRecipe(
      from: PageCapture(url: "https://example.com/pie", html: "<p>Pie</p>"), teamID: 3,
      sessionKey: "abc")
    #expect(recipe == Recipe(id: 7, name: "Pie"))
    #expect(server.client.recipeURL(id: recipe.id).path() == "/recipes/7")
  }

  @Test(arguments: [
    (
      403, #"{"error": {"code": "not_authenticated", "message": "No."}}"#, APIError.notSignedIn
    ),
    (
      400, #"{"error": {"code": "invalid_url", "message": "Invalid url."}}"#,
      .rejected(code: "invalid_url", message: "Invalid url.")
    ),
    (413, "<html>Request Entity Too Large</html>", .pageTooLarge),
    (502, "<html>Bad Gateway</html>", .unexpectedResponse(status: 502)),
  ])
  func `reports errors`(status: Int, body: String, expected: APIError) async {
    let server = FakeServer { _, _ in FakeResponse(status: status, body: body) }
    await #expect(throws: expected) {
      try await server.client.teams(sessionKey: "abc")
    }
  }
}
