// Code propre de Tentacle TV, non dérivé de Streamyfin (contrairement à ses
// voisins MPL-2.0). SPDX-License-Identifier: AGPL-3.0-or-later
import AVFoundation
import UIKit

/// CE QUI COUPE UN FILM : un appel, une alarme, une autre app, un casque retiré. Le lecteur se tait tout de suite, puis dit
/// les FAITS (`SoundFact` du moteur) ; c'est le moteur qui décide s'il reprendra (`core/…/sound/`, la même règle que la
/// musique et qu'Android).
///
/// iOS ne dit pas QUI coupe : on dit donc où l'on est. Fil principal.
enum SystemSound {
  /// Le fait que porte cette notification ; `nil` : rien de tel.
  static func fact(of notification: Notification) -> [String: Any]? {
    let info = notification.userInfo ?? [:]
    if notification.name == AVAudioSession.routeChangeNotification {
      let reason = (info[AVAudioSessionRouteChangeReasonKey] as? UInt).flatMap(AVAudioSession.RouteChangeReason.init)
      return reason == .oldDeviceUnavailable ? ["fact": "outputLost"] : nil
    }
    guard let raw = info[AVAudioSessionInterruptionTypeKey] as? UInt,
          let type = AVAudioSession.InterruptionType(rawValue: raw) else { return nil }
    if type == .began { return ["fact": "cut", "late": comesFromSuspension(info), "place": place()] }
    let options = (info[AVAudioSessionInterruptionOptionKey] as? UInt).map(AVAudioSession.InterruptionOptions.init) ?? []
    return ["fact": "back", "mayResume": options.contains(.shouldResume)]
  }

  /// L'app est devant, le téléphone est verrouillé, une autre app est à côté d'elle (iPad).
  private static func place() -> [String: Any] {
    let app = UIApplication.shared
    let scenes = app.connectedScenes.compactMap { $0 as? UIWindowScene }
    var sharedScreen = false
    if UIDevice.current.userInterfaceIdiom == .pad, #available(iOS 16.0, *) {
      // Une fenêtre qui remplit l'écran n'a personne à côté d'elle ; iPadOS la dit pourtant « pas en plein écran ».
      sharedScreen = scenes.contains {
        $0.activationState != .background && !$0.isFullScreen && $0.coordinateSpace.bounds.size != $0.screen.bounds.size
      }
    }
    return ["inFront": app.applicationState != .background, "locked": !app.isProtectedDataAvailable, "sharedScreen": sharedScreen]
  }

  /// Annoncée en retard, parce que l'app dormait : rien ne dit ce qui s'est passé.
  private static func comesFromSuspension(_ info: [AnyHashable: Any]) -> Bool {
    if #available(iOS 14.5, *), let raw = info[AVAudioSessionInterruptionReasonKey] as? UInt,
       AVAudioSession.InterruptionReason(rawValue: raw) == .appWasSuspended {
      return true
    }
    return (info[AVAudioSessionInterruptionWasSuspendedKey] as? Bool) == true
  }
}
