// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/ios/MPVLayerRenderer.swift, révision 4faddc5f du
// 2026-09-12), publié sous Mozilla Public License 2.0. Ce fichier reste couvert
// par la MPL-2.0 (https://mozilla.org/MPL/2.0/) ; adaptation Tentacle TV.
import AVFoundation
import Foundation
import MPVKit

/// Chargement, lecture, sauts, vitesse, réglages de synchronisation.
extension MpvRenderer {
  func load(_ stream: MpvStream) {
    awaitedLoad = stream.load
    queue.async { [weak self] in
      guard let self else { return }
      self.loadNumber = stream.load
      // Posé sur la file, pas sur le thread appelant : le gestionnaire
      // FILE_LOADED lit ces valeurs sur cette même file.
      self.pendingStream = stream
      self.wantsPause = stream.paused
      self.fileLoaded = false
      self.suspendedVideoTrack = nil
      self.decoderResetCount = 0
      self.isSeeking = false
      self.setLoading(true)
      guard let handle = self.mpv else { return }

      self.command(handle, ["stop"])
      // Une ouverture en pause ne montre pas un instant de film. L'inverse attend le fichier (FILE_LOADED) : dit trop tôt,
      // « joue » trouvait mpv encore au bout de l'ancien, et il se remettait en pause.
      if stream.paused { self.setPropertyNow(handle, "pause", "yes") }
      self.setPropertyNow(handle, "speed", String(stream.rate))
      self.setPropertyNow(handle, "start", stream.start > 0 ? String(format: "%.3f", stream.start) : "0")
      if let reserve = stream.reserve { self.setPropertyNow(handle, "cache-pause-wait", String(reserve)) }
      if let backoff = stream.seekBackoff { self.setPropertyNow(handle, "hr-seek-demuxer-offset", String(backoff)) }
      // Aucun sous-titre avant la sélection explicite de FILE_LOADED : sinon
      // mpv en choisit un lui-même et il clignote une seconde.
      self.setPropertyNow(handle, "sid", "no")
      self.setPropertyNow(handle, "aid", "auto")
      self.command(handle, ["loadfile", stream.target, "replace"])
    }
  }

  func setPaused(_ paused: Bool) {
    onQueue { [weak self] in
      guard let self else { return }
      self.wantsPause = paused
      guard let handle = self.mpv, paused || self.fileLoaded else { return }
      self.setPropertyNow(handle, "pause", paused ? "yes" : "no")
    }
  }

  /// Saut absolu, exact (`hr-seek` par défaut de mpv pour les sauts absolus).
  func seek(to seconds: Double) {
    guard mpv != nil else { return }
    let clamped = max(0, seconds)
    cachedPosition = clamped
    onQueue { [weak self] in
      guard let self, let handle = self.mpv else { return }
      self.commandSync(handle, ["seek", String(clamped), "absolute"])
    }
  }

  /// Deux réglages en cours de lecture ; `nil` ne change rien.
  func tune(reserveSeconds: Double?, seekBackoffSeconds: Double?) {
    if let reserveSeconds { setProperty("cache-pause-wait", String(reserveSeconds)) }
    if let seekBackoffSeconds { setProperty("hr-seek-demuxer-offset", String(seekBackoffSeconds)) }
  }

  func setSpeed(_ speed: Double) {
    setProperty("speed", String(speed))
  }

  func setSubtitleScale(_ scale: Double) {
    setProperty("sub-scale", String(scale))
  }

  /// Position verticale en pourcentage de la hauteur (100 = bas de l'image).
  func setSubtitlePosition(_ position: Int) {
    setProperty("sub-pos", String(position))
  }

  /// Arrière-plan : le GPU est interdit, on coupe le décodage vidéo et l'audio
  /// continue ; au retour, la piste mise de côté est rétablie et mpv recale
  /// l'image sur le son (les sessions VideoToolbox sont recréées au passage).
  func setVideoEnabled(_ enabled: Bool) {
    onQueue { [weak self] in
      guard let self, let handle = self.mpv else { return }
      if enabled {
        guard let suspended = self.suspendedVideoTrack else { return }
        self.suspendedVideoTrack = nil
        self.setPropertyNow(handle, "vid", suspended)
      } else {
        guard let current = self.getStringProperty(handle, "vid"), current != "no", current != "auto" else { return }
        self.suspendedVideoTrack = current
        self.setPropertyNow(handle, "vid", "no")
      }
    }
  }

  /// La couche de sous-titres non composités (simulateur) suit la couche vidéo.
  func syncSubtitleLayerFrame() {
    guard let subtitleLayer = displayLayer.sublayers?.last else { return }
    subtitleLayer.contentsGravity = .resizeAspect
    #if targetEnvironment(simulator)
    subtitleLayer.frame = displayLayer.bounds
    #endif
  }
}

/// La couche vidéo d'un mpv qui s'éteint, tenue jusqu'à ce qu'il soit détruit. Une BOÎTE, vidée sur le fil principal et nulle
/// part ailleurs : les blocs qui l'éteignent tiennent la boîte, et le dernier à finir n'est pas toujours celui du principal —
/// tenue par eux, la couche mourrait parfois sur un fil de fond.
final class KeptLayer {
  var layer: AVSampleBufferDisplayLayer?
  init(_ layer: AVSampleBufferDisplayLayer) { self.layer = layer }
}
