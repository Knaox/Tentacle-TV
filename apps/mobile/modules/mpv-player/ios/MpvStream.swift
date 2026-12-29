// Code propre de Tentacle TV, non dérivé de Streamyfin (contrairement à ses
// voisins MPL-2.0). SPDX-License-Identifier: AGPL-3.0-or-later
import Foundation

/// Un flux à ouvrir, tel que le moteur le donne (`PlayerNativeStream`). Les pistes sont désignées par leur identifiant mpv
/// (`aid`, `sid`), chaque ouverture porte un numéro : tout ce que mpv en dit le porte aussi.
struct MpvStream {
  let load: Int
  /// Une adresse, ou le chemin d'un titre gardé sur l'appareil. ⚠️ Elle porte le jeton : jamais journalisée.
  let target: String
  let start: Double
  let paused: Bool
  let rate: Double
  let audio: Int?
  let subtitle: Int?
  /// Un sous-titre à part, à ajouter et à montrer.
  let subtitleFile: String?
  /// Les secondes de film à charger avant de partir (`cache-pause-wait`).
  let reserve: Double?
  /// Le recul du démultiplexeur d'un saut exact (`hr-seek-demuxer-offset`).
  let seekBackoff: Double?
  let title: String?
  let subtitleLine: String?
  let posterUrl: String?
  /// Le pas des sauts de l'écran verrouillé, en secondes.
  let stepBack: Double
  let stepForward: Double
  /// Les options d'un cœur de mpv, posées avant qu'il naisse.
  let options: [(String, String)]

  init?(_ order: [String: Any]) {
    guard let stream = order["stream"] as? [String: Any], let url = stream["url"] as? String, !url.isEmpty else { return nil }
    let number = { (key: String) in (stream[key] as? NSNumber)?.doubleValue }
    let steps = stream["steps"] as? [String: Any]
    load = (stream["load"] as? NSNumber)?.intValue ?? 0
    // Un fichier se donne par son chemin : mpv ne décode pas un `file://`.
    target = url.hasPrefix("file://") ? (URL(string: url)?.path ?? url) : url
    start = number("startSeconds") ?? 0
    paused = stream["paused"] as? Bool ?? false
    rate = number("rate") ?? 1
    audio = number("audio").map { Int($0) }
    subtitle = number("subtitle").map { Int($0) }
    subtitleFile = (stream["subtitleFile"] as? [String: Any])?["url"] as? String
    reserve = number("reserveSeconds")
    seekBackoff = number("seekBackoffSeconds")
    title = stream["title"] as? String
    subtitleLine = stream["subtitleLine"] as? String
    posterUrl = stream["posterUrl"] as? String
    stepBack = (steps?["back"] as? NSNumber)?.doubleValue ?? 10
    stepForward = (steps?["forward"] as? NSNumber)?.doubleValue ?? 30
    options = (stream["options"] as? [[String: Any]] ?? []).compactMap { option in
      guard let name = option["name"] as? String, let value = option["value"] as? String else { return nil }
      return (name, value)
    }
  }
}
