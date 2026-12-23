import Foundation

/// Les SERVICES DE LA PLATEFORME (`host/request`), rendus au moteur en natif : il les obtient même
/// quand le JavaScript dort. C'est ICI, et nulle part ailleurs, que se décide qui répond à une
/// demande ; une seule partie répond.
///
/// | Demande | Qui répond |
/// |---|---|
/// | `collate`, `vaultGet`, `vaultSet`, `vaultRemove` | ce fichier |
/// | `deviceInfo` | ce fichier, une fois l'identité donnée par l'app ; le JavaScript avant |
/// | `storageGet`, `storageSet`, `storageRemove` | le JavaScript (`Relay`) |
///
/// Le stockage n'est pas pris ici : AsyncStorage garde son manifeste en mémoire et le réécrit en
/// entier, un second écrivain lui ferait perdre des clés. JavaScript absent, il est refusé tout de
/// suite ; JavaScript endormi, le moteur renonce au bout de son délai.
///
/// Le jumeau Android est `com.tentacletv.core.TentacleHost`. ⚠️ Ces messages portent des jetons :
/// rien ici ne les journalise, et un échec ne dit que son code.
final class TentacleHost {
  /// Qui rend le stockage, le temps qu'il écoute. Une classe : elle se reconnaît quand elle s'en va.
  final class Relay {
    fileprivate let send: (String) -> Void

    init(_ send: @escaping (String) -> Void) {
      self.send = send
    }
  }

  /// Un seul fil : le trousseau peut attendre le système, et deux écritures d'une même clé ne se
  /// croisent pas. Jamais celui du moteur, qui ne doit pas attendre.
  private let queue = DispatchQueue(label: "tv.tentacle.core.host")
  private let lock = NSLock()
  private var device: [String: Any]?
  private var relay: Relay?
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

  func attach(_ relay: Relay) {
    lock.withLock { self.relay = relay }
  }

  /// Sans effet sur un relais venu depuis : au rechargement du JavaScript, l'ancien module peut
  /// partir après l'arrivée du nouveau.
  func detach(_ relay: Relay) {
    lock.withLock {
      if self.relay === relay { self.relay = nil }
    }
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
    if let result = answer(request) {
      respond(id, result)
    } else if let relay = lock.withLock({ relay }) {
      relay.send(json)
    } else {
      respond(id, Self.failed("unavailable"))
    }
  }

  /// `nil` : cette demande n'est pas servie ici.
  private func answer(_ request: [String: Any]) -> [String: Any]? {
    let key = request["key"] as? String ?? ""
    do {
      switch request["kind"] as? String {
      case "vaultGet":
        return ["kind": "value", "value": try TentacleVault.get(key) ?? NSNull()]
      case "vaultSet":
        try TentacleVault.set(key, request["value"] as? String ?? "")
        return ["kind": "done"]
      case "vaultRemove":
        try TentacleVault.remove(key)
        return ["kind": "done"]
      case "deviceInfo":
        return lock.withLock { device }.map { ["kind": "deviceInfo", "device": $0] }
      case "collate":
        let ranks = TentacleCollation(request["collation"] as? [String: Any] ?? [:]).ranks(request["keys"] as? [String] ?? [])
        return ["kind": "ranks", "ranks": ranks]
      default:
        return nil
      }
    } catch {
      return Self.failed("failed")
    }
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
