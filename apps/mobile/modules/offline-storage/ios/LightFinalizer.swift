import AVFoundation
import Foundation

/// La finalisation d'un fichier Allégé, et son verdict :
///
/// - `unusable` : aucun `moov`. Le transfert s'est achevé avant que Jellyfin serve l'index ; rien ici ne le
///   répare, et s'y reprendre à trois fois ne ferait qu'user la batterie. Le moteur reprend le transfert ;
/// - `ok` : le fichier se lit. S'il portait déjà son index, on ne le réécrit PAS : recopier 500 Mo pour
///   avancer un `moov` n'a aucun intérêt en local, et exigeait le double d'espace le temps de l'export ;
/// - `failed` : l'export d'un fichier fragmenté a échoué ; l'original reste intact, elle se retentera ;
/// - `noaudio` : l'export a réussi, mais il a laissé tomber LA piste audio. Le titre serait muet : on jette
///   l'export, et le moteur le dit au lieu de le présenter comme prêt.
///
/// Dans tous les cas où le fichier est exploitable, l'entrée d'échantillon HEVC est promue en `hvc1`.
enum LightFinalizer {
  static func finalize(_ source: URL, done: @escaping (String) -> Void) {
    DispatchQueue.global(qos: .utility).async {
      switch Mp4Boxes.index(of: source) {
      case .missing:
        done("unusable")
      case .indexed:
        _ = Mp4Boxes.promoteHevcTag(at: source)
        done("ok")
      case .fragmented:
        // Réveillée en arrière-plan, l'app n'a que quelques secondes : l'export les dépasse souvent. Un
        // délai à son nom, rendu à la fin dans tous les cas.
        let hold = "tentacle-finalize-\(source.lastPathComponent)"
        BackgroundTime.hold(hold)
        remux(source) { verdict in
          done(verdict)
          BackgroundTime.release(hold)
        }
      }
    }
  }

  /// Remux SANS ré-encodage d'un MP4 fragmenté (ni index ni durée) en MP4 classique, sur place.
  /// L'original n'est remplacé qu'une fois le nouveau écrit.
  ///
  /// Le passthrough vers un `.mp4` ABANDONNE EN SILENCE les pistes que le conteneur cible refuse : l'export
  /// réussit, et le titre n'a plus de son. On compte donc les pistes audio des deux côtés avant de
  /// remplacer quoi que ce soit. Une source qui n'en avait aucune n'a rien perdu.
  private static func remux(_ source: URL, done: @escaping (String) -> Void) {
    let target = URL(fileURLWithPath: source.path + ".finalizing")
    try? FileManager.default.removeItem(at: target)
    let expectedAudio = Mp4Boxes.audioTrackCount(of: source)
    let asset = AVURLAsset(url: source)
    guard let session = AVAssetExportSession(asset: asset, presetName: AVAssetExportPresetPassthrough) else {
      return done("failed")
    }
    session.outputURL = target
    session.outputFileType = .mp4
    session.shouldOptimizeForNetworkUse = true
    session.exportAsynchronously {
      func drop(_ verdict: String) {
        try? FileManager.default.removeItem(at: target)
        done(verdict)
      }
      guard session.status == .completed else { return drop("failed") }
      if expectedAudio > 0, Mp4Boxes.audioTrackCount(of: target) == 0 { return drop("noaudio") }
      _ = Mp4Boxes.promoteHevcTag(at: target)
      do {
        _ = try FileManager.default.replaceItemAt(source, withItemAt: target)
        done("ok")
      } catch {
        drop("failed")
      }
    }
  }
}
