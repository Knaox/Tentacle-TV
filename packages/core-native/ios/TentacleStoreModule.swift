import ExpoModulesCore

/// La copie native des clés (`TentacleStore`) et les secrets (`TentacleSecrets`), pour le JavaScript :
/// lire et écrire SANS attendre. Le jumeau de `TentacleStoreModule.kt`. ⚠️ Des jetons passent ici :
/// rien ne se journalise, et un échec ne dit que « failed ».
public final class TentacleStoreModule: Module {
  private static let event = "TentacleStoreWritten"
  private static let queue = DispatchQueue(label: "tv.tentacle.store.secrets", qos: .userInitiated)

  public func definition() -> ModuleDefinition {
    Name("TentacleStore")

    // Le moteur vient d'écrire cette clé : son nom seul, la valeur se relit.
    Events(TentacleStoreModule.event)

    OnStartObserving {
      TentacleStore.shared.listen { [weak self] key in self?.sendEvent(TentacleStoreModule.event, ["key": key]) }
    }

    OnStopObserving { TentacleStore.shared.listen(nil) }

    Function("snapshot") { () -> String in try TentacleStore.shared.snapshot() }

    Function("replace") { (revision: Int, json: String) -> Bool in
      try TentacleStore.shared.replace(revision: revision, json)
    }

    Function("get") { (key: String) -> String? in TentacleStore.shared.get(key) }

    Function("write") { (key: String, value: String?) in TentacleStore.shared.write(key, value) }

    Function("acknowledge") { (key: String, value: String?) in TentacleStore.shared.acknowledge(key, value) }

    Function("clear") { TentacleStore.shared.clear() }

    Function("setEngineKeys") { (keys: [String]) in TentacleStore.shared.setEngineKeys(keys) }

    Function("secretPeek") { (key: String) -> String? in TentacleSecrets.peek(key) }

    AsyncFunction("secretGet") { (key: String, promise: Promise) in
      Self.settle(promise) { try TentacleSecrets.get(key) }
    }

    AsyncFunction("secretSet") { (key: String, value: String?, promise: Promise) in
      Self.settle(promise) {
        try TentacleSecrets.set(key, value)
        return nil
      }
    }

    // L'installation neuve : le trousseau d'iOS survit à la désinstallation (`freshInstall.ts`).
    AsyncFunction("vaultClear") { (promise: Promise) in
      Self.settle(promise) {
        try TentacleVault.clear()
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
