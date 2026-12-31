// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/ios/MPVLayerRenderer.swift, révision 4faddc5f du
// 2026-09-12), publié sous Mozilla Public License 2.0. Ce fichier reste couvert
// par la MPL-2.0 (https://mozilla.org/MPL/2.0/) ; adaptation Tentacle TV.
import AVFoundation
import Foundation
import MPVKit

/// Ce que le fichier chargé dit de lui-même : plage dynamique, dimensions, état du cache.
extension MpvRenderer {
  /// bt.2020 + PQ = HDR10 (ou Dolby Vision lu par sa couche de base),
  /// bt.2020 + HLG = HLG, le reste = SDR. Nécessite une image décodée.
  func detectHDRMode(_ handle: OpaquePointer) -> HDRMode? {
    guard let primaries = getStringProperty(handle, "video-params/primaries") else { return nil }
    let gamma = getStringProperty(handle, "video-params/gamma")
    guard primaries == "bt.2020" || primaries == "bt.2020-ncl" else { return .sdr }
    return gamma == "hlg" ? .hlg : .hdr10
  }

  /// Le fichier ouvert : durée, dimensions annoncées par le conteneur (les
  /// paramètres vidéo décodés viennent plus tard), pistes.
  func loadInfo(_ handle: OpaquePointer) -> [String: Any] {
    var info: [String: Any] = [:]
    info["duration"] = getDouble(handle, "duration") ?? 0
    let tracks = trackList(handle)
    info["tracks"] = tracks
    if let video = tracks.first(where: { ($0["type"] as? String) == "video" && ($0["selected"] as? Bool) == true })
        ?? tracks.first(where: { ($0["type"] as? String) == "video" }) {
      info["width"] = video["width"] ?? 0
      info["height"] = video["height"] ?? 0
    }
    return info
  }

  /// Après la première image : dimensions réelles et plage dynamique.
  func videoParams(_ handle: OpaquePointer) -> [String: Any] {
    var params: [String: Any] = [:]
    params["width"] = Int(getInt64(handle, "video-params/w") ?? 0)
    params["height"] = Int(getInt64(handle, "video-params/h") ?? 0)
    let hdr = detectHDRMode(handle)?.rawValue ?? "unknown"
    MpvLogger.shared.log("image \(params["width"] ?? 0)×\(params["height"] ?? 0), \(hdr), décodée par \(getStringProperty(handle, "hwdec-current") ?? "?")", type: "Info")
    return params
  }

  /// Le flux s'est-il perdu sans erreur ? La réserve (`demuxer-cache-state`) le dit : `ended`, elle a atteint la fin
  /// du flux ; `untilSeconds`, jusqu'où elle va. Vide : rien à lire.
  func checkStream(completion: @escaping ([String: Any]) -> Void) {
    onQueue { [weak self] in
      guard let self, let handle = self.mpv,
            let raw = self.getStringProperty(handle, "demuxer-cache-state"),
            let state = (try? JSONSerialization.jsonObject(with: Data(raw.utf8))) as? [String: Any]
      else { return completion([:]) }
      var told: [String: Any] = [:]
      if let ended = state["eof"] as? Bool { told["ended"] = ended }
      if let until = state["cache-end"] as? Double { told["untilSeconds"] = until }
      completion(told)
    }
  }

  /// Les lignes « info » qui valent d'être gardées : les résumés négociés
  /// (« AO: [audiounit] 48000Hz stereo », « VO: ... ») et tout ce que dit la
  /// sortie audio. Le reste, à ce niveau, n'est que du bavardage par piste.
  static func isDiagnosticInfoLine(component: String, text: String) -> Bool {
    if component == "ao" || component.hasPrefix("ao/") { return true }
    return text.hasPrefix("AO: ") || text.hasPrefix("VO: ")
  }

  /// Une ligne sur la route de sortie audio (AirPlay, casque, haut-parleur).
  func logAudioRoute(_ reason: String) {
    let session = AVAudioSession.sharedInstance()
    let outputs = session.currentRoute.outputs.map { port in
      "\(port.portType.rawValue)(\(port.channels?.count ?? 0)ch)"
    }
    MpvLogger.shared.log(
      "route audio (\(reason)) : \(outputs.joined(separator: " + ")) "
        + "canaux=\(session.outputNumberOfChannels) "
        + "latence=\(Int(session.outputLatency * 1000))ms",
      type: "Info"
    )
  }
}
