import Foundation
import TentacleCoreNative
import UIKit

/// Le suivi en direct sur iPhone : le moteur dit quoi montrer (`offline/live`), ActivityKit le montre, et le moteur
/// apprend ce qu'iOS en a fait (`liveFate`). Aucune règle ici, et pas de JavaScript : il peut dormir.
///
/// Les appels à ActivityKit passent UN PAR UN, dans l'ordre : sans cela la fin d'un lot pouvait passer après le
/// démarrage du suivant (activité effacée sitôt posée), et deux démarrages se croiser.
final class LiveTransfers {
  static let shared = LiveTransfers()

  /// Le délai rendu, on laisse au dernier dessin le temps d'atteindre le système.
  private static let releaseAfter: TimeInterval = 2

  private let queue = DispatchQueue(label: "tv.tentacle.offline.live")
  private var subscription: TentacleCoreSubscription?
  private var last: Task<Void, Never>?
  private var behind = false
  /// Le dessin du moment attend une mesure, ou la fin d'un fichier (`card.holds`).
  private var holds = false

  func listen() {
    queue.sync {
      guard subscription == nil else { return }
      subscription = TentacleCore.shared.addListener(domain: "offline") { [weak self] json in
        self?.queue.async { self?.hear(json) }
      }
      let center = NotificationCenter.default
      center.addObserver(forName: UIApplication.didEnterBackgroundNotification, object: nil, queue: nil) { [weak self] _ in
        self?.queue.async { self?.move(behind: true) }
      }
      center.addObserver(forName: UIApplication.willEnterForegroundNotification, object: nil, queue: nil) { [weak self] _ in
        self?.queue.async { self?.move(behind: false) }
      }
    }
  }

  private func hear(_ json: String) {
    guard let event = EngineMessage(json), event.type == "live", let drawing = event.int("drawing") else { return }
    let card = event.object("card")
    holds = card?["holds"] as? Bool ?? false
    keepAwake()
    let before = last
    last = Task {
      await before?.value
      guard let card else { return await Self.end() }
      EngineMessage.send(["type": "liveFate", "drawing": drawing, "fate": await Self.show(card)])
    }
  }

  private func move(behind next: Bool) {
    behind = next
    keepAwake()
  }

  /// Quelques secondes d'iOS en plus, derrière, tant que le temps restant n'est pas mesuré : l'activité figée dirait
  /// « Calcul du temps restant… » jusqu'au bout. Publié, on rend la main.
  private func keepAwake() {
    if behind && holds { return BackgroundTime.hold() }
    queue.asyncAfter(deadline: .now() + Self.releaseAfter) { [weak self] in
      guard let self, !(self.behind && self.holds) else { return }
      BackgroundTime.release()
    }
  }

  private static func show(_ card: [String: Any]) async -> String {
    #if canImport(ActivityKit) && os(iOS)
    if #available(iOS 16.2, *) { return await LiveActivityBridge.present(card) }
    #endif
    return "unavailable"
  }

  private static func end() async {
    #if canImport(ActivityKit) && os(iOS)
    if #available(iOS 16.2, *) { await LiveActivityBridge.end() }
    #endif
  }
}
