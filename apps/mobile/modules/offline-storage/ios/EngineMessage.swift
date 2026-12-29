import Foundation
import TentacleCoreNative

/// Un message du moteur sur le hors ligne, lu ; et ce qu'on lui répond.
struct EngineMessage {
  let type: String
  private let fields: [String: Any]

  init?(_ json: String) {
    guard
      let fields = (try? JSONSerialization.jsonObject(with: Data(json.utf8))) as? [String: Any],
      let type = fields["type"] as? String
    else { return nil }
    self.type = type
    self.fields = fields
  }

  func int(_ key: String) -> Int64? { (fields[key] as? NSNumber)?.int64Value }
  func flag(_ key: String) -> Bool { fields[key] as? Bool ?? false }
  func text(_ key: String) -> String? { fields[key] as? String }
  func object(_ key: String) -> [String: Any]? { fields[key] as? [String: Any] }

  /// L'app vient d'être réveillée derrière : ce qui attendait repart. Moteur pas encore ouvert (app tuée par le
  /// système) : son ouverture remet la file en route d'elle-même.
  static func wake() {
    send(["type": "resumeSystemPauses"])
    send(["type": "sweepRetries"])
  }

  /// Une intention du hors ligne. Un refus n'a personne à qui se dire : le moteur sait où il en est.
  static func send(_ intent: [String: Any]) {
    var intent = intent
    intent["domain"] = "offline"
    guard let data = try? JSONSerialization.data(withJSONObject: intent) else { return }
    TentacleCore.shared.dispatch(String(decoding: data, as: UTF8.self)) { _ in }
  }
}
