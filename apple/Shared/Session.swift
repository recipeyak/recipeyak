import Foundation

nonisolated struct Team: Codable, Hashable, Identifiable, Sendable {
  let id: Int
  let name: String
}

nonisolated struct Session: Codable, Equatable, Sendable {
  let key: String
  let email: String
  var team: Team?
}
