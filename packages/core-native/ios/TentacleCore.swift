import Foundation

/// La PORTE du moteur Rust pour le code natif de l'app — une par processus. Le module Expo
/// (`TentacleCoreModule`) la relaie au JavaScript ; un autre module natif s'en sert sans lui
/// (`s.dependency 'TentacleCoreNative'`, puis `import TentacleCoreNative`).
///
/// Elle ne porte aucune règle : des messages JSON dans les deux sens, passés tels quels. Le
/// jumeau Android est `com.tentacletv.core.TentacleCore`.
///
/// Le moteur vit pour le PROCESSUS : il est abonné une seule fois, et ses évènements sont
/// remis à chaque écoute en cours. Un rechargement du JavaScript rend la sienne et en
/// reprend une — rien ne s'empile.
public final class TentacleCore {
  public static let shared = TentacleCore()

  private let lock = NSLock()
  private var listeners: [Int: (String) -> Void] = [:]
  private var nextListener = 0
  private var subscribed = false

  private init() {}

  /// Démarre le moteur. 0 : démarré, ou déjà là (la configuration du premier démarrage
  /// reste) ; sinon le code de l'échec (`tentacle_core.h`). Bloque le temps d'ouvrir la base :
  /// jamais sur le fil principal.
  public func start(configJson: String) -> Int32 {
    let code = TentacleCoreBridge.start(TentacleCore.completed(configJson))
    if code == 0 { subscribeOnce() }
    return code
  }

  /// Envoie une intention. `reply` reçoit la réponse une fois, sur le fil du moteur — un refus
  /// est une réponse comme une autre (moteur pas démarré : `not_started`).
  public func dispatch(_ intentJson: String, reply: @escaping (String) -> Void) {
    TentacleCoreBridge.dispatch(intentJson, reply: reply)
  }

  /// Écoute les évènements du moteur, sur son fil : `listener` rend la main vite. L'écoute dure
  /// tant que la valeur rendue est gardée, ou jusqu'à `cancel()`.
  ///
  /// ⚠️ Les évènements du domaine `host` portent des jetons : ils ne se journalisent jamais.
  public func addListener(_ listener: @escaping (String) -> Void) -> TentacleCoreSubscription {
    lock.lock()
    defer { lock.unlock() }
    nextListener += 1
    let id = nextListener
    listeners[id] = listener
    return TentacleCoreSubscription { [weak self] in self?.removeListener(id) }
  }

  private func removeListener(_ id: Int) {
    lock.lock()
    defer { lock.unlock() }
    listeners[id] = nil
  }

  private func subscribeOnce() {
    lock.lock()
    let first = !subscribed
    subscribed = true
    lock.unlock()
    guard first else { return }
    TentacleCoreBridge.subscribe { [weak self] json in self?.emit(json) }
  }

  private func emit(_ json: String) {
    lock.lock()
    // Copie, dans l'ordre d'arrivée : une écoute peut se rendre pendant qu'on la prévient.
    let current = listeners.sorted { $0.key < $1.key }.map(\.value)
    lock.unlock()
    for listener in current { listener(json) }
  }

  /// La configuration de l'appelant, complétée du chemin de la base s'il n'est pas dit.
  private static func completed(_ configJson: String) -> String {
    guard
      let data = configJson.data(using: .utf8),
      var config = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any],
      config["databasePath"] == nil
    else { return configJson }
    config["databasePath"] = databasePath()
    guard let completed = try? JSONSerialization.data(withJSONObject: config) else { return configJson }
    return String(data: completed, encoding: .utf8) ?? configJson
  }

  /// La base locale : « Application Support » sur iOS. Sur tvOS il n'existe AUCUN stockage
  /// local durable : elle vit dans « Caches », que le système peut vider.
  private static func databasePath() -> String {
    #if os(tvOS)
    let kind = FileManager.SearchPathDirectory.cachesDirectory
    #else
    let kind = FileManager.SearchPathDirectory.applicationSupportDirectory
    #endif
    let base = FileManager.default.urls(for: kind, in: .userDomainMask)[0]
    let directory = base.appendingPathComponent("tentacle-core", isDirectory: true)
    try? FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    return directory.appendingPathComponent("core.db").path
  }
}

/// Une écoute du moteur : elle se rend par `cancel()`, ou quand plus personne ne la garde.
public final class TentacleCoreSubscription {
  private let lock = NSLock()
  private var onCancel: (() -> Void)?

  init(onCancel: @escaping () -> Void) {
    self.onCancel = onCancel
  }

  deinit { cancel() }

  public func cancel() {
    lock.lock()
    let action = onCancel
    onCancel = nil
    lock.unlock()
    action?()
  }
}
