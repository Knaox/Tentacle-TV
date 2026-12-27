import AVFoundation
import MediaPlayer
import UIKit

/// Ce que le SYSTÈME voit et commande : la session audio (lecture en arrière-plan, `UIBackgroundModes: audio`),
/// les interruptions (appel, alarme, autre app), la sortie débranchée, l'écran verrouillé et le Centre de
/// contrôle. Les commandes qui touchent à la file vont au moteur Tentacle (`remote`) ; lecture et pause sont
/// appliquées ici AUSSI, tout de suite.
extension OctaveAudioEngine {
  private static var commandTargets: [(MPRemoteCommand, Any)] = []
  private static var observers: [NSObjectProtocol] = []
  private static var interruptedWhilePlaying = false

  // MARK: - Fin de l'application

  /// L'application fermée pour de bon (balayée pendant l'écoute : iOS prévient une app qui joue en fond, avant de
  /// la tuer) : le son s'arrête et l'écran verrouillé est vidé TOUT DE SUITE — gardé, il montrerait encore le
  /// titre, et son « Lecture » relancerait l'app. Sur le fil principal (`willTerminateNotification`) ; rien
  /// d'asynchrone : le processus meurt juste après.
  func terminate() {
    queue.sync {
      if current != nil { stopAll() }
      started = false
    }
    Self.releaseCommands()
    MPNowPlayingInfoCenter.default().nowPlayingInfo = nil
    UIApplication.shared.endReceivingRemoteControlEvents()
    try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
  }

  // MARK: - Session et commandes

  /// L'écran verrouillé et les touches média, pris quand un titre part ou reprend — et repris à la vidéo qui les tenait.
  /// La session audio, elle, ne s'active que lorsque le son part (`ensureSession`) : une musique posée en pause ne
  /// coupe pas celle d'une autre app.
  func takeSystem() {
    let back = handedOver
    handedOver = false
    DispatchQueue.main.async { [weak self] in
      guard let self, Self.commandTargets.isEmpty else { return }
      self.registerCommands()
      UIApplication.shared.beginReceivingRemoteControlEvents()
    }
    if back {
      lastPublishedStatus = ""
      publishMeta()
    }
  }

  /// Une vidéo part : la musique se tait, et lui laisse l'écran verrouillé, le Centre de contrôle et le casque. Sans
  /// cela, un « Lecture » du casque relançait la musique par-dessus le film. La session audio n'est pas rendue (la
  /// vidéo la prend) et les platines restent garées, sortie ouverte : la fermer désactiverait celle de la vidéo.
  func handOver() {
    guard current != nil, !handedOver else { return }
    if wantsPlay { setWantsPlay(false) }
    handedOver = true
    DispatchQueue.main.async {
      Self.releaseCommands()
      MPNowPlayingInfoCenter.default().nowPlayingInfo = nil
    }
  }

  private static func releaseCommands() {
    for (command, target) in commandTargets {
      command.removeTarget(target)
      command.isEnabled = false
    }
    commandTargets = []
  }

  /// La session de la MUSIQUE (le lecteur vidéo pose la sienne, « film ») : reposée chaque fois que le son
  /// part. Jamais « mixable » : iOS ne donne « À l'écoute » (écran verrouillé, Centre de contrôle) et les
  /// commandes du système qu'à une app qui ne se mélange pas aux autres — et mpv pose `MixWithOthers` à
  /// chaque ouverture de sa sortie si on ne l'en empêche pas (`audio-exclusive`, `AudioDeck.swift`).
  static func activateSession() {
    let session = AVAudioSession.sharedInstance()
    do {
      if session.category != .playback || session.mode != .default || !session.categoryOptions.isEmpty
        || session.routeSharingPolicy != .longFormAudio {
        try session.setCategory(.playback, mode: .default, policy: .longFormAudio, options: [])
      }
      try session.setActive(true)
    } catch {
      NSLog("[octave-audio] session audio : \(error.localizedDescription)")
    }
  }

  /// AVANT de lancer ou de reprendre le son, sur la file du moteur (AVAudioSession est sûre d'un fil à
  /// l'autre) : la sortie de mpv ne démarre pas sur une session inactive. Elle l'est après une
  /// interruption (appel, autre app), ou quand une platine se tait : mpv rend la session en fermant sa
  /// sortie (`ao_audiounit`, `setActive:NO`) — ce que iOS accepte dès que plus rien ne joue (pause).
  func ensureSession() {
    Self.activateSession()
  }

  func deactivateSystem() {
    DispatchQueue.main.async {
      Self.observers.forEach { NotificationCenter.default.removeObserver($0) }
      Self.observers = []
      Self.releaseCommands()
      MPNowPlayingInfoCenter.default().nowPlayingInfo = nil
      UIApplication.shared.endReceivingRemoteControlEvents()
      try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
    }
  }

  private func registerCommands() {
    guard Self.commandTargets.isEmpty else { return }
    let center = MPRemoteCommandCenter.shared()
    let on = { (command: MPRemoteCommand, action: @escaping (MPRemoteCommandEvent) -> Void) in
      command.isEnabled = true
      let target = command.addTarget { event in
        action(event)
        return .success
      }
      Self.commandTargets.append((command, target))
    }
    on(center.playCommand) { [weak self] _ in self?.systemPlay(true) }
    on(center.pauseCommand) { [weak self] _ in self?.systemPlay(false) }
    on(center.togglePlayPauseCommand) { [weak self] _ in
      guard let self else { return }
      self.queue.async { self.systemPlayOnQueue(!self.wantsPlay) }
    }
    on(center.nextTrackCommand) { [weak self] _ in self?.queue.async { self?.sendRemote("next") } }
    on(center.previousTrackCommand) { [weak self] _ in self?.queue.async { self?.sendRemote("previous") } }
    on(center.changePlaybackPositionCommand) { [weak self] event in
      guard let change = event as? MPChangePlaybackPositionCommandEvent else { return }
      self?.queue.async { self?.seek(change.positionTime * 1000) }
    }
    // Pas de ±15 s : de la musique, pas un livre audio — l'écran verrouillé montre précédent / suivant.
    center.skipForwardCommand.isEnabled = false
    center.skipBackwardCommand.isEnabled = false
  }

  private func systemPlay(_ play: Bool) {
    queue.async { [weak self] in self?.systemPlayOnQueue(play) }
  }

  /// Une commande du système : appliquée tout de suite, puis dite au moteur Tentacle (qui tient l'intention).
  func systemPlayOnQueue(_ play: Bool) {
    if current != nil { setWantsPlay(play) }
    sendRemote(play ? "play" : "pause")
  }

  func sendRemote(_ command: String) {
    send(["type": "remote", "command": command])
  }

  func observeSession() {
    DispatchQueue.main.async { [weak self] in self?.observeSessionOnMain() }
  }

  private func observeSessionOnMain() {
    guard Self.observers.isEmpty else { return }
    let center = NotificationCenter.default
    Self.observers.append(center.addObserver(forName: AVAudioSession.interruptionNotification, object: nil, queue: nil) { [weak self] note in
      self?.queue.async { self?.handleInterruption(note) }
    })
    Self.observers.append(center.addObserver(forName: AVAudioSession.routeChangeNotification, object: nil, queue: nil) { [weak self] note in
      self?.queue.async { self?.handleRouteChange(note) }
    })
  }

  /// Appel, alarme, Siri, autre app : pause ; à la fin, reprise si le système le propose et qu'on jouait.
  private func handleInterruption(_ note: Notification) {
    guard let raw = note.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt,
          let type = AVAudioSession.InterruptionType(rawValue: raw) else { return }
    if type == .began {
      // Une interruption annoncée parce que l'app ÉTAIT SUSPENDUE (iOS la remet au retour au premier plan, en
      // retard) n'interrompt rien qui joue encore : la mettre en pause, c'était la « pause au retour dans l'app »
      // (lot « fl », 30/10). Apple : `AVAudioSessionInterruptionReasonKey` = `.appWasSuspended` (iOS 14.5),
      // `AVAudioSessionInterruptionWasSuspendedKey` avant.
      if Self.interruptionFromSuspension(note) { return }
      Self.interruptedWhilePlaying = wantsPlay
      if wantsPlay { systemPlayOnQueue(false) }
      return
    }
    let options = (note.userInfo?[AVAudioSessionInterruptionOptionKey] as? UInt).map(AVAudioSession.InterruptionOptions.init) ?? []
    if Self.interruptedWhilePlaying && options.contains(.shouldResume) {
      try? AVAudioSession.sharedInstance().setActive(true)
      systemPlayOnQueue(true)
    }
    Self.interruptedWhilePlaying = false
  }

  /// Le système dit-il cette interruption due à la suspension de l'app (rien n'a pris le son) ?
  private static func interruptionFromSuspension(_ note: Notification) -> Bool {
    if #available(iOS 14.5, *),
       let raw = note.userInfo?[AVAudioSessionInterruptionReasonKey] as? UInt,
       AVAudioSession.InterruptionReason(rawValue: raw) == .appWasSuspended {
      return true
    }
    return (note.userInfo?[AVAudioSessionInterruptionWasSuspendedKey] as? Bool) == true
  }

  /// Casque débranché, Bluetooth perdu : la musique ne passe jamais d'elle-même au haut-parleur.
  private func handleRouteChange(_ note: Notification) {
    guard let raw = note.userInfo?[AVAudioSessionRouteChangeReasonKey] as? UInt,
          AVAudioSession.RouteChangeReason(rawValue: raw) == .oldDeviceUnavailable, wantsPlay else { return }
    systemPlayOnQueue(false)
  }
}
