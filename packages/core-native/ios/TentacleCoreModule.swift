import ExpoModulesCore

/// La porte du moteur Rust, relayée au JavaScript : démarrer, envoyer une intention et rendre
/// sa réponse, faire suivre les évènements. Aucune règle ici, et rien ne change quand une
/// fonction s'ajoute au moteur. Le jumeau de `TentacleCoreModule.kt`.
public final class TentacleCoreModule: Module {
  private static let event = "TentacleCoreEvent"
  /// L'écoute de CE module, et le stockage qu'il rend au moteur : un rechargement du JavaScript le
  /// recrée, et rend les siens.
  private var subscription: TentacleCoreSubscription?
  private var relay: TentacleHost.Relay?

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
    let forward: (String) -> Void = { [weak self] json in
      self?.sendEvent(TentacleCoreModule.event, ["json": json])
    }
    let relay = TentacleHost.Relay(forward)
    TentacleCore.shared.host.attach(relay)
    self.relay = relay
    subscription = TentacleCore.shared.addListener(forward)
  }

  private func stopListening() {
    if let relay { TentacleCore.shared.host.detach(relay) }
    relay = nil
    subscription?.cancel()
    subscription = nil
  }
}
