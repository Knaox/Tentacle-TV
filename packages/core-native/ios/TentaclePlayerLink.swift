import Foundation

/// LE LIEN d'un lecteur vidéo tenu en natif avec SA séance de lecture (`core/…/playback/session/native.rs`) : ses ordres
/// arrivent ici, ce qu'il dit repart d'ici — JavaScript endormi ou non. L'app ne donne que le numéro de la séance.
///
/// Il se présente en naissant (`attach`) : le moteur lui remet le flux en cours, puis les ordres qui l'attendaient. Il ne
/// décide rien et ne traduit rien. Le jumeau d'Android : `com.tentacletv.core.TentaclePlayerLink`.
public final class TentaclePlayerLink {
  private let session: Int
  private let engine: String
  private var subscription: TentacleCoreSubscription?
  /// Lu et changé sur le fil principal : un ordre déjà en route vers un lien fermé s'arrête là.
  private var closed = false

  /// `engine` : `mpv`, `cast`. `onOrder` arrive sur le fil principal, dans l'ordre du moteur.
  public init(session: Int, engine: String, onOrder: @escaping ([String: Any]) -> Void) {
    self.session = session
    self.engine = engine
    // Le début d'un ordre pour CETTE séance (tenu par un essai du moteur, `session/tests/native.rs`) : les autres messages,
    // qui portent un titre entier, ne se décodent pas pour rien.
    let opening = "{\"domain\":\"playback\",\"type\":\"player\",\"session\":\(session),"
    subscription = TentacleCore.shared.addListener { [weak self] json in
      guard json.hasPrefix(opening),
            let event = (try? JSONSerialization.jsonObject(with: Data(json.utf8))) as? [String: Any],
            let order = event["order"] as? [String: Any]
      else { return }
      DispatchQueue.main.async {
        guard let self, !self.closed else { return }
        onOrder(order)
      }
    }
    report(["kind": "attach", "engine": engine])
  }

  deinit { subscription?.cancel() }

  /// Une nouvelle du lecteur. Un nombre qui n'en est pas un (une durée que mpv ne connaît pas) vaut zéro.
  public func report(_ news: [String: Any]) {
    let sound = news.mapValues { value -> Any in
      guard let number = value as? Double else { return value }
      return number.isFinite ? number : 0
    }
    let intent: [String: Any] = ["domain": "playback", "type": "playerNews", "session": session, "news": sound]
    guard let data = try? JSONSerialization.data(withJSONObject: intent), let json = String(data: data, encoding: .utf8) else { return }
    TentacleCore.shared.dispatch(json) { _ in }
  }

  /// Le lecteur s'en va. Fil principal.
  public func close() {
    guard !closed else { return }
    closed = true
    report(["kind": "detach", "engine": engine])
    subscription?.cancel()
    subscription = nil
  }
}
