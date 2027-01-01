import Foundation
import Security

nonisolated protocol SessionStore: Sendable {
  func load() throws -> Session?
  func save(_ session: Session) throws
  func delete() throws
}

nonisolated struct KeychainError: LocalizedError {
  let status: OSStatus

  var errorDescription: String? {
    let reason = SecCopyErrorMessageString(status, nil) as String? ?? "Error \(status)"
    return "Could not use the keychain. \(reason)"
  }
}

nonisolated struct KeychainSessionStore: SessionStore {
  let accessGroup: String

  private var query: [CFString: Any] {
    [
      kSecClass: kSecClassGenericPassword,
      kSecAttrService: "com.recipeyak.session",
      kSecAttrAccount: "session",
      kSecAttrAccessGroup: accessGroup,
      kSecUseDataProtectionKeychain: true,
    ]
  }

  func load() throws -> Session? {
    var item: CFTypeRef?
    let status = SecItemCopyMatching(
      query.merging([kSecReturnData: true]) { $1 } as CFDictionary, &item)
    if status == errSecItemNotFound {
      return nil
    }
    guard status == errSecSuccess, let data = item as? Data else {
      throw KeychainError(status: status)
    }
    return try? JSONDecoder().decode(Session.self, from: data)
  }

  func save(_ session: Session) throws {
    let values: [CFString: Any] = [
      kSecValueData: try JSONEncoder().encode(session),
      kSecAttrAccessible: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
    ]
    var status = SecItemUpdate(query as CFDictionary, values as CFDictionary)
    if status == errSecItemNotFound {
      status = SecItemAdd(query.merging(values) { $1 } as CFDictionary, nil)
    }
    guard status == errSecSuccess else {
      throw KeychainError(status: status)
    }
  }

  func delete() throws {
    let status = SecItemDelete(query as CFDictionary)
    guard status == errSecSuccess || status == errSecItemNotFound else {
      throw KeychainError(status: status)
    }
  }
}
