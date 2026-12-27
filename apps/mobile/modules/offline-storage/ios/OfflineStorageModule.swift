import ExpoModulesCore
import Foundation

/// L'exclusion de la sauvegarde iCloud (règle 2.23 de l'App Store) : les
/// titres gardés hors ligne se re-transfèrent depuis le serveur, ils ne
/// doivent pas gonfler la sauvegarde de l'appareil. Certaines opérations
/// système remettent l'attribut à zéro : l'application le repose à chaque
/// fin de transfert.
public class OfflineStorageModule: Module {
  public func definition() -> ModuleDefinition {
    Name("OfflineStorage")

    Function("setExcludedFromBackup") { (uri: String, excluded: Bool) throws -> Bool in
      let candidate = uri.hasPrefix("file://") ? URL(string: uri) : URL(fileURLWithPath: uri)
      guard var url = candidate else {
        throw NSError(domain: "OfflineStorage", code: 1, userInfo: [NSLocalizedDescriptionKey: "invalid path: \(uri)"])
      }
      var values = URLResourceValues()
      values.isExcludedFromBackup = excluded
      try url.setResourceValues(values)
      return true
    }

    // L'écoute native du moteur : les transferts (`TransferPilot`), le réseau et l'app devant ou derrière
    // (`DeviceWatch`). À appeler une fois le moteur démarré, avant qu'il ouvre la base des titres gardés. Les
    // mots servent la notification d'Android.
    Function("startOfflineHost") { (_: [String: String]) -> Bool in
      TransferPilot.shared.listen()
      DeviceWatch.shared.start()
      return true
    }

    // La Live Activity des transferts (écran verrouillé, Dynamic Island) —
    // iOS 16.2 et plus, et seulement si l'utilisateur ne l'a pas coupée dans
    // les réglages du téléphone. Ailleurs : `false`, sans bruit.
    Function("liveActivitiesEnabled") { () -> Bool in
      #if canImport(ActivityKit) && os(iOS)
      if #available(iOS 16.2, *) { return LiveActivityBridge.isEnabled() }
      #endif
      return false
    }

    // Rend `shown`, `dismissed` ou `refused:<cause>` (voir `LiveActivityBridge.present`).
    AsyncFunction("presentLiveActivity") { (state: [String: Any]) async -> String in
      #if canImport(ActivityKit) && os(iOS)
      if #available(iOS 16.2, *) { return await LiveActivityBridge.present(state) }
      #endif
      return "refused:unsupported"
    }

    AsyncFunction("endLiveActivity") { () async -> Bool in
      #if canImport(ActivityKit) && os(iOS)
      if #available(iOS 16.2, *) {
        await LiveActivityBridge.end()
        return true
      }
      #endif
      return false
    }

    // Le journal du hors ligne, lisible sur un téléphone de production (`OfflineLog.swift`).
    Function("logPublic") { (category: String, message: String) -> Bool in
      OfflineLog.write(category, message)
      return true
    }

    // Le délai d'arrière-plan du suivi en direct (`BackgroundTime.swift`).
    Function("holdBackgroundTime") { () -> Bool in
      BackgroundTime.hold()
      return true
    }

    Function("releaseBackgroundTime") { () -> Bool in
      BackgroundTime.release()
      return true
    }

    // Réparation des titres déjà sur l'appareil, transférés avant que la
    // promotion existe : quelques kilo-octets lus, quatre octets écrits.
    AsyncFunction("promoteHevcTag") { (path: String) -> Bool in
      let cleaned = path.hasPrefix("file://") ? String(path.dropFirst(7)) : path
      return Mp4Boxes.promoteHevcTag(at: URL(fileURLWithPath: cleaned))
    }
  }
}
