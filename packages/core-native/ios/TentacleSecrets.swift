import Foundation
import Security

/// Les SECRETS de l'app — le jeton, la réserve du compte pendant un profil, les identifiants gardés —
/// lus et écrits EXACTEMENT où expo-secure-store les range (service `app:no-auth`, compte = la clé) :
/// une version antérieure de l'app les relit, rien ne se déplace. Le jumeau de `TentacleSecrets.kt`.
///
/// Écran verrouillé, le moteur a besoin du jeton (transferts, Octave) : il est lisible après le
/// PREMIER déverrouillage. Le nom et le mot de passe, non : aucun travail d'arrière-plan n'en a
/// besoin, ils restent sous clé tant que le téléphone est verrouillé.
///
/// ⚠️ Rien ici ne se journalise, et un échec ne dit ni la valeur ni la clé.
enum TentacleSecrets {
  struct Failure: Error {}

  static let keys: Set<String> = ["tentacle_token", "tentacle_account_session", "tentacle_credentials"]

  private static let lock = NSLock()
  /// Ce qui a été lu ou écrit depuis le lancement : le JavaScript lit de façon synchrone.
  private static var known: [String: String?] = [:]

  /// La valeur, relue du trousseau une fois ; `nil` si elle n'existe pas. Téléphone verrouillé : échec,
  /// et la prochaine demande réessaie.
  static func get(_ key: String) throws -> String? {
    if let value = lock.withLock({ known[key] }) { return value }
    let value = try read(key, service: service) ?? read(key, service: legacyService)
    lock.withLock { known.updateValue(value, forKey: key) }
    // L'étiquette d'un élément posé par une version d'avant : la valeur ne bouge pas.
    if value != nil { relabel(key) }
    return value
  }

  /// Ce que la mémoire en sait, sans toucher au trousseau.
  static func peek(_ key: String) -> String? {
    lock.withLock { known[key] ?? nil }
  }

  /// Écrit, ou efface (`nil`).
  static func set(_ key: String, _ value: String?) throws {
    if let value {
      try store(key, value)
    } else {
      for service in [service, legacyService] {
        let status = SecItemDelete(query(key, service) as CFDictionary)
        guard status == errSecSuccess || status == errSecItemNotFound else { throw Failure() }
      }
    }
    lock.withLock { known.updateValue(value, forKey: key) }
  }

  // MARK: le trousseau, au format d'expo-secure-store 15

  private static let service = "app:no-auth"
  /// Celui des versions d'expo-secure-store d'avant la 12.
  private static let legacyService = "app"

  private static func accessible(_ key: String) -> CFString {
    key == "tentacle_credentials" ? kSecAttrAccessibleWhenUnlocked : kSecAttrAccessibleAfterFirstUnlock
  }

  private static func query(_ key: String, _ service: String) -> [String: Any] {
    let name = Data(key.utf8)
    return [
      kSecClass as String: kSecClassGenericPassword,
      kSecAttrService as String: service,
      kSecAttrGeneric as String: name,
      kSecAttrAccount as String: name,
    ]
  }

  private static func read(_ key: String, service: String) throws -> String? {
    var query = query(key, service)
    query[kSecReturnData as String] = true
    query[kSecMatchLimit as String] = kSecMatchLimitOne
    var found: CFTypeRef?
    let status = SecItemCopyMatching(query as CFDictionary, &found)
    if status == errSecItemNotFound { return nil }
    guard status == errSecSuccess, let data = found as? Data else { throw Failure() }
    return String(data: data, encoding: .utf8)
  }

  private static func store(_ key: String, _ value: String) throws {
    let changes: [String: Any] = [
      kSecValueData as String: Data(value.utf8),
      kSecAttrAccessible as String: accessible(key),
    ]
    var status = SecItemUpdate(query(key, service) as CFDictionary, changes as CFDictionary)
    if status == errSecItemNotFound {
      status = SecItemAdd(query(key, service).merging(changes) { $1 } as CFDictionary, nil)
    }
    guard status == errSecSuccess else { throw Failure() }
  }

  private static func relabel(_ key: String) {
    let label = [kSecAttrAccessible as String: accessible(key)]
    _ = SecItemUpdate(query(key, service) as CFDictionary, label as CFDictionary)
  }
}
