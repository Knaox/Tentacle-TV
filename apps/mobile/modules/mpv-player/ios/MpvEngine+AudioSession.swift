// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/ios/PlayerEngine.swift, révision 4faddc5f du 2026-09-12),
// publié sous Mozilla Public License 2.0. Ce fichier reste couvert par la
// MPL-2.0 (https://mozilla.org/MPL/2.0/) ; adaptation Tentacle TV.
import AVFoundation
import MediaPlayer
import UIKit

/// Session audio, interruptions, route de sortie (AirPlay), arrière-plan et
/// commandes du système.
extension MpvEngine {
  func observeSystemNotifications() {
    let center = NotificationCenter.default
    center.addObserver(
      self, selector: #selector(handleAudioSessionInterruption(_:)),
      name: AVAudioSession.interruptionNotification, object: nil)
    center.addObserver(
      self, selector: #selector(handleRouteChange(_:)),
      name: AVAudioSession.routeChangeNotification, object: nil)
    center.addObserver(
      self, selector: #selector(handleDidEnterBackground),
      name: UIApplication.didEnterBackgroundNotification, object: nil)
    center.addObserver(
      self, selector: #selector(handleWillEnterForeground),
      name: UIApplication.willEnterForegroundNotification, object: nil)
    airPlayActive = Self.isAirPlayRouteActive()
  }

  /// La sortie courante est-elle un récepteur AirPlay ?
  static func isAirPlayRouteActive() -> Bool {
    AVAudioSession.sharedInstance().currentRoute.outputs.contains { $0.portType == .airPlay }
  }

  /// Lecture vidéo longue : la politique de route suit `AVInitialRouteSharingPolicy`
  /// (LongFormVideo) déclarée dans l'Info.plist de l'app.
  func configureAudioSession() {
    let session = AVAudioSession.sharedInstance()
    do {
      try session.setCategory(.playback, mode: .moviePlayback, policy: .longFormVideo, options: [])
      try session.setActive(true)
      Self.audioSessionHolders.insert(ObjectIdentifier(self))
    } catch {
      MpvLogger.shared.log("session audio : \(error.localizedDescription)", type: "Warn")
    }
  }

  /// Rend la session sans changer de catégorie : le lecteur système qui peut
  /// nous succéder pose la sienne, et `.playback` reste le bon défaut d'une
  /// application vidéo. Thread principal.
  ///
  /// Seul le DERNIER moteur la rend : au passage d'un épisode au suivant, le
  /// nouveau lecteur l'a déjà reprise quand l'ancien finit de s'éteindre. Et
  /// iOS refuse de désactiver une session dont une sortie tourne encore
  /// (`isBusy`) — quelques relances laissent la file audio se vider.
  static func releaseAudioSession(holder: ObjectIdentifier, attempt: Int = 0) {
    audioSessionHolders.remove(holder)
    guard audioSessionHolders.isEmpty else { return }
    do {
      try AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
      MpvLogger.shared.log("session audio rendue", type: "Info")
    } catch {
      let busy = (error as NSError).code == AVAudioSession.ErrorCode.isBusy.rawValue
      if busy && attempt < deactivationRetries {
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) {
          releaseAudioSession(holder: holder, attempt: attempt + 1)
        }
        return
      }
      MpvLogger.shared.log("session audio : désactivation refusée — \(error.localizedDescription)", type: "Warn")
    }
  }

  @objc func handleAudioSessionInterruption(_ notification: Notification) {
    DispatchQueue.main.async { [weak self] in self?.hear(notification) }
  }

  /// Le système coupe le film, ou lui rend le son (`SystemSound`) : il se tait tout de suite, et le moteur Tentacle décide.
  private func hear(_ notification: Notification) {
    guard !isShutDown, let fact = SystemSound.fact(of: notification) else { return }
    // Une coupure annoncée au réveil n'interrompt pas un film qu'on vient de relancer.
    if fact["late"] as? Bool == true && intendedPlayState { return }
    if fact["fact"] as? String != "back" { setPaused(true) }
    delegate?.engine(self, didHearSound: fact)
  }

  /// Un changement de route vers ou depuis AirPlay remonte à l'app, qui bascule
  /// sur le lecteur système (mpv ne diffuse pas en AirPlay). Un casque retiré
  /// coupe le film.
  @objc func handleRouteChange(_ notification: Notification) {
    renderer.logAudioRoute("changement de route")
    let active = Self.isAirPlayRouteActive()
    DispatchQueue.main.async { [weak self] in
      guard let self else { return }
      self.hear(notification)
      guard active != self.airPlayActive else { return }
      self.airPlayActive = active
      self.delegate?.engine(self, didChangeAirPlayRoute: active)
    }
  }

  /// Le GPU est interdit à l'arrière-plan : la vidéo se coupe, l'audio
  /// continue — sauf en image dans l'image, qui reste à l'écran.
  @objc func handleDidEnterBackground() {
    delegate?.engine(self, didShow: false)
    guard !pipEngaged, !pipController.isPictureInPictureActive else { return }
    renderer.setVideoEnabled(false)
  }

  @objc func handleWillEnterForeground() {
    delegate?.engine(self, didShow: true)
    renderer.setVideoEnabled(true)
  }

  /// L'écran verrouillé, le Centre de contrôle, le casque : leurs gestes vont au moteur Tentacle, qui répond par un ordre
  /// (dans une salle « Regarder ensemble », « Lecture » se demande). Le pas des sauts est celui des boutons de l'app.
  func setupRemoteCommands() {
    nowPlaying.setupRemoteCommands(
      for: self, back: stream?.stepBack ?? 10, forward: stream?.stepForward ?? 30
    ) { [weak self] command in self?.remote(command) }
  }

  func remote(_ command: [String: Any]) {
    delegate?.engine(self, didReceive: command)
  }

  #if DEBUG
  /// Bancs : ce que le système fait au film, rejoué par ses notifications ; `lock` rend ce que montre l'écran verrouillé.
  /// `5:forward` : dans cinq secondes, pendant que JavaScript dort.
  func debugSystem(_ step: String) -> String {
    let parts = step.split(separator: ":", maxSplits: 1).map(String.init)
    if parts.count == 2, let wait = Double(parts[0]) {
      DispatchQueue.main.asyncAfter(deadline: .now() + wait) { [weak self] in _ = self?.debugSystem(parts[1]) }
      return ""
    }
    let center = NotificationCenter.default
    var info: [AnyHashable: Any] = [:]
    switch step {
    case "unplug":
      info[AVAudioSessionRouteChangeReasonKey] = AVAudioSession.RouteChangeReason.oldDeviceUnavailable.rawValue
      center.post(name: AVAudioSession.routeChangeNotification, object: nil, userInfo: info)
    case "began", "ended", "resume":
      info[AVAudioSessionInterruptionTypeKey] = (step == "began" ? AVAudioSession.InterruptionType.began : .ended).rawValue
      if step == "resume" { info[AVAudioSessionInterruptionOptionKey] = AVAudioSession.InterruptionOptions.shouldResume.rawValue }
      center.post(name: AVAudioSession.interruptionNotification, object: nil, userInfo: info)
    case "lock":
      let shown = MPNowPlayingInfoCenter.default().nowPlayingInfo ?? [:]
      let steps = MPRemoteCommandCenter.shared()
      return "\(shown[MPMediaItemPropertyTitle] ?? "rien") \(shown[MPNowPlayingInfoPropertyElapsedPlaybackTime] ?? 0) \(shown[MPNowPlayingInfoPropertyPlaybackRate] ?? 0)"
        + " pas \(steps.skipBackwardCommand.preferredIntervals) \(steps.skipForwardCommand.preferredIntervals) actif \(steps.playCommand.isEnabled)"
        + " éveillé \(UIApplication.shared.isIdleTimerDisabled)"
    default: remote(["kind": step])
    }
    return ""
  }
  #endif
}
