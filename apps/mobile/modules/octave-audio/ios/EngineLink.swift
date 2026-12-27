import Foundation
import TentacleCoreNative

/// Le LIEN avec le moteur Tentacle (`core/`, domaine `octave`) : ses ordres arrivent ici, ce que fait le son lui est
/// rapporté — en natif, JavaScript endormi ou non. La file, le titre suivant, la source, la durée du fondu : tout est
/// décidé là-bas ; ce module n'exécute que ce qu'il reçoit (`../README.md`).
enum EngineLink {
  /// Une écoute par processus, prise au premier usage d'Octave (`attach`), jamais rendue : elle ne coûte rien au repos.
  private static var subscription: TentacleCoreSubscription?
  /// Le début d'un ordre. Le domaine puis le type ouvrent toujours le message (essai du moteur, `tests/door.rs`) : les
  /// autres nouvelles d'Octave, qui portent un titre entier, ne sont pas décodées pour rien.
  private static let order = "{\"domain\":\"octave\",\"type\":\"engine\","

  /// S'attache au moteur (sans effet si c'est fait) : il apprend que la musique est de TOUTE l'app — c'est lui qui en
  /// tire ce qui la met en pause et ce qui l'arrête — et qu'il doit donner des sources prêtes à lire.
  /// `done` : le moteur le sait, un geste peut partir.
  static func attach(done: @escaping () -> Void) {
    DispatchQueue.main.async {
      guard subscription == nil else { return done() }
      subscription = TentacleCore.shared.addListener(domain: "octave") { json in
        guard json.hasPrefix(order), let command = BridgeJson.parse(json)["command"] as? [String: Any] else { return }
        // Le fil du moteur : on rend la main tout de suite, et les ordres restent dans leur ordre.
        let audio = OctaveAudioEngine.shared
        audio.queue.async { audio.obey(command) }
      }
      report(["type": "attach", "absoluteSources": true, "scope": "app"], done: done)
    }
  }

  /// Une nouvelle du son.
  static func report(_ event: [String: Any], done: @escaping () -> Void = {}) {
    let intent: [String: Any] = ["domain": "octave", "type": "playerNews", "event": event]
    TentacleCore.shared.dispatch(BridgeJson.string(intent)) { _ in done() }
  }
}
