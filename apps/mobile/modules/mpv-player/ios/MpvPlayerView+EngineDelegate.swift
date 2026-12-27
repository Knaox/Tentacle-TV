// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/ios/MpvPlayerView.swift, révision 4faddc5f du 2026-09-12),
// publié sous Mozilla Public License 2.0. Ce fichier reste couvert par la
// MPL-2.0 (https://mozilla.org/MPL/2.0/) ; adaptation Tentacle TV.
import Foundation

/// Rappels du moteur → événements JS (contrat : `src/MpvPlayer.types.ts`). Chacun porte le numéro de l'ouverture
/// dont il parle.
extension MpvPlayerView: MpvEngineDelegate {
  private func numbered(_ event: [String: Any]) -> [String: Any] {
    event.merging(["load": engine.currentLoad]) { told, _ in told }
  }

  func engine(_ engine: MpvEngine, didLoad info: [String: Any]) {
    onLoad(numbered(info))
  }

  func engine(_ engine: MpvEngine, didUpdateTracks tracks: [[String: Any]]) {
    onTracksChanged(numbered(["tracks": tracks]))
  }

  func engine(_ engine: MpvEngine, didUpdateVideoParams params: [String: Any]) {
    onVideoParams(numbered(params))
  }

  func engine(_ engine: MpvEngine, didUpdateProgress progress: MpvProgress) {
    onProgress(numbered([
      "position": progress.position, "duration": progress.duration,
      "cacheSeconds": progress.cacheSeconds, "inputBps": progress.inputBps,
    ]))
  }

  func engine(_ engine: MpvEngine, didRestartAt position: Double) {
    onRestart(numbered(["position": position]))
  }

  func engine(_ engine: MpvEngine, didChangePause isPaused: Bool) {
    onPlaybackStateChange(["paused": isPaused])
  }

  func engine(_ engine: MpvEngine, didChangeBuffering isBuffering: Bool) {
    onBuffering(numbered(["buffering": isBuffering]))
  }

  func engine(_ engine: MpvEngine, didChangePictureInPicture isActive: Bool) {
    onPipChanged(["active": isActive])
  }

  func engine(_ engine: MpvEngine, didChangeAirPlayRoute active: Bool) {
    onAirPlayRoute(["active": active])
  }

  func engine(_ engine: MpvEngine, didFailWithError message: String, code: Int) {
    onError(numbered(["message": message, "code": code]))
  }

  func engineDidReachEnd(_ engine: MpvEngine) {
    onEnd(numbered([:]))
  }
}
