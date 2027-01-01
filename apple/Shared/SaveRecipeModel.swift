import Foundation
import Observation

nonisolated enum SaveError: LocalizedError, Equatable {
  case pageUnavailable
  case noRecipe
  case noTeam

  var errorDescription: String? {
    switch self {
    case .pageUnavailable: "Could not read this page. Reload it and try again."
    case .noRecipe: "No recipe found on this page."
    case .noTeam: "Choose a team in the RecipeYak app first."
    }
  }
}

@Observable
final class SaveRecipeModel {
  enum State: Equatable {
    case saving
    case saved(Recipe)
    case needsApp(message: String)
    case failed(message: String)
  }

  private(set) var state = State.saving
  let client: APIClient
  private let store: any SessionStore
  private var attempt = 0
  private var saves: [String: Task<Recipe, any Error>] = [:]

  init(client: APIClient = .live, store: any SessionStore = .keychain) {
    self.client = client
    self.store = store
  }

  func save(_ capture: () async throws -> PageCapture) async {
    attempt += 1
    let current = attempt
    state = .saving
    let result: State
    do {
      result = .saved(try await save(capture()))
    } catch {
      result = Self.state(for: error)
    }
    if current == attempt {
      state = result
    }
  }

  private func save(_ page: PageCapture) async throws -> Recipe {
    if let save = saves[page.url] {
      return try await save.value
    }
    guard let session = try store.load() else {
      throw APIError.notSignedIn
    }
    guard let team = session.team else {
      throw SaveError.noTeam
    }
    let save = Task { [client] in
      try await client.saveRecipe(from: page, teamID: team.id, sessionKey: session.key)
    }
    saves[page.url] = save
    defer { saves[page.url] = nil }
    return try await save.value
  }

  private static func state(for error: any Error) -> State {
    switch error {
    case APIError.rejected(code: "invalid_url", _):
      .failed(message: SaveError.noRecipe.localizedDescription)
    case APIError.rejected(code: "unknown_team", _):
      .needsApp(message: SaveError.noTeam.localizedDescription)
    case APIError.notSignedIn, SaveError.noTeam:
      .needsApp(message: error.localizedDescription)
    default:
      .failed(message: error.localizedDescription)
    }
  }
}
