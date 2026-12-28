import AppIntents
import Foundation

/// Les boutons du mini-lecteur. `AudioPlaybackIntent` : le système les joue dans le processus de L'APP, sans l'ouvrir — ce
/// fichier est donc compilé dans les deux cibles, l'app et l'extension.

@available(iOS 17.0, *)
struct OctaveToggleIntent: AudioPlaybackIntent {
  static var title: LocalizedStringResource = "Octave : lecture ou pause"
  static var isDiscoverable = false

  func perform() async throws -> some IntentResult {
    await OctaveWidgetSender.send(OctaveWidgetGesture.toggle)
    return .result()
  }
}

@available(iOS 17.0, *)
struct OctaveNextIntent: AudioPlaybackIntent {
  static var title: LocalizedStringResource = "Octave : titre suivant"
  static var isDiscoverable = false

  func perform() async throws -> some IntentResult {
    await OctaveWidgetSender.send(OctaveWidgetGesture.next)
    return .result()
  }
}

@available(iOS 17.0, *)
private enum OctaveWidgetSender {
  /// Le widget se relit dès que `perform` rend la main : on lui laisse le temps d'écrire le nouvel état.
  private static let settle: UInt64 = 700_000_000

  static func send(_ command: String) async {
    let heard = await MainActor.run { () -> Bool in
      var answered = false
      let answer: () -> Void = { answered = true }
      NotificationCenter.default.post(
        name: OctaveWidgetGesture.notification, object: nil,
        userInfo: [OctaveWidgetGesture.command: command, OctaveWidgetGesture.heard: answer]
      )
      return answered
    }
    if heard {
      try? await Task.sleep(nanoseconds: settle)
    } else {
      // L'app avait été fermée par le système : ce bouton devient « ouvrir et reprendre ».
      var data = OctaveWidgetData.read()
      data.now?.playing = false
      data.now?.until = nil
      data.write()
    }
  }
}
