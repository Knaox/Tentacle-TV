import Foundation
import TentacleCoreNative

/// CE QUE LE MOTEUR DIT AUX WIDGETS (`octave.widget`, `core/…/octave/listening/widget.rs`) : le titre et ses boutons, les
/// playlists du compte, tout effacer. Écouté dès le lancement, JavaScript endormi ou non : un compte qui s'en va efface l'écran
/// d'accueil même si la musique n'a pas été ouverte.
enum OctaveWidgetLink {
  private static var subscription: TentacleCoreSubscription?
  /// Le début du message : les autres nouvelles d'Octave, qui portent un titre entier, ne sont pas décodées pour rien.
  private static let news = "{\"domain\":\"octave\",\"type\":\"widget\","

  static func listen(_ audio: OctaveAudioEngine) {
    guard subscription == nil, OctaveWidgetData.folder != nil else { return }
    subscription = TentacleCore.shared.addListener(domain: "octave") { json in
      guard json.hasPrefix(news), let told = BridgeJson.parse(json)["news"] as? [String: Any] else { return }
      hear(told, audio)
    }
  }

  private static func hear(_ told: [String: Any], _ audio: OctaveAudioEngine) {
    let store = OctaveWidgetStore.shared
    switch told["say"] as? String {
    case "now":
      guard let now = told["now"] as? [String: Any], let key = now["key"] as? String, let title = now["title"] as? String else { return }
      store.show(
        key: key, title: title, artist: now["artist"] as? String, playing: now["playing"] as? Bool ?? false,
        hasNext: now["hasNext"] as? Bool ?? false, heldFor: ((now["heldMs"] as? NSNumber)?.doubleValue ?? 0) / 1000
      )
      // Sa pochette est peut-être déjà lue, pour l'écran verrouillé ; sinon elle viendra avec lui.
      audio.queue.async { audio.tellWidgetsCover() }
    case "stopped": store.stopped()
    case "playlists": store.playlists(told["list"] as? [[String: Any]] ?? [])
    case "clear": store.clear()
    default: break
    }
  }
}

extension OctaveAudioEngine {
  func tellWidgetsCover() {
    guard let key = current?.key, let image = currentCover() else { return }
    OctaveWidgetStore.shared.cover(image, of: key)
  }
}
