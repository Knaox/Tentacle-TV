import ExpoModulesCore
import Foundation
import UIKit

/// Le réveil de l'application par une session d'arrière-plan : des transferts remis au système viennent de
/// finir pendant qu'elle dormait.
///
/// Rendre la main au système aussitôt endormirait l'app avant que le moteur ait vu ces fins et remis la
/// SUITE : une playlist gardée, application quittée, n'allait qu'au bout des trois titres déjà en vol (29/10).
/// Le gestionnaire d'Expo attend la réponse de TOUS les abonnés (`ExpoAppDelegateSubscriberManager`) : la
/// nôtre se retient le temps que le moteur lance la suite. Les tâches qu'il remet pendant ce temps vont au
/// bout sans l'app, et leur fin la réveille à nouveau.
///
/// App tuée par le système : `AppDelegate` démarre React Native sans écran, qui ouvre le moteur ; le pilote
/// garde d'ici là le verdict des tâches finies (`TransferPart`).
public class OfflineSessionWakeSubscriber: ExpoAppDelegateSubscriber {
  public func application(
    _ application: UIApplication,
    handleEventsForBackgroundURLSession identifier: String,
    completionHandler: @escaping () -> Void
  ) {
    OfflineLog.write("hors-ligne-fond", "réveil par une session d'arrière-plan : relance de la file")
    EngineMessage.wake()
    if TransferPilot.shared.wake(identifier: identifier, done: completionHandler) { return }
    // Une session d'avant (expo-file-system, versions jusqu'à la 1.40) : elle finit de se vider.
    DispatchQueue.main.asyncAfter(deadline: .now() + PushWake.windowSeconds) {
      completionHandler()
    }
  }
}
