import Foundation
import Observation

@Observable
final class AppModel {
  private(set) var session: Session?
  private(set) var teams: [Team] = []
  private(set) var isSigningIn = false
  var errorMessage: String?

  let client: APIClient
  private let store: any SessionStore

  init(client: APIClient = .live, store: any SessionStore = .keychain) {
    self.client = client
    self.store = store
    attempt { session = try store.load() }
  }

  func logIn(email: String, password: String) async {
    errorMessage = nil
    isSigningIn = true
    defer { isSigningIn = false }
    do {
      let session = try await client.logIn(email: email, password: password)
      try store.save(session)
      self.session = session
    } catch {
      errorMessage = error.localizedDescription
    }
  }

  func refreshTeams() async {
    guard let key = session?.key else {
      return
    }
    do {
      let teams = try await client.teams(sessionKey: key)
      guard session?.key == key else {
        return
      }
      self.teams = teams
      errorMessage = nil
      let team = teams.first { $0.id == session?.team?.id } ?? teams.first
      if team != session?.team {
        select(team)
      }
    } catch APIError.notSignedIn {
      forgetSession()
    } catch is CancellationError {
    } catch {
      errorMessage = error.localizedDescription
    }
  }

  func select(_ team: Team?) {
    guard var session else {
      return
    }
    session.team = team
    attempt {
      try store.save(session)
      self.session = session
    }
  }

  func logOut() async {
    guard let key = session?.key else {
      return
    }
    forgetSession()
    try? await client.logOut(sessionKey: key)
  }

  private func forgetSession() {
    attempt {
      try store.delete()
      session = nil
      teams = []
    }
  }

  private func attempt(_ action: () throws -> Void) {
    do {
      try action()
    } catch {
      errorMessage = error.localizedDescription
    }
  }
}
