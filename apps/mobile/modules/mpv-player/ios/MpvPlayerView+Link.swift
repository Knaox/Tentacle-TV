// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/ios/MpvPlayerView.swift, révision 4faddc5f du 2026-09-12),
// publié sous Mozilla Public License 2.0. Ce fichier reste couvert par la
// MPL-2.0 (https://mozilla.org/MPL/2.0/) ; adaptation Tentacle TV.
import Foundation

/// Les ordres du moteur Tentacle (`PlayerNativeOrder`), exécutés tels quels.
extension MpvPlayerView {
  func obey(_ order: [String: Any]) {
    let number = { (key: String) in (order[key] as? NSNumber)?.doubleValue }
    let renderer = engine.renderer
    switch order["kind"] as? String {
    case "open": if let stream = MpvStream(order) { engine.open(stream) }
    case "paused": engine.setPaused(order["paused"] as? Bool ?? true)
    case "seek": if let seconds = number("seconds") { engine.seek(to: seconds) }
    case "audio": if let id = number("id") { renderer.setAudioTrack(Int(id)) }
    case "subtitle": renderer.setSubtitleTrack(number("id").map { Int($0) })
    case "addSubtitle": if let url = order["url"] as? String { renderer.addSubtitle(url: url) }
    case "rate": if let rate = number("rate") { engine.setSpeed(rate) }
    case "tune": renderer.tune(reserveSeconds: number("reserveSeconds"), seekBackoffSeconds: number("seekBackoffSeconds"))
    case "checkStream":
      let load = engine.currentLoad
      renderer.checkStream { [weak self] told in
        DispatchQueue.main.async { self?.tell("checked", told.merging(["load": load]) { _, new in new }) }
      }
    case "awake": engine.setAwake(order["on"] as? Bool ?? false)
    default: break
    }
  }

  private func tell(_ kind: String, _ fields: [String: Any] = [:]) {
    link?.report(fields.merging(["kind": kind]) { _, new in new })
  }

  /// Un fait d'une ouverture : il porte son numéro.
  private func tellOfThisLoad(_ kind: String, _ fields: [String: Any] = [:]) {
    tell(kind, fields.merging(["load": engine.currentLoad]) { _, new in new })
  }
}

/// Ce que fait mpv, redit au moteur Tentacle dans ses mots (`PlayerNativeNews`). L'app n'apprend que la forme de l'image,
/// l'image dans l'image et AirPlay.
extension MpvPlayerView: MpvEngineDelegate {
  func engine(_ engine: MpvEngine, didLoad info: [String: Any]) {
    let (width, height) = (info["width"] as? Int ?? 0, info["height"] as? Int ?? 0)
    tellOfThisLoad("loaded", [
      "duration": info["duration"] as? Double ?? 0, "width": width, "tracks": info["tracks"] as? [[String: Any]] ?? [],
    ])
    if width > 0, height > 0 { onPicture(["width": width, "height": height]) }
  }

  func engine(_ engine: MpvEngine, didUpdateTracks tracks: [[String: Any]]) {
    tellOfThisLoad("tracks", ["tracks": tracks])
  }

  func engine(_ engine: MpvEngine, didUpdateVideoParams params: [String: Any]) {
    if let width = params["width"] as? Int, let height = params["height"] as? Int, width > 0, height > 0 {
      onPicture(["width": width, "height": height])
    }
  }

  func engine(_ engine: MpvEngine, didUpdateProgress progress: MpvProgress) {
    tellOfThisLoad("progress", [
      "position": progress.position, "duration": progress.duration,
      "cacheSeconds": progress.cacheSeconds, "inputBps": progress.inputBps,
    ])
  }

  func engine(_ engine: MpvEngine, didRestartAt position: Double) {
    tellOfThisLoad("restart", ["position": position])
  }

  func engine(_ engine: MpvEngine, didPauseByItself isPaused: Bool) {
    tell("paused", ["paused": isPaused])
  }

  func engine(_ engine: MpvEngine, didReceive command: [String: Any]) {
    tell("remote", ["command": command])
  }

  func engine(_ engine: MpvEngine, didHearSound fact: [String: Any]) {
    tell("sound", ["fact": fact])
  }

  func engine(_ engine: MpvEngine, didShow shown: Bool) {
    tell("shown", ["shown": shown])
  }

  func engine(_ engine: MpvEngine, didChangeBuffering isBuffering: Bool) {
    tellOfThisLoad("buffering", ["buffering": isBuffering])
  }

  func engine(_ engine: MpvEngine, didFailWithError message: String, code: Int) {
    tellOfThisLoad("failed", ["code": code])
  }

  func engineDidReachEnd(_ engine: MpvEngine) {
    tellOfThisLoad("ended")
  }

  func engine(_ engine: MpvEngine, didChangePictureInPicture isActive: Bool) {
    onPipChanged(["active": isActive])
  }

  func engine(_ engine: MpvEngine, didChangeAirPlayRoute active: Bool) {
    onAirPlayRoute(["active": active])
  }
}
