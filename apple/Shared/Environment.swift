import Foundation

nonisolated extension APIClient {
  static let live = APIClient(baseURL: URL(string: infoValue("RecipeYakURL"))!)
}

nonisolated extension SessionStore where Self == KeychainSessionStore {
  static var keychain: Self {
    KeychainSessionStore(accessGroup: infoValue("RecipeYakKeychainGroup"))
  }
}

private nonisolated func infoValue(_ key: String) -> String {
  guard let value = Bundle.main.object(forInfoDictionaryKey: key) as? String else {
    preconditionFailure("\(key) is missing from Info.plist")
  }
  return value
}
