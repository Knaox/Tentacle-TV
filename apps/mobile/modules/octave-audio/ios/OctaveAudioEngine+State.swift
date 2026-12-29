import Foundation

/// Ce que les platines disent, l'horloge (250 ms, 30 ms pendant un fondu ; seulement quand le son doit avancer) et
/// l'état rapporté au moteur Tentacle (à son rythme : `OctaveAudioEngine+Pace.swift`).
extension OctaveAudioEngine: AudioDeckDelegate {
  // MARK: - Évènements des platines

  func deckDidRestart(_ deck: AudioDeck) {
    guard deck === frontDeck else { return }
    pendingPositionMs = nil
    emitState()
  }

  func deck(_ deck: AudioDeck, didChangeCache paused: Bool) {
    guard deck === frontDeck else { return }
    stalled = paused
    emitState()
  }

  func deck(_ deck: AudioDeck, didReachEnd eof: Bool) {
    guard eof, deck === frontDeck, current != nil, fade == nil else { return }
    // Un fondu prévu qui n'a pas pu commencer (durée inconnue, titre trop court) : on passe net au suivant.
    if nextPreloaded { return beginFade(lengthMs: 0) }
    if nextAppended { return }
    ended = true
    emitState()
  }

  func deck(_ deck: AudioDeck, didMoveTo playlistIndex: Int64) {
    guard deck === frontDeck, playlistIndex >= 1, nextAppended, let arriving = next else { return }
    let told = advanced(to: arriving, atEnd: true)
    current = arriving
    next = nil
    nextAppended = false
    playedMs = nil
    playedDurationMs = nil
    frontDeck.dropBefore(playlistIndex)
    applyGains()
    publishMeta()
    send(told)
    emitState()
  }

  /// L'enchaînement, dit au moteur. Après une fin : où le titre d'avant s'est tu, et sa durée — un flux rompu finit lui aussi,
  /// et le moteur le reprendra (`octave/player/recovery.rs`).
  func advanced(to arriving: LoadedTrack, atEnd: Bool) -> [String: Any] {
    var told: [String: Any] = ["type": "advanced", "fromKey": current?.key ?? NSNull(), "toKey": arriving.key]
    if atEnd, let playedMs {
      told["fromMs"] = playedMs
      told["fromDurationMs"] = playedDurationMs ?? current?.durationMs ?? NSNull()
    }
    return told
  }

  func deck(_ deck: AudioDeck, didFail message: String) {
    if deck === frontDeck, current != nil, fade == nil {
      // Un flux direct refusé, une trame illisible, un serveur parti : le moteur sait quoi tenter.
      fail(message)
    } else if deck === backDeck, nextPreloaded, let pending = next {
      // Le suivant ne s'ouvre pas : le moteur lui cherche une autre source (`swapSource`). S'il n'en a pas, il le relancera
      // à la fin de ce titre.
      nextPreloaded = false
      send(["type": "needSource", "trackKey": pending.key])
    }
  }

  // MARK: - Horloge et état

  /// Allume, règle ou éteint l'horloge selon l'état (appelée à chaque état rapporté : une pause, une fin, une
  /// erreur l'arrêtent ; une reprise, un saut, une reprise après coupure la relancent).
  func ensureTicker() {
    guard needsTicker else { return stopTicker() }
    let interval = fade != nil ? 0.03 : 0.25
    if ticker != nil && interval == tickInterval { return }
    stopTicker()
    tickInterval = interval
    let timer = DispatchSource.makeTimerSource(queue: queue)
    timer.schedule(deadline: .now() + interval, repeating: interval, leeway: .milliseconds(5))
    timer.setEventHandler { [weak self] in self?.tick() }
    timer.resume()
    ticker = timer
  }

  func stopTicker() {
    ticker?.cancel()
    ticker = nil
  }

  private func tick() {
    guard current != nil, needsTicker else { return stopTicker() }
    if fade == nil, wantsPlay, !stalled, pendingPositionMs == nil, frontDeck.restarted {
      playedMs = frontDeck.positionMs
      if let duration = frontDeck.durationMs { playedDurationMs = duration }
    }
    if fade != nil {
      stepFade(byMs: tickInterval * 1000)
    } else if let next, nextPreloaded, wantsPlay, !stalled, pendingPositionMs == nil {
      let duration = frontDeck.durationMs ?? current?.durationMs
      if let duration, duration > 0, frontDeck.positionMs >= duration - next.crossfadeMs {
        beginFade(lengthMs: next.crossfadeMs)
      }
    }
    paceState()
  }

  func status() -> String {
    guard current != nil else { return "idle" }
    if error != nil { return "error" }
    if ended { return "ended" }
    if pendingPositionMs != nil && !frontDeck.restarted { return wantsPlay ? "loading" : "paused" }
    if stalled && wantsPlay { return "buffering" }
    return wantsPlay ? "playing" : "paused"
  }

  /// Un titre qui s'est tu garde sa dernière position jouée : sa platine peut l'avoir oubliée.
  func positionMs() -> Double {
    if ended || error != nil, let playedMs { return playedMs }
    return pendingPositionMs ?? frontDeck.positionMs
  }

  /// L'état, tel que le moteur le lit (`OctaveEngineState`) ; la position part aussi à la page, app devant.
  func emitState() {
    lastStateAt = Date()
    let duration = frontDeck.durationMs ?? current?.durationMs
    let status = status()
    let position = positionMs()
    sentMark = markOf(status: status, durationMs: duration)
    sentPositionMs = position
    let state: [String: Any] = [
      "status": status, "trackKey": current?.key ?? NSNull(), "positionMs": position,
      "durationMs": duration ?? NSNull(), "volume": volume, "muted": muted,
    ]
    // Une fin, une erreur ne se disent qu'une fois : le moteur y répond (la suite, une reprise), et sa réponse est en route.
    let over = ended || error != nil
    if !over || !overTold { send(["type": "state", "state": state]) }
    overTold = over
    if !inBackground {
      showPosition?(["positionMs": position, "durationMs": duration ?? NSNull(), "running": status == "playing"])
    }
    publishPlayback(status: status, positionMs: position, durationMs: duration)
    ensureTicker()
  }

  func send(_ event: [String: Any]) {
    EngineLink.report(event)
  }
}
