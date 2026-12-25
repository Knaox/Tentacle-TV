import Foundation

/// La PORTE du moteur Rust pour le code natif de l'app — une par processus. Le module Expo
/// (`TentacleCoreModule`) la relaie au JavaScript ; un autre module natif s'en sert sans lui
/// (`s.dependency 'TentacleCoreNative'`, puis `import TentacleCoreNative`).
///
/// Elle ne porte aucune règle : des messages JSON dans les deux sens, passés tels quels. Le
/// jumeau Android est `com.tentacletv.core.TentacleCore`.
///
/// Le moteur vit pour le PROCESSUS ; une écoute, non : un rechargement du JavaScript rend la
/// sienne et en reprend une, rien ne s'empile. Ses demandes à la plateforme sont servies ici, en
/// natif (`TentacleHost`) : une écoute ne les voit jamais.
public final class TentacleCore {
  public static let shared = TentacleCore()

  /// Ce qui rend au moteur les services de la plateforme.
  let host = TentacleHost { TentacleCoreBridge.dispatch($0) { _ in } }
  private let lock = NSLock()
  private var hostService: TentacleCoreHandle?

  private init() {}

  /// Démarre le moteur. 0 : démarré, ou déjà là (la configuration du premier démarrage
  /// reste) ; sinon le code de l'échec (`tentacle_core.h`). Bloque le temps d'ouvrir la base :
  /// jamais sur le fil principal.
  public func start(configJson: String) -> Int32 {
    // Avant le démarrage : aucune demande du moteur ne reste sans réponse.
    serveHostOnce()
    return TentacleCoreBridge.start(TentacleCore.completed(configJson))
  }

  private func serveHostOnce() {
    lock.lock()
    defer { lock.unlock() }
    guard hostService == nil else { return }
    hostService = TentacleCoreBridge.serveHost { [host] json in host.receive(json) }
  }

  /// Envoie une intention. `reply` reçoit la réponse une fois, sur le fil du moteur — un refus
  /// est une réponse comme une autre (moteur pas démarré : `not_started`).
  public func dispatch(_ intentJson: String, reply: @escaping (String) -> Void) {
    TentacleCoreBridge.dispatch(intentJson, reply: reply)
  }

  /// Écoute les évènements du moteur, sur son fil : `listener` rend la main vite. L'écoute dure
  /// tant que la valeur rendue est gardée, ou jusqu'à `cancel()`. Peut précéder `start`.
  public func addListener(_ listener: @escaping (String) -> Void) -> TentacleCoreSubscription {
    TentacleCoreSubscription(TentacleCoreBridge.subscribe(listener))
  }

  /// Écoute un seul domaine du moteur (`offline`, `octave`, `session`…).
  public func addListener(domain: String, _ listener: @escaping (String) -> Void) -> TentacleCoreSubscription {
    // Le domaine ouvre toujours le message (tenu par un essai du moteur, `tests/door.rs`).
    let opening = "{\"domain\":\"\(domain)\","
    return addListener { json in
      if json.hasPrefix(opening) { listener(json) }
    }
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
  private let handle: TentacleCoreHandle

  init(_ handle: TentacleCoreHandle) {
    self.handle = handle
  }

  deinit { cancel() }

  /// Au retour, l'écoute n'est pas en cours d'appel et ne le sera plus. Depuis l'écoute elle-même :
  /// l'appel en cours est le dernier. Ne pas l'appeler en tenant un verrou que l'écoute attend.
  public func cancel() {
    handle.close()
  }
}
