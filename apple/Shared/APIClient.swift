import Foundation

nonisolated struct Recipe: Decodable, Equatable, Identifiable, Sendable {
  let id: Int
  let name: String
}

nonisolated enum APIError: LocalizedError, Equatable {
  case notSignedIn
  case pageTooLarge
  case rejected(code: String, message: String)
  case unexpectedResponse(status: Int)

  var errorDescription: String? {
    switch self {
    case .notSignedIn: "Sign in to RecipeYak to save recipes."
    case .pageTooLarge: "This page is too large to save."
    case .rejected(_, let message): message
    case .unexpectedResponse(let status): "RecipeYak had a problem (\(status)). Try again later."
    }
  }
}

nonisolated struct APIClient: Sendable {
  let baseURL: URL
  private let urlSession: URLSession

  init(baseURL: URL, protocolClasses: [AnyClass] = []) {
    self.baseURL = baseURL
    let configuration = URLSessionConfiguration.ephemeral
    configuration.httpCookieStorage = nil
    configuration.httpShouldSetCookies = false
    configuration.protocolClasses = protocolClasses + (configuration.protocolClasses ?? [])
    urlSession = URLSession(configuration: configuration)
  }

  func logIn(email: String, password: String) async throws -> Session {
    struct Body: Encodable {
      let email: String
      let password: String
    }
    struct Response: Decodable {
      struct User: Decodable {
        let email: String
        let scheduleTeam: Int?
      }
      let user: User
    }

    let (data, response) = try await send(
      "POST", "auth/login/", body: Body(email: email, password: password))
    let user = try decode(Response.self, from: data).user
    let headers = response.allHeaderFields as? [String: String] ?? [:]
    let cookies = HTTPCookie.cookies(withResponseHeaderFields: headers, for: baseURL)
    guard let key = cookies.first(where: { $0.name == "sessionid" })?.value else {
      throw APIError.unexpectedResponse(status: response.statusCode)
    }
    let teams = try await teams(sessionKey: key)
    let team = teams.first { $0.id == user.scheduleTeam } ?? teams.first
    return Session(key: key, email: user.email, team: team)
  }

  func logOut(sessionKey: String) async throws {
    _ = try await send("POST", "auth/logout/", sessionKey: sessionKey)
  }

  func teams(sessionKey: String) async throws -> [Team] {
    let (data, _) = try await send("GET", "t/", sessionKey: sessionKey)
    return try decode([Team].self, from: data)
  }

  func saveRecipe(from page: PageCapture, teamID: Int, sessionKey: String) async throws -> Recipe {
    struct Body: Encodable {
      let team: Int
      let fromUrl: String
      let html: String
    }
    let (data, _) = try await send(
      "POST", "recipes/", sessionKey: sessionKey,
      body: Body(team: teamID, fromUrl: page.url, html: page.html))
    return try decode(Recipe.self, from: data)
  }

  func recipeURL(id: Recipe.ID) -> URL {
    baseURL.appending(path: "recipes/\(id)")
  }

  private func send(
    _ method: String, _ path: String, sessionKey: String? = nil, body: (any Encodable)? = nil
  ) async throws -> (Data, HTTPURLResponse) {
    var request = URLRequest(url: baseURL.appending(path: "api/v1/\(path)"))
    request.httpMethod = method
    if let sessionKey {
      request.setValue("sessionid=\(sessionKey)", forHTTPHeaderField: "Cookie")
    }
    if let body {
      let encoder = JSONEncoder()
      encoder.keyEncodingStrategy = .convertToSnakeCase
      request.httpBody = try encoder.encode(body)
      request.setValue("application/json", forHTTPHeaderField: "Content-Type")
    }
    let (data, response) = try await urlSession.data(for: request)
    guard let response = response as? HTTPURLResponse else {
      throw URLError(.badServerResponse)
    }
    guard response.statusCode == 200 else {
      throw error(status: response.statusCode, data: data)
    }
    return (data, response)
  }

  private func error(status: Int, data: Data) -> APIError {
    struct Response: Decodable {
      struct Error: Decodable {
        let code: String
        let message: String
      }
      let error: Error
    }
    if status == 413 {
      return .pageTooLarge
    }
    guard let error = try? decode(Response.self, from: data).error else {
      return .unexpectedResponse(status: status)
    }
    if error.code == "not_authenticated" {
      return .notSignedIn
    }
    return .rejected(code: error.code, message: error.message)
  }

  private func decode<T: Decodable>(_ type: T.Type, from data: Data) throws -> T {
    let decoder = JSONDecoder()
    decoder.keyDecodingStrategy = .convertFromSnakeCase
    return try decoder.decode(type, from: data)
  }
}
