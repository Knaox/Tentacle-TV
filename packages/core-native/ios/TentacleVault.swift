import Foundation
import Security

/// Le COFFRE de la plateforme, offert au moteur comme service de l'hôte (`vaultGet`, `vaultSet`,
/// `vaultRemove`) : un élément du trousseau (Keychain) par clé, d'un service propre au moteur,
/// lisible après le premier déverrouillage et jamais recopié vers un autre appareil.
///
/// Le jumeau Android est `com.tentacletv.core.TentacleVault`. ⚠️ Les valeurs sont des JETONS :
/// rien ici ne les journalise, et un échec ne dit ni la valeur ni la clé.
public enum TentacleVault {
  /// Le trousseau a refusé : sans détail, il pourrait en dire trop.
  public struct Failure: Error {}

  private static let service = "tv.tentacle.core.vault"

  /// La valeur d'une clé ; `nil` si elle n'existe pas.
  public static func get(_ key: String) throws -> String? {
    var query = query(for: key)
    query[kSecReturnData as String] = true
    query[kSecMatchLimit as String] = kSecMatchLimitOne
    var found: CFTypeRef?
    let status = SecItemCopyMatching(query as CFDictionary, &found)
    if status == errSecItemNotFound { return nil }
    guard status == errSecSuccess, let data = found as? Data, let value = String(data: data, encoding: .utf8) else {
      throw Failure()
    }
    return value
  }

  public static func set(_ key: String, _ value: String) throws {
    let changes: [String: Any] = [
      kSecValueData as String: Data(value.utf8),
      kSecAttrAccessible as String: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
    ]
    var status = SecItemUpdate(query(for: key) as CFDictionary, changes as CFDictionary)
    if status == errSecItemNotFound {
      status = SecItemAdd(query(for: key).merging(changes) { $1 } as CFDictionary, nil)
    }
    guard status == errSecSuccess else { throw Failure() }
  }

  public static func remove(_ key: String) throws {
    let status = SecItemDelete(query(for: key) as CFDictionary)
    guard status == errSecSuccess || status == errSecItemNotFound else { throw Failure() }
  }

  /// Tout le coffre du moteur, d'un coup : les jetons d'une installation d'avant.
  public static func clear() throws {
    let all: [String: Any] = [kSecClass as String: kSecClassGenericPassword, kSecAttrService as String: service]
    let status = SecItemDelete(all as CFDictionary)
    guard status == errSecSuccess || status == errSecItemNotFound else { throw Failure() }
  }

  private static func query(for key: String) -> [String: Any] {
    [
      kSecClass as String: kSecClassGenericPassword,
      kSecAttrService as String: service,
      kSecAttrAccount as String: key,
    ]
  }
}
