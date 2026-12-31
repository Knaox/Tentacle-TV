import AVFoundation
import Foundation

/// Le remux SANS réencodage d'un MP4 fragmenté (ni index ni durée) en MP4 classique : la seule part de la finalisation
/// que le moteur ne sait pas faire. Il a lu l'index, il jugera ce qui est écrit ici, et remplacera l'original
/// (`engine/light_index.rs`) ; rien ne s'efface de ce côté-ci.
enum LightFinalizer {
  static func remux(_ source: URL, to target: URL, done: @escaping (String) -> Void) {
    // Réveillée en arrière-plan, l'app n'a que quelques secondes : l'export les dépasse souvent. Un délai à son nom,
    // rendu à la fin dans tous les cas.
    let hold = "tentacle-finalize-\(source.lastPathComponent)"
    BackgroundTime.hold(hold)
    let finish = { (verdict: String) in
      done(verdict)
      BackgroundTime.release(hold)
    }
    guard let session = AVAssetExportSession(asset: AVURLAsset(url: source), presetName: AVAssetExportPresetPassthrough) else {
      return finish("failed")
    }
    session.outputURL = target
    session.outputFileType = .mp4
    session.shouldOptimizeForNetworkUse = true
    session.exportAsynchronously { finish(session.status == .completed ? "ok" : "failed") }
  }
}
