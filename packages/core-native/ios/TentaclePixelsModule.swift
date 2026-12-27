import ExpoModulesCore
import UIKit

/// Les pixels d'une image déjà chargée par l'app, réduits à un carré : le moteur en tire ses couleurs
/// (`appearance.learn`). Aucune règle ici, et aucune requête : l'image vient du cache d'`expo-image`.
/// Et l'instant quitté d'un film, découpé dans sa planche de vignettes (`TentacleStill`).
/// Le jumeau de `TentaclePixelsModule.kt`.
public final class TentaclePixelsModule: Module {
  public func definition() -> ModuleDefinition {
    Name("TentaclePixels")

    // Hors du fil principal : une fonction asynchrone d'Expo a sa file.
    AsyncFunction("readPixels") { (image: SharedRef<UIImage>, side: Int) -> String in
      TentaclePixels.read(image.ref, side: side)?.base64EncodedString() ?? ""
    }

    // Tout de suite, sans attendre : une carte sait dès son premier dessin si elle a son instant.
    Function("knownStill") { (name: String) -> String? in TentacleStill.known(name) }

    AsyncFunction("cutStill") { (url: String, name: String, cell: [Int]) async -> String? in
      await TentacleStill.cut(url: url, name: name, cell: cell)
    }
  }
}
