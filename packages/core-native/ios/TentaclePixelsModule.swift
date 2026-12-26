import ExpoModulesCore
import UIKit

/// Les pixels d'une image déjà chargée par l'app, réduits à un carré : le moteur en tire ses couleurs
/// (`appearance.learn`). Aucune règle ici, et aucune requête : l'image vient du cache d'`expo-image`.
/// Le jumeau de `TentaclePixelsModule.kt`.
public final class TentaclePixelsModule: Module {
  public func definition() -> ModuleDefinition {
    Name("TentaclePixels")

    // Hors du fil principal : une fonction asynchrone d'Expo a sa file.
    AsyncFunction("readPixels") { (image: SharedRef<UIImage>, side: Int) -> String in
      TentaclePixels.read(image.ref, side: side)?.base64EncodedString() ?? ""
    }
  }
}
