import Foundation

/// Le son d'Octave sur iOS (`../README.md`). Il EXÉCUTE ce que le moteur Tentacle décide — le titre courant, le
/// suivant, la durée du fondu — sur deux platines mpv, et publie ce que le système affiche. Tout se passe sur
/// `queue` ; les ordres y arrivent par `EngineLink`.
final class OctaveAudioEngine {
  static let shared = OctaveAudioEngine()

  let queue = DispatchQueue(label: "tentacle.octave.audio", qos: .userInitiated)
  /// La position pour la page (posé par le module), quand l'app est devant : rien d'autre ne va au JavaScript.
  var showPosition: (([String: Any]) -> Void)?

  private(set) var decks: [AudioDeck] = []
  var front = 0
  var frontDeck: AudioDeck { decks[front] }
  var backDeck: AudioDeck { decks[1 - front] }

  var started = false
  /// Une vidéo tient l'écran verrouillé et les touches média : la musique se tait et n'y touche plus jusqu'au prochain
  /// « Lecture » (`handOver`).
  var handedOver = false
  /// Les en-têtes posés sur les platines : ceux du serveur, pour ses adresses seulement.
  var headers: [String: String] = [:]
  var volume = 1.0
  /// Le même, en gain linéaire (la courbe du volume est au moteur).
  var volumeGain = 1.0
  var muted = false

  var current: LoadedTrack?
  var next: LoadedTrack?
  /// Enchaînement sans blanc : le suivant est dans la liste de la platine devant.
  var nextAppended = false
  /// Fondu : le suivant est ouvert, en pause, sur la platine arrière.
  var nextPreloaded = false
  var fade: FadeState?
  var wantsPlay = false
  /// Le dernier « Lecture » reçu (`OctaveAudioEngine+Interruption.swift`).
  var playAskedAt = Date.distantPast
  var stalled = false
  var ended = false
  var error: String?
  /// La fin ou l'erreur en cours est déjà dite au moteur.
  var overTold = false
  /// La position demandée tant que le son n'a pas redémarré (ouverture, saut).
  var pendingPositionMs: Double?
  /// Où le titre devant en était au dernier battement : ce qu'on en dit s'il s'arrête (la platine, elle, ne le sait plus).
  var playedMs: Double?
  /// La durée réelle du titre devant, relevée pendant qu'il joue (après un enchaînement, la platine dit déjà celle du suivant).
  var playedDurationMs: Double?
  var ticker: DispatchSourceTimer?
  var tickInterval = 0.25
  var lastStateAt = Date.distantPast
  var lastPublishedStatus = ""
  /// L'application derrière : la position se dit plus rarement (`OctaveAudioEngine+Pace.swift`).
  var inBackground = false
  /// Le rythme des états, app devant et derrière (s), donné par le moteur en s'attachant.
  var stateEvery = 0.0
  var stateBehindEvery = 0.0
  /// Le téléphone verrouillé (ses fichiers protégés sont fermés) : aucune autre app ne peut alors se mettre à jouer.
  var locked = false
  /// Ce que le moteur Tentacle sait déjà : l'état hors position, et la position, du dernier envoi.
  var sentMark: StateMark?
  var sentPositionMs: Double?

  private init() {
    decks = [AudioDeck(queue: queue), AudioDeck(queue: queue)]
    decks.forEach { $0.delegate = self }
    observeAppState()
  }

  // MARK: - Les ordres du moteur Tentacle (`OctaveEngineCommand`)

  func obey(_ command: [String: Any]) {
    let number = { (name: String) in (command[name] as? NSNumber)?.doubleValue }
    switch command["command"] as? String {
    case "play": play(command)
    case "setNext": setNext(LoadedTrack(command))
    case "pause": setWantsPlay(false)
    case "resume": setWantsPlay(true)
    case "handOver": handOver()
    case "stop": shutdown()
    case "seek": seek(number("positionMs") ?? 0, in: command["trackKey"] as? String)
    case "setVolume": setVolume(number("volume") ?? 1, gain: number("gain") ?? 1)
    case "setMuted": muted = command["muted"] as? Bool ?? false; applyGains()
    case "swapSource": swapSource(command)
    case "configure":
      stateEvery = (number("stateEveryMs") ?? 0) / 1000
      stateBehindEvery = (number("stateBehindEveryMs") ?? 0) / 1000
      AudioDeck.limits = AudioLimits(command)
    default: break
    }
  }

  private func setVolume(_ value: Double, gain: Double) {
    volume = min(1, max(0, value))
    volumeGain = min(1, max(0, gain))
    applyGains()
  }

  /// Les platines naissent au premier titre, et survivent à l'arrêt : y revenir ne recrée rien.
  private func ensureStarted(for source: AudioSource) {
    decks.forEach { $0.start(headers: headers) }
    if !source.headers.isEmpty && source.headers != headers {
      headers = source.headers
      decks.forEach { $0.setHeaders(headers) }
    }
    if !started {
      started = true
      observeSession()
    }
    takeSystem()
  }

  /// La musique s'arrête : les sorties se ferment, la session est rendue, l'écran verrouillé se vide.
  private func shutdown() {
    stopAll()
    front = 0
    if started { deactivateSystem() }
    started = false
    handedOver = false
    emitState()
  }

  private func play(_ command: [String: Any]) {
    guard let loaded = LoadedTrack(command) else { return }
    guard loaded.source.isReadable else { return fail("source illisible") }
    ensureStarted(for: loaded.source)
    let startMs = (command["startMs"] as? NSNumber)?.doubleValue ?? 0
    cancelFade()
    // La platine arrière est GARÉE (sortie gardée ouverte), jamais arrêtée sous le titre qui part.
    backDeck.park()
    next = nil
    nextAppended = false
    nextPreloaded = false
    current = loaded
    ended = false
    error = nil
    stalled = false
    wantsPlay = true
    playAskedAt = Date()
    playedMs = nil
    playedDurationMs = nil
    pendingPositionMs = startMs
    ensureSession()
    frontDeck.load(loaded.source.url, startMs: startMs, paused: false, bare: loaded.source.bare)
    applyGains()
    publishMeta()
    emitState()
    ensureTicker()
  }

  func setNext(_ loaded: LoadedTrack?) {
    if nextAppended { frontDeck.clearAfterCurrent() }
    if nextPreloaded { backDeck.park() }
    nextAppended = false
    nextPreloaded = false
    guard current != nil, let loaded, loaded.source.isReadable else {
      next = nil
      return
    }
    ensureStarted(for: loaded.source)
    next = loaded
    // Un flux DIRECT ne s'ajoute jamais à la liste (son préchargement partirait avec le jeton du serveur) :
    // il s'ouvre sur la platine arrière et passe devant, net, à la fin du courant (`beginFade(lengthMs: 0)`).
    if loaded.opensOnBackDeck {
      // Pendant un fondu, la platine arrière est celle qui s'éteint : le suivant s'ouvrira à sa fin.
      if fade == nil { preloadNext() }
    } else {
      frontDeck.append(loaded.source.url)
      nextAppended = true
    }
  }

  func preloadNext() {
    guard let next, next.opensOnBackDeck else { return }
    backDeck.load(next.source.url, startMs: 0, paused: true, bare: next.source.bare)
    backDeck.setGain(0)
    nextPreloaded = true
  }

  private func swapSource(_ command: [String: Any]) {
    guard let key = command["trackKey"] as? String, let source = AudioSource(command["source"]), source.isReadable else { return }
    if let playing = current, playing.key == key {
      ensureStarted(for: source)
      let position = positionMs()
      current = LoadedTrack(playing, source: source)
      pendingPositionMs = position
      error = nil
      if nextAppended { nextAppended = false }
      frontDeck.load(source.url, startMs: position, paused: !wantsPlay, bare: source.bare)
      if let next, !next.opensOnBackDeck { setNext(next) }
      applyGains()
    } else if let pending = next, pending.key == key {
      setNext(LoadedTrack(pending, source: source))
    } else {
      return
    }
    send(["type": "swapped", "trackKey": key, "origin": source.origin])
  }

  func setWantsPlay(_ play: Bool) {
    guard current != nil else { return }
    if play {
      playAskedAt = Date()
      takeSystem()
      ensureSession()
    }
    wantsPlay = play
    frontDeck.setPaused(!play)
    if fade != nil { backDeck.setPaused(!play) }
    emitState()
    ensureTicker()
  }

  /// `key` : le titre où l'on va. Pendant un fondu, l'autre s'efface : le sortant reste seul si c'est lui, le fondu se rejouera.
  func seek(_ ms: Double, in key: String?) {
    guard let playing = current else { return }
    if let fade, !fade.passedMid, key == nil || key == playing.key { undoFade() } else { finishFadeNow() }
    ended = false
    playedMs = nil
    pendingPositionMs = max(0, ms)
    frontDeck.seek(ms)
    emitState()
  }

  func stopAll() {
    cancelFade()
    decks.forEach { $0.stop() }
    current = nil
    next = nil
    nextAppended = false
    nextPreloaded = false
    wantsPlay = false
    ended = false
    error = nil
    stalled = false
    pendingPositionMs = nil
    stopTicker()
    clearNowPlaying()
  }

  func fail(_ message: String) {
    error = message
    emitState()
  }

  // MARK: - Gains

  func baseGain(_ loaded: LoadedTrack?) -> Double {
    guard let loaded, !muted else { return 0 }
    return volumeGain * loaded.source.gain
  }

  func applyGains() {
    if let fade { return applyFade(fade) }
    frontDeck.setGain(baseGain(current))
    if nextPreloaded { backDeck.setGain(0) }
  }
}
