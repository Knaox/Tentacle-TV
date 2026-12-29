import Foundation
import Network
import UIKit

/// Ce que l'iPhone est, dit au moteur à chaque changement : son réseau, l'app devant ou derrière. Le moteur
/// en tire ce que les transferts ont le droit de faire (`transfer_gate`) ; ici, aucune règle.
///
/// « Derrière » se dit AVANT la suspension : c'est là que le moteur remet au système plusieurs transferts
/// d'avance, que l'app endormie ne pourrait plus lancer.
final class DeviceWatch {
  static let shared = DeviceWatch()

  private let queue = DispatchQueue(label: "tv.tentacle.offline.device")
  private let monitor = NWPathMonitor()
  /// Les faits du réseau, tels qu'iOS les donne ; ce qu'ils valent se décide au moteur (`network_of`).
  private var network: [String: Bool] = [:]
  private var behind = false
  private var started = false

  func start() {
    // Dit AVANT de rendre la main : la base s'ouvre juste après, et rien ne doit partir sur un réseau inconnu.
    // Un rechargement du JavaScript redemande : ce qui est su se redit.
    let first = queue.sync { () -> Bool in
      defer { started = true }
      tell()
      return !started
    }
    guard first else { return }
    DispatchQueue.main.async {
      let asleep = UIApplication.shared.applicationState == .background
      self.queue.async {
        self.behind = asleep
        self.tell()
      }
    }
    let center = NotificationCenter.default
    center.addObserver(forName: UIApplication.didEnterBackgroundNotification, object: nil, queue: nil) { _ in self.move(behind: true) }
    center.addObserver(forName: UIApplication.willEnterForegroundNotification, object: nil, queue: nil) { _ in self.move(behind: false) }
    monitor.pathUpdateHandler = { path in
      let facts = Self.facts(of: path)
      guard facts != self.network else { return }
      self.network = facts
      self.tell()
    }
    monitor.start(queue: queue)
  }

  private func move(behind next: Bool) {
    queue.async {
      guard self.behind != next else { return }
      self.behind = next
      self.tell()
    }
  }

  private static func facts(of path: NWPath) -> [String: Bool] {
    [
      "online": path.status == .satisfied,
      "wifi": path.usesInterfaceType(.wifi),
      "wired": path.usesInterfaceType(.wiredEthernet),
      "cellular": path.usesInterfaceType(.cellular),
    ]
  }

  private func tell() {
    // Rien d'appris encore : `online` nul, « inconnu » n'est pas « aucun ».
    let known: [String: Any] = network.isEmpty ? ["online": NSNull(), "wifi": false, "wired": false, "cellular": false] : network
    EngineMessage.send(["type": "deviceFacts", "facts": ["system": "ios", "network": known, "behind": behind] as [String: Any]])
  }
}
