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

    // L'écoute native du moteur : les transferts (`TransferPilot`), leur suivi en direct (`LiveTransfers`), le réseau
    // et l'app devant ou derrière (`DeviceWatch`). À appeler une fois le moteur démarré, avant qu'il ouvre la base
    // des titres gardés.
    Function("startOfflineHost") { () -> Bool in
      TransferPilot.shared.listen()
      LiveTransfers.shared.listen()
      DeviceWatch.shared.start()
      return true
    }

    // Les Live Activities (écran verrouillé, Dynamic Island) existent-elles ici ? iOS 16.2 et plus, et seulement si
    // l'utilisateur ne les a pas coupées dans les réglages du téléphone. Le réglage « Suivi en direct » en dépend.
    Function("liveActivitiesEnabled") { () -> Bool in
      #if canImport(ActivityKit) && os(iOS)
      if #available(iOS 16.2, *) { return LiveActivityBridge.isEnabled() }
      #endif
      return false
    }

    // Le journal du hors ligne, lisible sur un téléphone de production (`OfflineLog.swift`).
    Function("logPublic") { (category: String, message: String) -> Bool in
      OfflineLog.write(category, message)
      return true
    }
  }
}
