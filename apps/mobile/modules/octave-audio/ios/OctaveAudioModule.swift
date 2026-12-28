import ExpoModulesCore
import UIKit

/// Le module Expo « OctaveAudio » : ce que la PAGE a encore à demander au son (`../README.md`). Presque rien : la
/// musique est menée par le moteur Tentacle, en natif (`EngineLink`). La page allume le lien, dessine la position et
/// la vague ; ses gestes vont au moteur, jamais ici.
public class OctaveAudioModule: Module {
  public func definition() -> ModuleDefinition {
    Name("OctaveAudio")

    Events("onPosition")

    OnCreate {
      OctaveAudioEngine.shared.showPosition = { [weak self] position in self?.sendEvent("onPosition", position) }
      OctaveAudioModule.watchTermination()
      OctaveWidgetStore.shared.open(OctaveAudioEngine.shared)
    }

    // Le premier usage d'Octave : le moteur Tentacle et le son se parlent désormais tout seuls.
    AsyncFunction("attach") { (promise: Promise) in EngineLink.attach { promise.resolve() } }

    // Le niveau du son qui sort (`OctaveOutputMeter.c`), recalé sur la latence de la route.
    AsyncFunction("level") { (promise: Promise) in
      let audio = OctaveAudioEngine.shared
      audio.queue.async { promise.resolve(audio.outputLevel()) }
    }

    // Les widgets d'Octave (`OctaveWidgetStore.swift`) : les playlists du compte, le dernier titre montré, et tout effacer.
    AsyncFunction("widgetPlaylists") { (json: String) in OctaveWidgetStore.shared.playlists(json) }
    AsyncFunction("widgetLastKey") { (promise: Promise) in OctaveWidgetStore.shared.lastKey { promise.resolve($0) } }
    AsyncFunction("widgetClear") { OctaveWidgetStore.shared.clear() }

    #if DEBUG
    // Bancs de développement : ce que le système affiche (écran verrouillé), et ses boutons rejoués par LEUR chemin.
    AsyncFunction("debugState") { (promise: Promise) in
      let audio = OctaveAudioEngine.shared
      audio.queue.async { promise.resolve(BridgeJson.string(audio.debugSnapshot())) }
    }

    Function("debugInterrupt") { (step: String) in OctaveAudioEngine.debugInterrupt(step) }

    Function("debugRemote") { (command: String) in
      let audio = OctaveAudioEngine.shared
      audio.queue.async {
        if command == "play" || command == "pause" { audio.systemPlayOnQueue(command == "play") } else { audio.sendRemote(command) }
      }
    }
    #endif
  }

  /// L'application balayée pendant l'écoute : la musique s'arrête et l'écran verrouillé se vide (`terminate`).
  private static var terminationObserver: NSObjectProtocol?

  private static func watchTermination() {
    guard terminationObserver == nil else { return }
    terminationObserver = NotificationCenter.default.addObserver(
      forName: UIApplication.willTerminateNotification, object: nil, queue: .main
    ) { _ in
      OctaveAudioEngine.shared.terminate()
    }
  }
}
