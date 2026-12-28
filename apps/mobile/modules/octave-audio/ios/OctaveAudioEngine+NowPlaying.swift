import AVFoundation
import MediaPlayer
import UIKit

/// L'ÉCRAN VERROUILLÉ et le Centre de contrôle : le titre, sa pochette, où il en est. Rien n'y est publié tant qu'une
/// vidéo les tient (`handedOver`).
extension OctaveAudioEngine {
  private static var artworkTask: URLSessionDataTask?
  private static var artwork: (url: String, image: MPMediaItemArtwork)?
  /// La pochette du titre devant, si elle est déjà lue.
  func currentCover() -> UIImage? {
    guard let artwork = Self.artwork, artwork.url == current?.meta?.artworkUrl else { return nil }
    return artwork.image.image(at: artwork.image.bounds.size)
  }

  /// Le titre qui passe devant : titre, artiste, album, et la pochette (chargée à part).
  func publishMeta() {
    guard !handedOver, let meta = current?.meta else { return }
    let artworkUrl = meta.artworkUrl
    DispatchQueue.main.async {
      var info = MPNowPlayingInfoCenter.default().nowPlayingInfo ?? [:]
      info[MPMediaItemPropertyTitle] = meta.title
      info[MPMediaItemPropertyArtist] = meta.artist
      info[MPMediaItemPropertyAlbumTitle] = meta.album
      info[MPNowPlayingInfoPropertyMediaType] = MPNowPlayingInfoMediaType.audio.rawValue
      if let artwork = Self.artwork, artwork.url == artworkUrl {
        info[MPMediaItemPropertyArtwork] = artwork.image
      } else {
        info[MPMediaItemPropertyArtwork] = nil
      }
      MPNowPlayingInfoCenter.default().nowPlayingInfo = info
    }
    if let artworkUrl, Self.artwork?.url != artworkUrl { loadArtwork(artworkUrl) }
  }

  private func loadArtwork(_ address: String) {
    Self.artworkTask?.cancel()
    guard let url = URL(string: address) else { return }
    // Aucun en-tête : l'adresse d'une pochette du serveur porte déjà ce qu'il lui faut.
    Self.artworkTask = URLSession.shared.dataTask(with: url) { [weak self] data, _, _ in
      guard let data, let image = UIImage(data: data) else { return }
      let artwork = MPMediaItemArtwork(boundsSize: image.size) { _ in image }
      DispatchQueue.main.async {
        Self.artwork = (address, artwork)
        self?.queue.async {
          self?.publishMeta()
          self?.tellWidgetsCover()
        }
      }
    }
    Self.artworkTask?.resume()
  }

  /// Position, durée, vitesse : le système EXTRAPOLE entre deux publications. On republie quand l'état change
  /// ou quand la position réelle s'écarte de ce qu'il croit (saut, titre suivant, fondu) — pas quatre fois par seconde.
  func publishPlayback(status: String, positionMs: Double, durationMs: Double?) {
    guard current != nil, !handedOver else { return }
    let now = Date()
    let rate = status == "playing" ? 1.0 : 0.0
    let expected = Self.published.position + (Self.published.rate * now.timeIntervalSince(Self.published.at) * 1000)
    let key = current?.key ?? ""
    let drifted = abs(expected - positionMs) > 1_000
    guard status != lastPublishedStatus || key != Self.published.key || drifted else { return }
    lastPublishedStatus = status
    Self.published = (key, positionMs, rate, now)
    DispatchQueue.main.async {
      var info = MPNowPlayingInfoCenter.default().nowPlayingInfo ?? [:]
      info[MPNowPlayingInfoPropertyElapsedPlaybackTime] = positionMs / 1000
      info[MPNowPlayingInfoPropertyPlaybackRate] = rate
      if let durationMs { info[MPMediaItemPropertyPlaybackDuration] = durationMs / 1000 }
      MPNowPlayingInfoCenter.default().nowPlayingInfo = info
      MPNowPlayingInfoCenter.default().playbackState = rate > 0 ? .playing : .paused
    }
  }

  /// La dernière publication : le titre, la position, la vitesse et l'instant (pour l'extrapolation).
  private static var published: (key: String, position: Double, rate: Double, at: Date) = ("", 0, 0, .distantPast)

  func clearNowPlaying() {
    lastPublishedStatus = ""
    Self.published = ("", 0, 0, .distantPast)
    DispatchQueue.main.async { MPNowPlayingInfoCenter.default().nowPlayingInfo = nil }
  }

  #if DEBUG
  /// Bancs : l'écran verrouillé tel que publié, et les commandes du système allumées.
  func debugSnapshot() -> [String: Any] {
    var out: [String: Any] = [:]
    DispatchQueue.main.sync {
      let info = MPNowPlayingInfoCenter.default().nowPlayingInfo ?? [:]
      out["title"] = info[MPMediaItemPropertyTitle] ?? NSNull()
      out["artist"] = info[MPMediaItemPropertyArtist] ?? NSNull()
      out["album"] = info[MPMediaItemPropertyAlbumTitle] ?? NSNull()
      out["duration"] = info[MPMediaItemPropertyPlaybackDuration] ?? NSNull()
      out["elapsed"] = info[MPNowPlayingInfoPropertyElapsedPlaybackTime] ?? NSNull()
      out["rate"] = info[MPNowPlayingInfoPropertyPlaybackRate] ?? NSNull()
      out["artwork"] = info[MPMediaItemPropertyArtwork] != nil
      let center = MPRemoteCommandCenter.shared()
      out["commands"] = [
        "play": center.playCommand.isEnabled, "pause": center.pauseCommand.isEnabled,
        "next": center.nextTrackCommand.isEnabled, "previous": center.previousTrackCommand.isEnabled,
        "seek": center.changePlaybackPositionCommand.isEnabled,
      ]
      let session = AVAudioSession.sharedInstance()
      out["category"] = session.category.rawValue
      out["mode"] = session.mode.rawValue
      out["mixable"] = session.categoryOptions.contains(.mixWithOthers)
      out["longFormAudio"] = session.routeSharingPolicy == .longFormAudio
    }
    out["decks"] = decks.map {
      ["active": $0.isActive, "paused": $0.isPaused, "positionMs": $0.positionMs,
       "path": String(($0.debugPath ?? "").prefix(80)), "output": $0.debugOutput ?? NSNull(), "bareHeaders": $0.debugBareHeaders] as [String: Any]
    }
    out["front"] = front
    out["fading"] = fade != nil
    return out
  }
  #endif
}

// MARK: - Niveau de sortie

extension OctaveAudioEngine {
  /// Le niveau entendu (dBFS), ou rien : la mesure à la sortie des platines, il y a la latence de la route.
  func outputLevel() -> Double? {
    let db = octave_output_level_db(AVAudioSession.sharedInstance().outputLatency)
    return db.isNaN ? nil : (db * 100).rounded() / 100
  }
}
