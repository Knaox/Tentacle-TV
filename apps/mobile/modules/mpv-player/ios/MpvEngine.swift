// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/ios/PlayerEngine.swift, révision 4faddc5f du 2026-09-12),
// publié sous Mozilla Public License 2.0. Ce fichier reste couvert par la
// MPL-2.0 (https://mozilla.org/MPL/2.0/) ; adaptation Tentacle TV : iOS seul,
// arrière-plan audio, route AirPlay, commentaires en français.
import AVFoundation
import CoreMedia
import MediaPlayer
import UIKit

/// Ce que le moteur remonte à la vue hôte. Thread principal.
protocol MpvEngineDelegate: AnyObject {
  func engine(_ engine: MpvEngine, didLoad info: [String: Any])
  func engine(_ engine: MpvEngine, didUpdateTracks tracks: [[String: Any]])
  func engine(_ engine: MpvEngine, didUpdateVideoParams params: [String: Any])
  func engine(_ engine: MpvEngine, didUpdateProgress progress: MpvProgress)
  /// L'image est là : la première d'un fichier, ou celle d'un saut.
  func engine(_ engine: MpvEngine, didRestartAt position: Double)
  /// mpv s'est arrêté ou a repris de lui-même : ce n'est l'écho d'aucun ordre.
  func engine(_ engine: MpvEngine, didPauseByItself isPaused: Bool)
  /// Un geste de l'écran verrouillé, du casque, de l'image dans l'image : le moteur Tentacle en décide.
  func engine(_ engine: MpvEngine, didReceive command: [String: Any])
  /// Un appel, une autre app, un casque retiré : le film s'est tu, le moteur Tentacle décide s'il reprendra.
  func engine(_ engine: MpvEngine, didHearSound fact: [String: Any])
  func engine(_ engine: MpvEngine, didShow shown: Bool)
  func engine(_ engine: MpvEngine, didChangeBuffering isBuffering: Bool)
  func engine(_ engine: MpvEngine, didChangePictureInPicture isActive: Bool)
  func engine(_ engine: MpvEngine, didChangeAirPlayRoute active: Bool)
  func engine(_ engine: MpvEngine, didFailWithError message: String, code: Int)
  func engineDidReachEnd(_ engine: MpvEngine)
}

/// Le moteur sans interface : il possède la couche d'affichage, le rendu
/// libmpv, l'image dans l'image, Now Playing et la session audio. La vue hôte
/// ne fait que poser `displayLayer` dans sa hiérarchie et suivre sa taille.
final class MpvEngine: NSObject {
  weak var delegate: MpvEngineDelegate?

  let displayLayer = AVSampleBufferDisplayLayer()
  let renderer: MpvRenderer
  let pipController: PiPController
  let nowPlaying = MpvNowPlayingManager.shared

  private(set) var stream: MpvStream?
  /// L'ouverture dont parle tout ce que dit ce lecteur.
  var currentLoad: Int { stream?.load ?? 0 }
  var cachedPosition: Double = 0
  var cachedDuration: Double = 0
  var intendedPlayState = false
  var isShutDown = false
  var airPlayActive = false
  /// Ce que l'écran du téléphone faisait avant que le film ne le tienne allumé.
  private var idleTimerBefore: Bool?
  private var subtitleScale = 1.0
  private var subtitlePosition = 100
  /// Image dans l'image en cours d'ouverture ou active : la vidéo reste
  /// décodée quand l'app passe à l'arrière-plan.
  var pipEngaged = false

  /// Les moteurs qui tiennent la session audio (thread principal) — voir
  /// `releaseAudioSession`.
  static var audioSessionHolders = Set<ObjectIdentifier>()
  static let deactivationRetries = 3

  override init() {
    displayLayer.videoGravity = .resizeAspect
    if #available(iOS 17.0, *) {
      // Le HDR passe par la couche : sans ce drapeau, iOS tone-mappe en SDR.
      displayLayer.wantsExtendedDynamicRangeContent = true
    }
    displayLayer.backgroundColor = UIColor.black.cgColor
    renderer = MpvRenderer(displayLayer: displayLayer)
    pipController = PiPController(sampleBufferDisplayLayer: displayLayer)
    super.init()
    renderer.delegate = self
    pipController.delegate = self
    observeSystemNotifications()
  }

  /// Ouvre un flux ; il remplace celui d'avant. mpv naît avec le premier : ses options viennent du moteur Tentacle.
  func open(_ next: MpvStream) {
    guard !isShutDown else { return }
    stream = next
    cachedPosition = next.start
    cachedDuration = 0
    if !renderer.isRunning {
      do {
        try renderer.start(options: next.options)
      } catch {
        MpvLogger.shared.log("démarrage du rendu impossible : \(error)", type: "Error")
        delegate?.engine(self, didFailWithError: "démarrage du rendu impossible", code: 0)
        return
      }
    }
    pipController.setAutoStartEnabled(true)
    nowPlaying.setMetadata(for: self, title: next.title, artist: next.subtitleLine, artworkUrl: next.posterUrl)
    setSubtitles()
    renderer.load(next)
    setPaused(next.paused)
  }

  // MARK: - Transport

  func setPaused(_ paused: Bool) {
    // Démonté : un ordre qui arrive après ne doit rien rallumer — ni session audio, ni commandes de l'écran verrouillé.
    guard !isShutDown else { return }
    intendedPlayState = !paused
    if !paused {
      configureAudioSession()
      setupRemoteCommands()
    }
    renderer.setPaused(paused)
    pipController.setPlaybackRate(paused ? 0.0 : 1.0)
    pipController.updatePlaybackState()
  }

  func seek(to position: Double) {
    cachedPosition = max(0, position)
    syncNowPlaying(isPlaying: intendedPlayState)
    renderer.seek(to: cachedPosition)
  }

  func setSpeed(_ speed: Double) {
    renderer.setSpeed(speed)
  }

  /// La taille et la place des sous-titres. mpv peut ne pas être né : elles sont reposées à son premier flux.
  func setSubtitles(scale: Double? = nil, position: Int? = nil) {
    if let scale { subtitleScale = scale }
    if let position { subtitlePosition = position }
    renderer.setSubtitleScale(subtitleScale)
    renderer.setSubtitlePosition(subtitlePosition)
  }

  /// L'écran du téléphone reste allumé, ou retrouve ce qu'il faisait avant le film.
  func setAwake(_ on: Bool) {
    let app = UIApplication.shared
    if on {
      if idleTimerBefore == nil { idleTimerBefore = app.isIdleTimerDisabled }
      app.isIdleTimerDisabled = true
    } else if let before = idleTimerBefore {
      app.isIdleTimerDisabled = before
      idleTimerBefore = nil
    }
  }

  /// Démontage complet, idempotent : image dans l'image (désarmée PUIS
  /// fermée) → couche → écran verrouillé → rendu → session audio.
  ///
  /// Appelé par l'app au moment de quitter le lecteur (`release`), et en filet
  /// quand la vue quitte l'arbre ou meurt. Tant qu'il n'avait lieu qu'au
  /// `deinit`, un moteur qui survivait à son écran gardait tout : le PiP
  /// automatique armé (il s'ouvrait en passant sur une notification), les
  /// commandes de l'écran verrouillé, la session audio active — iOS croyait
  /// l'app encore en lecture. La session n'est rendue qu'une fois mpv détruit :
  /// avant, sa sortie audio tournait encore et iOS refusait la désactivation
  /// (échec que le `try?` d'alors avalait).
  func shutdown() {
    guard !isShutDown else { return }
    isShutDown = true
    intendedPlayState = false
    MpvLogger.shared.log("moteur démonté", type: "Info")
    if Thread.isMainThread { setAwake(false) }
    pipController.setAutoStartEnabled(false)
    pipController.stopPictureInPicture()
    displayLayer.removeFromSuperlayer()
    nowPlaying.cleanupRemoteCommands(for: self)
    nowPlaying.clear(for: self)
    NotificationCenter.default.removeObserver(self)
    // La complétion ne capture pas `self` : `shutdown` tourne aussi depuis `deinit`.
    let holder = ObjectIdentifier(self)
    renderer.stop { MpvEngine.releaseAudioSession(holder: holder) }
  }

  deinit {
    shutdown()
  }

  /// L'image dans l'image automatique ne vaut que pour une vue À L'ÉCRAN : une
  /// vue sortie de la fenêtre (écran quitté, en cours de démontage) la désarme.
  func setOnScreen(_ onScreen: Bool) {
    guard !isShutDown, !pipEngaged else { return }
    pipController.setAutoStartEnabled(onScreen && stream != nil)
  }

  // MARK: - Now Playing

  func syncNowPlaying(isPlaying: Bool) {
    guard !isShutDown else { return }
    nowPlaying.updatePlayback(for: self, position: cachedPosition, duration: cachedDuration, isPlaying: isPlaying)
  }

  func syncSubtitleLayerFrame() {
    renderer.syncSubtitleLayerFrame()
  }
}
