// Code propre de Tentacle TV, non dérivé de Streamyfin (contrairement à ses
// voisins MPL-2.0). SPDX-License-Identifier: AGPL-3.0-or-later
import Foundation

/// Un sous-titre externe à ajouter (`sub-add`) une fois le fichier chargé.
struct MpvExternalSubtitle {
  let url: String
  /// Sélectionner cette piste dès son ajout.
  let select: Bool
}

/// Ce que JS demande à `loadfile` : la source, ses en-têtes, la position de
/// départ et la sélection initiale des pistes.
///
/// Une séance du moteur désigne les pistes par leur identifiant mpv (`aid`, `sid` : le rang, à partir de 1),
/// qu'elle sait d'avance, et numérote chaque ouverture : tout évènement porte ce numéro, un écho de la
/// précédente s'écarte. L'écran local d'avant les désigne encore par `ff-index`.
struct MpvLoadConfig {
  /// L'ouverture du moteur ; 0 : un écran qui ne les numérote pas.
  var load: Int
  let url: URL
  var headers: [String: String]?
  var startPosition: Double?
  var externalSubtitles: [MpvExternalSubtitle]
  var initialAudioFfIndex: Int?
  /// `nil` : aucun sous-titre intégré au départ (les externes ont leur propre
  /// drapeau `select`).
  var initialSubtitleFfIndex: Int?
  var audioId: Int?
  var subtitleId: Int?
  /// Les secondes de film à charger avant de partir (`cache-pause-wait`).
  var reserveSeconds: Double?
  /// Le recul du démultiplexeur d'un saut exact (`hr-seek-demuxer-offset`).
  var seekBackoffSeconds: Double?
  /// Change pour forcer un rechargement de la MÊME URL (nouvel essai).
  var reloadToken: String?

  /// Lit le dictionnaire de la prop `source`. `nil` sans URL valable.
  static func parse(_ source: [String: Any]) -> MpvLoadConfig? {
    guard let urlString = source["url"] as? String, let url = address(urlString) else {
      return nil
    }
    let externals: [MpvExternalSubtitle] =
      (source["externalSubtitles"] as? [[String: Any]])?.compactMap { entry in
        guard let subtitleUrl = entry["url"] as? String else { return nil }
        return MpvExternalSubtitle(url: subtitleUrl, select: (entry["select"] as? Bool) ?? false)
      } ?? []
    return MpvLoadConfig(
      load: integer(source["load"]) ?? 0,
      url: url,
      headers: source["headers"] as? [String: String],
      startPosition: double(source["startPosition"]),
      externalSubtitles: externals,
      initialAudioFfIndex: integer(source["initialAudioFfIndex"]),
      initialSubtitleFfIndex: integer(source["initialSubtitleFfIndex"]),
      audioId: integer(source["audioId"]),
      subtitleId: integer(source["subtitleId"]),
      reserveSeconds: double(source["reserveSeconds"]),
      seekBackoffSeconds: double(source["seekBackoffSeconds"]),
      reloadToken: source["reloadToken"] as? String
    )
  }

  /// Deux demandes qui désignent la même lecture : même ouverture, même URL, même jeton.
  func isSameMedia(as other: MpvLoadConfig) -> Bool {
    load == other.load && url == other.url && reloadToken == other.reloadToken
  }

  /// Une adresse, ou le chemin d'un titre gardé sur l'appareil (il n'est pas encodé).
  private static func address(_ text: String) -> URL? {
    text.hasPrefix("/") ? URL(fileURLWithPath: text) : URL(string: text)
  }

  private static func integer(_ value: Any?) -> Int? {
    if let intValue = value as? Int { return intValue }
    if let doubleValue = value as? Double, doubleValue.isFinite { return Int(exactly: doubleValue) }
    return nil
  }

  private static func double(_ value: Any?) -> Double? {
    if let doubleValue = value as? Double, doubleValue.isFinite { return doubleValue }
    if let intValue = value as? Int { return Double(intValue) }
    return nil
  }
}
