import ExpoModulesCore

/// La porte du moteur Rust, relayée au JavaScript : démarrer, envoyer une intention et rendre
/// sa réponse, faire suivre les évènements. Aucune règle ici, et rien ne change quand une
/// fonction s'ajoute au moteur. Le jumeau de `TentacleCoreModule.kt`.
public final class TentacleCoreModule: Module {
  private static let event = "TentacleCoreEvent"
  /// L'écoute de CE module : un rechargement du JavaScript le recrée, et rend la sienne.
  private var subscription: TentacleCoreSubscription?

  public func definition() -> ModuleDefinition {
    Name("TentacleCore")

    Events(TentacleCoreModule.event)

    OnStartObserving { self.startListening() }

    OnStopObserving { self.stopListening() }

    OnDestroy { self.stopListening() }

    // L'identité que l'app annonce à Jellyfin : le natif la rend au moteur, JavaScript endormi ou non.
    Function("setDevice") { (deviceJson: String) in
      TentacleCore.shared.host.setDevice(deviceJson)
    }

    AsyncFunction("start") { (configJson: String) -> Int in
      Int(TentacleCore.shared.start(configJson: configJson))
    }

    AsyncFunction("dispatch") { (intentJson: String, promise: Promise) in
      TentacleCore.shared.dispatch(intentJson) { json in promise.resolve(json) }
    }
  }

  private func startListening() {
    subscription = TentacleCore.shared.addListener { [weak self] json in
      self?.sendEvent(TentacleCoreModule.event, ["json": json])
    }
  }

  private func stopListening() {
    subscription?.cancel()
    subscription = nil
  }
}
