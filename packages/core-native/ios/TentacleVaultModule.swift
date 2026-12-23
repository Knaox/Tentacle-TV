import ExpoModulesCore

/// Le coffre de la plateforme (`TentacleVault`), relayé au JavaScript tant que c'est lui qui rend
/// au moteur les services de l'hôte. Le jumeau de `TentacleVaultModule.kt`.
public final class TentacleVaultModule: Module {
  /// Un seul fil pour le coffre : le trousseau peut attendre le système, et deux écritures
  /// d'une même clé ne se croisent pas.
  private static let queue = DispatchQueue(label: "tv.tentacle.core.vault")

  public func definition() -> ModuleDefinition {
    Name("TentacleVault")

    AsyncFunction("vaultGet") { (key: String, promise: Promise) in
      Self.settle(promise) { try TentacleVault.get(key) }
    }

    AsyncFunction("vaultSet") { (key: String, value: String, promise: Promise) in
      Self.settle(promise) {
        try TentacleVault.set(key, value)
        return nil
      }
    }

    AsyncFunction("vaultRemove") { (key: String, promise: Promise) in
      Self.settle(promise) {
        try TentacleVault.remove(key)
        return nil
      }
    }
  }

  private static func settle(_ promise: Promise, _ work: @escaping () throws -> String?) {
    queue.async {
      do {
        promise.resolve(try work())
      } catch {
        // Le message de la plateforme ne remonte pas : il pourrait porter une valeur.
        promise.reject("failed", "failed")
      }
    }
  }
}
