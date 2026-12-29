import AVFoundation
import UIKit

/// CE QUI COUPE LA MUSIQUE : un appel, une alarme, une autre app. On la met en pause TOUT DE SUITE, et on dit les faits au
/// moteur, qui décide seul si elle reprendra (`core/…/sound/`, la même règle que pour un film et que sur Android).
///
/// iOS ne dit pas QUI coupe (`AVAudioSession.InterruptionReason` ne connaît que la suspension, la route et le micro) : on dit
/// donc où l'on est. CallKit saurait reconnaître un appel, mais il fait refuser une app sur l'App Store chinois.
extension OctaveAudioEngine {
  func handleInterruption(_ note: Notification) {
    guard let raw = note.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt,
          let type = AVAudioSession.InterruptionType(rawValue: raw) else { return }
    if type == .began { return interruptionBegan(late: Self.comesFromSuspension(note)) }
    let options = (note.userInfo?[AVAudioSessionInterruptionOptionKey] as? UInt).map(AVAudioSession.InterruptionOptions.init) ?? []
    sound(["fact": "back", "mayResume": options.contains(.shouldResume)])
  }

  private func interruptionBegan(late: Bool) {
    // Annoncée parce que l'app ÉTAIT SUSPENDUE (iOS la remet en retard, au retour) : elle n'interrompt rien qui joue
    // encore — c'était la « pause au retour dans l'app » (lot « fl », 30/10). Mais une musique qui attendait encore son
    // réseau, elle, a perdu le son pendant l'absence.
    if late && soundIsLive { return }
    if wantsPlay { setWantsPlay(false) }
    let (inFront, locked) = (!inBackground, locked)
    DispatchQueue.main.async { [weak self] in
      let sharedScreen = Self.sharesScreen()
      self?.queue.async {
        self?.sound(["fact": "cut", "late": late, "place": ["inFront": inFront, "locked": locked, "sharedScreen": sharedScreen]])
      }
    }
  }

  private func sound(_ heard: [String: Any]) {
    send(["type": "sound", "heard": heard])
  }

  /// Le son avance, ou on vient de le demander (un « Lecture » de l'écran verrouillé réveille l'app avant le son).
  private var soundIsLive: Bool {
    status() == "playing" || Date().timeIntervalSince(playAskedAt) < 10
  }

  /// iPad : une autre app est peut-être à côté de la nôtre, et c'est elle qui joue. Une fenêtre qui remplit l'écran n'a
  /// personne à côté d'elle ; iPadOS la dit pourtant « pas en plein écran » (même règle que le film, `SystemSound.swift`).
  private static func sharesScreen() -> Bool {
    guard UIDevice.current.userInterfaceIdiom == .pad, #available(iOS 16.0, *) else { return false }
    let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
    return scenes.contains {
      $0.activationState != .background && !$0.isFullScreen && $0.coordinateSpace.bounds.size != $0.screen.bounds.size
    }
  }

  /// Apple : `AVAudioSessionInterruptionReasonKey` = `.appWasSuspended` (iOS 14.5), l'autre clé avant.
  private static func comesFromSuspension(_ note: Notification) -> Bool {
    if #available(iOS 14.5, *),
       let raw = note.userInfo?[AVAudioSessionInterruptionReasonKey] as? UInt,
       AVAudioSession.InterruptionReason(rawValue: raw) == .appWasSuspended {
      return true
    }
    return (note.userInfo?[AVAudioSessionInterruptionWasSuspendedKey] as? Bool) == true
  }

  #if DEBUG
  /// Bancs : la coupure rejouée par le chemin du système (`began`, `suspended`, `ended`, `resume` = finie, reprise offerte).
  /// Le simulateur ne fait jamais couper une app par une autre.
  static func debugInterrupt(_ step: String) {
    var info: [AnyHashable: Any] = [
      AVAudioSessionInterruptionTypeKey: (step == "began" || step == "suspended"
        ? AVAudioSession.InterruptionType.began : .ended).rawValue,
    ]
    if step == "suspended" { info[AVAudioSessionInterruptionWasSuspendedKey] = true }
    if step == "resume" { info[AVAudioSessionInterruptionOptionKey] = AVAudioSession.InterruptionOptions.shouldResume.rawValue }
    NotificationCenter.default.post(name: AVAudioSession.interruptionNotification, object: nil, userInfo: info)
  }
  #endif
}
