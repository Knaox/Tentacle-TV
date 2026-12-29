#if canImport(ActivityKit) && os(iOS)
import ActivityKit
import Foundation

/// Démarre, met à jour et termine LA Live Activity des transferts hors ligne.
/// Une seule à la fois : un lot de plusieurs titres se dit dans une seule
/// activité (« 3 titres · Prêt dans 12 min »). Le moteur décide de tout
/// (`offline/runtime/follow.rs`) ; ici, on ne fait qu'appliquer.
@available(iOS 16.2, *)
enum LiveActivityBridge {
  /// Les activités terminées par l'application elle-même, pour ne pas les
  /// prendre pour un geste de la personne. Les appels passent à la file
  /// (`LiveTransfers`) : jamais deux à la fois — le verrou ne fait que le
  /// garantir.
  nonisolated(unsafe) private static var endedIds = Set<String>()
  /// Les activités démarrées par CE lancement de l'application. Seule l'une
  /// d'elles, balayée, dit un geste de la personne : celles d'un lancement
  /// d'avant — que nous avions terminées nous-mêmes — restent un moment dans
  /// `Activity.activities`, en `dismissed`, et une mémoire neuve les prenait
  /// pour un refus. Plus AUCUNE Live Activity pour tout le lot (iPhone de
  /// Damien, 20/10 : démarrée cinq minutes trop tard, ou jamais).
  nonisolated(unsafe) private static var startedIds = Set<String>()
  private static let endedLock = NSLock()

  private static func dismissedByPerson(_ id: String) -> Bool {
    endedLock.lock()
    defer { endedLock.unlock() }
    return startedIds.contains(id) && !endedIds.contains(id)
  }

  private static func markEnded(_ id: String) {
    endedLock.lock()
    endedIds.insert(id)
    endedLock.unlock()
  }

  private static func markStarted(_ id: String) {
    endedLock.lock()
    startedIds.insert(id)
    endedLock.unlock()
  }

  static func isEnabled() -> Bool {
    ActivityAuthorizationInfo().areActivitiesEnabled
  }

  /// La carte du moteur (`OfflineFollowCard`), dans les champs que l'extension de widget relit.
  static func state(from card: [String: Any]) -> TransferActivityAttributes.ContentState {
    let date = { (key: String) in (card[key] as? Double).map { Date(timeIntervalSince1970: $0 / 1000) } }
    return TransferActivityAttributes.ContentState(
      headline: card["headline"] as? String ?? "",
      status: card["status"] as? String ?? "",
      readyInLabel: card["readyInLabel"] as? String ?? "",
      phase: card["phase"] as? String ?? "estimating",
      fraction: (card["percent"] as? Double).map { $0 / 100 } ?? -1,
      endsAt: date("endsAtMs"),
      barStart: date("barStartMs"),
      deepLink: card["deepLink"] as? String ?? "tentacle://on-device"
    )
  }

  /// La fin estimée passée de cinq minutes sans nouvelles : l'activité se dit « périmée ».
  private static func staleDate(_ state: TransferActivityAttributes.ContentState) -> Date? {
    state.endsAt.map { $0.addingTimeInterval(5 * 60) }
  }

  /// Pose ou met à jour ; une activité laissée par un lancement d'avant est reprise, jamais doublée.
  ///
  /// Rend ce qui s'est passé (`OfflineLiveFate`), pour que le moteur sache
  /// retenter : `shown` (posée ou mise à jour), `dismissed` (balayée par la
  /// personne : on ne la repose pas), `refused` (iOS a refusé — le plus
  /// souvent une application déjà passée derrière, seule fenêtre où
  /// ActivityKit refuse un démarrage), `unavailable` (coupées dans les
  /// réglages du téléphone). Chaque refus est écrit au journal du système
  /// (`OfflineLog`, catégorie `suivi-direct`), lisible dans Console.app sur un vrai téléphone.
  static func present(_ raw: [String: Any]) async -> String {
    guard isEnabled() else {
      OfflineLog.write("suivi-direct", "Activités en direct coupées pour Tentacle TV (réglages du téléphone)")
      return "unavailable"
    }
    let state = state(from: raw)
    let content = ActivityContent(state: state, staleDate: staleDate(state))
    let all = Activity<TransferActivityAttributes>.activities
    let running = all.filter { $0.activityState == .active || $0.activityState == .stale }
    if let current = running.first {
      for extra in running.dropFirst() {
        markEnded(extra.id)
        await extra.end(nil, dismissalPolicy: .immediate)
      }
      await current.update(content)
      let percent = state.fraction < 0 ? "" : ", \(Int(state.fraction * 100)) %"
      OfflineLog.write("suivi-direct", "activité mise à jour (\(state.phase)\(percent))")
      return "shown"
    }
    // Balayée de l'écran verrouillé pendant ce lot : la personne n'en veut pas.
    // Celles que NOUS avons terminées passent aussi « dismissed » et ne
    // comptent pas — ni une balayée d'un lot d'AVANT (la fin du lot, `end`,
    // les marque toutes), ni une d'un LANCEMENT d'avant (`startedIds`).
    if all.contains(where: { $0.activityState == .dismissed && dismissedByPerson($0.id) }) {
      OfflineLog.write("suivi-direct", "balayée par la personne pendant ce lot : pas reposée")
      return "dismissed"
    }
    do {
      let activity = try Activity.request(attributes: TransferActivityAttributes(), content: content, pushType: nil)
      markStarted(activity.id)
      OfflineLog.write("suivi-direct", "activité démarrée (\(state.phase))")
      return "shown"
    } catch {
      OfflineLog.write("suivi-direct", "démarrage refusé par ActivityKit : \(error)")
      return "refused"
    }
  }

  /// Le lot est fini (ou abandonné) : l'activité s'efface tout de suite — la
  /// notification « Prêt à regarder hors ligne » prend le relais.
  ///
  /// Une activité terminée peut RESTER dans `Activity.activities` (état `ended`,
  /// `dismissed`) : `present` ne reprend que celles qui vivent encore. Avant,
  /// il « mettait à jour » la morte du lot précédent — lot suivant invisible.
  static func end() async {
    for activity in Activity<TransferActivityAttributes>.activities {
      markEnded(activity.id)
      await activity.end(nil, dismissalPolicy: .immediate)
    }
  }
}
#endif
