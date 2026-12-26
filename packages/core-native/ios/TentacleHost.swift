import Foundation

/// Les SERVICES DE LA PLATEFORME (`host/request`), rendus au moteur en natif : il les obtient même
/// quand le JavaScript dort. C'est ICI, et nulle part ailleurs, que se décide qui répond à une
/// demande :
///
/// | Demande | Qui répond |
/// |---|---|
/// | `storageGet`, `storageSet`, `storageRemove` | la copie native des clés (`TentacleStore`) ; un secret, le trousseau (`TentacleSecrets`) |
/// | `vaultGet`, `vaultSet`, `vaultRemove` | le coffre du moteur (`TentacleVault`) |
/// | `collate` | ce fichier (`TentacleCollation`) |
/// | `deviceInfo` | ce fichier, d'après ce que l'app a donné avant le démarrage |
///
/// Le moteur n'ÉCRIT que les clés que l'app lui a ouvertes (`setEngineKeys`) : deux maîtres pour une
/// clé de session, c'est un compte déconnecté sans raison (vécu en 5.0). Une clé fermée est un échec.
///
/// Le jumeau Android est `com.tentacletv.core.TentacleHost`. ⚠️ Ces messages portent des jetons :
/// rien ici ne les journalise, et un échec ne dit que son code.
final class TentacleHost {
  /// Un seul fil : le trousseau peut attendre le système, et deux écritures d'une même clé ne se
  /// croisent pas. Jamais celui du moteur, qui ne doit pas attendre.
  private let queue = DispatchQueue(label: "tv.tentacle.core.host")
  private let lock = NSLock()
  private var device: [String: Any]?
  private let send: (String) -> Void

  /// `send` remet une intention au moteur.
  init(send: @escaping (String) -> Void) {
    self.send = send
  }

  /// L'identité que l'app annonce à Jellyfin (JSON de `DeviceInfo`). Elle vient de l'app, pas du
  /// paquet : une version d'`Info.plist` différente ferait voir deux appareils à Jellyfin.
  func setDevice(_ deviceJson: String) {
    guard let device = Self.object(deviceJson) else { return }
    lock.withLock { self.device = device }
  }

  /// Une demande du moteur, sur son fil.
  func receive(_ json: String) {
    queue.async { self.serve(json) }
  }

  private func serve(_ json: String) {
    guard
      let event = Self.object(json),
      let id = event["id"] as? Int,
      let request = event["request"] as? [String: Any]
    else { return }
    respond(id, answer(request))
  }

  private func answer(_ request: [String: Any]) -> [String: Any] {
    let key = request["key"] as? String ?? ""
    do {
      switch request["kind"] as? String {
      case "storageGet":
        let value = TentacleSecrets.keys.contains(key) ? try TentacleSecrets.get(key) : try TentacleStore.shared.engineGet(key)
        return ["kind": "value", "value": value ?? NSNull()]
      case "storageSet":
        try write(key, request["value"] as? String ?? "")
        return ["kind": "done"]
      case "storageRemove":
        try write(key, nil)
        return ["kind": "done"]
      case "vaultGet":
        return ["kind": "value", "value": try TentacleVault.get(key) ?? NSNull()]
      case "vaultSet":
        try TentacleVault.set(key, request["value"] as? String ?? "")
        return ["kind": "done"]
      case "vaultRemove":
        try TentacleVault.remove(key)
        return ["kind": "done"]
      case "deviceInfo":
        return lock.withLock { device }.map { ["kind": "deviceInfo", "device": $0] } ?? Self.failed("unavailable")
      case "collate":
        let ranks = TentacleCollation(request["collation"] as? [String: Any] ?? [:]).ranks(request["keys"] as? [String] ?? [])
        return ["kind": "ranks", "ranks": ranks]
      default:
        // Une demande d'un moteur plus récent que cette app.
        return Self.failed("unsupported")
      }
    } catch TentacleStore.Failure.notFilled {
      return Self.failed("unavailable")
    } catch {
      return Self.failed("failed")
    }
  }

  private func write(_ key: String, _ value: String?) throws {
    let store = TentacleStore.shared
    guard TentacleSecrets.keys.contains(key) else { return try store.engineWrite(key, value) }
    guard store.isOpen(key) else { throw TentacleStore.Failure.closedKey }
    try TentacleSecrets.set(key, value)
    store.announce(key)
  }

  private func respond(_ id: Int, _ result: [String: Any]) {
    let intent: [String: Any] = ["domain": "host", "type": "response", "id": id, "result": result]
    guard let data = try? JSONSerialization.data(withJSONObject: intent) else { return }
    send(String(decoding: data, as: UTF8.self))
  }

  private static func failed(_ code: String) -> [String: Any] { ["kind": "failed", "code": code] }

  private static func object(_ json: String) -> [String: Any]? {
    (try? JSONSerialization.jsonObject(with: Data(json.utf8))) as? [String: Any]
  }
}
