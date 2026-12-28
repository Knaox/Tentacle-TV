import AVFoundation
import UIKit

/// CE QUI COUPE LA MUSIQUE. Tout le monde la met en pause ; un seul cas la rend (demande de Damien, 28/12) :
/// - **une autre app** joue un son (Instagram, YouTube) : pause, jusqu'à ce qu'on appuie sur « Lecture ». Ces apps
///   rendent le son entre deux vidéos : reprendre alors, c'était relancer la musique toute seule ;
/// - **un appel, une alarme, Siri** : pause, puis reprise si le système la propose et qu'on jouait.
///
/// iOS ne dit pas QUI coupe (`AVAudioSession.InterruptionReason` ne connaît que la suspension, la route et le micro).
/// On le déduit d'où l'on est : Tentacle devant, ou le téléphone verrouillé, aucune autre app ne peut se mettre à jouer
/// — c'est donc le système. Dans le doute (on est dans une autre app, ou à côté d'elle sur un iPad), la musique attend.
/// CallKit saurait reconnaître un appel, mais il fait refuser une app sur l'App Store chinois.
extension OctaveAudioEngine {
  func handleInterruption(_ note: Notification) {
    guard let raw = note.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt,
          let type = AVAudioSession.InterruptionType(rawValue: raw) else { return }
    if type == .began { return interruptionBegan(fromSuspension: Self.comesFromSuspension(note)) }
    let options = (note.userInfo?[AVAudioSessionInterruptionOptionKey] as? UInt).map(AVAudioSession.InterruptionOptions.init) ?? []
    let resumes = resumeDue && options.contains(.shouldResume)
    resumeDue = false
    if resumes { systemPlayOnQueue(true) }
  }

  private func interruptionBegan(fromSuspension: Bool) {
    // Annoncée parce que l'app ÉTAIT SUSPENDUE (iOS la remet en retard, au retour) : elle n'interrompt rien qui joue
    // encore — c'était la « pause au retour dans l'app » (lot « fl », 30/10). Mais une musique qui attendait encore son
    // réseau, elle, a perdu le son pendant l'absence : elle ne repart pas toute seule.
    if fromSuspension && soundIsLive { return }
    resumeDue = wantsPlay && !fromSuspension && (locked || !inBackground)
    if wantsPlay { systemPlayOnQueue(false) }
    guard resumeDue else { return }
    DispatchQueue.main.async { [weak self] in
      guard Self.sharesScreen() else { return }
      self?.queue.async { self?.resumeDue = false }
    }
  }

  /// Le son avance, ou on vient de le demander (un « Lecture » de l'écran verrouillé réveille l'app avant le son).
  private var soundIsLive: Bool {
    status() == "playing" || Date().timeIntervalSince(playAskedAt) < 10
  }

  /// iPad : une autre app est peut-être à côté de la nôtre, et c'est elle qui joue.
  private static func sharesScreen() -> Bool {
    guard UIDevice.current.userInterfaceIdiom == .pad, #available(iOS 16.0, *) else { return false }
    let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
    return scenes.contains { $0.activationState != .background && !$0.isFullScreen }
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
