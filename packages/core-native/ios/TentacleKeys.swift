import Foundation

/// Les clés de l'app ne sont pas encore lisibles : « absente » ne voudrait rien dire.
struct TentacleKeysNotReady: Error {}

/// Les clés de l'app telles que le MOTEUR les lit et les écrit (`TentacleHost`), sur mobile : la copie native
/// (`TentacleStore`), et le trousseau pour les secrets (`TentacleSecrets`).
///
/// Chaque app a SON `TentacleKeys`, au même nom et aux deux mêmes fonctions : la TV range les siennes ailleurs
/// (`apps/tv/ios/TentacleTV/Engine/TentacleKeys.swift`) et ne compile pas celui-ci. Le jumeau de `TentacleKeys.kt`.
enum TentacleKeys {
  static func read(_ key: String) throws -> String? {
    if TentacleSecrets.keys.contains(key) { return try TentacleSecrets.get(key) }
    do {
      return try TentacleStore.shared.engineGet(key)
    } catch TentacleStore.Failure.notFilled {
      throw TentacleKeysNotReady()
    }
  }

  /// `nil` efface. Une clé que l'app n'a pas ouverte au moteur (`setEngineKeys`) est un échec.
  static func write(_ key: String, _ value: String?) throws {
    let store = TentacleStore.shared
    guard TentacleSecrets.keys.contains(key) else {
      do {
        return try store.engineWrite(key, value)
      } catch TentacleStore.Failure.notFilled {
        throw TentacleKeysNotReady()
      }
    }
    guard store.isOpen(key) else { throw TentacleStore.Failure.closedKey }
    try TentacleSecrets.set(key, value)
    store.announce(key)
  }
}
