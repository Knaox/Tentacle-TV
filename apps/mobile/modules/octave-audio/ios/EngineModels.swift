import Foundation

/// Ce que le moteur envoie d'un titre (`OctaveEngineCommand`) : seulement les champs dont le natif a besoin.

/// Ce que le système affiche (`source.meta`, écrit par le moteur : `core/…/octave/player/host_sources.rs`).
struct TrackMeta {
  let title: String
  let artist: String?
  let album: String?
  /// Une adresse prête à lire (le jeton n'y est que vers le serveur), ou le fichier d'une pochette gardée.
  let artworkUrl: String?

  init?(_ raw: Any?) {
    guard let dict = raw as? [String: Any], let title = dict["title"] as? String else { return nil }
    self.title = title
    artist = dict["artist"] as? String
    album = dict["album"] as? String
    artworkUrl = dict["artworkUrl"] as? String
  }
}

struct AudioSource {
  /// Le fichier gardé sur l'appareil d'abord, sinon l'adresse.
  let url: String
  let origin: String
  let durationMs: Double?
  /// Le gain linéaire du titre (ReplayGain), calculé par le moteur.
  let gain: Double
  /// `url` est un flux DIRECT (résolu par ce téléphone, jugé par le moteur) : ouvert SANS en-tête.
  let direct: Bool
  /// Les en-têtes du serveur : pour son adresse seulement, jamais pour un flux direct.
  let headers: [String: String]

  init?(_ raw: Any?) {
    guard let dict = raw as? [String: Any] else { return nil }
    let kept = (dict["kept"] as? [String: Any])?["localUri"] as? String
    guard let url = kept.flatMap({ $0.isEmpty ? nil : $0 }) ?? dict["url"] as? String else { return nil }
    self.url = url
    origin = dict["origin"] as? String ?? "library"
    durationMs = (dict["durationMs"] as? NSNumber)?.doubleValue
    gain = (dict["gain"] as? NSNumber)?.doubleValue ?? 1
    direct = kept == nil && (dict["open"] as? String) == "direct"
    let pairs = (dict["headers"] as? [[String]] ?? []).filter { $0.count == 2 }
    headers = kept == nil ? Dictionary(pairs.map { ($0[0], $0[1]) }, uniquingKeysWith: { $1 }) : [:]
  }

  /// Ouverte SANS les en-têtes du serveur : un flux direct, ou toute adresse que le moteur n'en a pas munie.
  var bare: Bool { direct || (headers.isEmpty && !url.lowercased().hasPrefix("file://")) }

  /// Un fichier de l'appareil, le serveur, ou un flux direct en https : le moteur les a déjà jugés.
  var isReadable: Bool {
    let lower = url.lowercased()
    if direct { return lower.hasPrefix("https://") }
    return lower.hasPrefix("file://") || lower.hasPrefix("https://") || lower.hasPrefix("http://")
  }
}

/// Un titre tel que le moteur audio le tient : sa clé, sa source, et — pour le suivant — le fondu décidé pour lui.
struct LoadedTrack {
  let key: String
  let meta: TrackMeta?
  let source: AudioSource
  let trackDurationMs: Double?
  var crossfadeMs: Double = 0

  /// `play` et `setNext` : le titre, et sa source.
  init?(_ command: [String: Any]) {
    guard let track = command["track"] as? [String: Any], let key = track["key"] as? String,
          let source = AudioSource(command["source"]) else { return nil }
    self.key = key
    self.source = source
    meta = TrackMeta((command["source"] as? [String: Any])?["meta"])
    trackDurationMs = (track["durationMs"] as? NSNumber)?.doubleValue
    crossfadeMs = max(0, (command["crossfadeMs"] as? NSNumber)?.doubleValue ?? 0)
  }

  /// Le même titre, par une autre source.
  init(_ other: LoadedTrack, source: AudioSource) {
    key = other.key
    meta = other.meta
    trackDurationMs = other.trackDurationMs
    crossfadeMs = other.crossfadeMs
    self.source = source
  }

  var durationMs: Double? { source.durationMs ?? trackDurationMs }
  /// Le suivant s'ouvre sur la platine arrière : un fondu, ou une adresse sans en-tête (jamais ajoutée à la liste de
  /// mpv, dont le préchargement partirait avec le jeton du serveur).
  var opensOnBackDeck: Bool { crossfadeMs > 0 || source.bare }
}

enum BridgeJson {
  static func parse(_ json: String) -> [String: Any] {
    (try? JSONSerialization.jsonObject(with: Data(json.utf8))) as? [String: Any] ?? [:]
  }

  static func string(_ value: Any) -> String {
    guard JSONSerialization.isValidJSONObject(value), let data = try? JSONSerialization.data(withJSONObject: value) else { return "" }
    return String(decoding: data, as: UTF8.self)
  }
}
