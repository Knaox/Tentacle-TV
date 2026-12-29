// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/ios/MpvPlayerModule.swift, révision 4faddc5f du
// 2026-09-12), publié sous Mozilla Public License 2.0. Ce fichier reste couvert
// par la MPL-2.0 (https://mozilla.org/MPL/2.0/) ; adaptation Tentacle TV : la
// vue ne reçoit que sa séance, le reste passe par le moteur Tentacle.
import AVFoundation
import CoreMedia
import UIKit
import ExpoModulesCore
import VideoToolbox

/// Le module Expo « MpvPlayer » : quelques fonctions d'appareil et la vue
/// vidéo du lecteur avancé. Ce que mpv joue n'y passe pas : le moteur Tentacle
/// le mène en natif (`MpvPlayerView+Link.swift`). Côté app : `src/MpvPlayer.types.ts`.
public class MpvPlayerModule: Module {
  private var soundObservers: [NSObjectProtocol] = []

  public func definition() -> ModuleDefinition {
    Name("MpvPlayer")

    /// Ce que le système fait au son (`SystemSound`), pour le lecteur du système, que l'app mène : AVPlayer s'arrête de
    /// lui-même et ne dit pas pourquoi.
    Events("onSystemSound")

    OnStartObserving {
      let center = NotificationCenter.default
      self.soundObservers = [AVAudioSession.interruptionNotification, AVAudioSession.routeChangeNotification].map { name in
        center.addObserver(forName: name, object: nil, queue: .main) { [weak self] note in
          if let fact = SystemSound.fact(of: note) { self?.sendEvent("onSystemSound", ["fact": fact]) }
        }
      }
    }

    OnStopObserving {
      self.soundObservers.forEach { NotificationCenter.default.removeObserver($0) }
      self.soundObservers = []
    }

    /// La sortie audio courante est-elle un récepteur AirPlay ? Le lecteur
    /// système est alors choisi avant même de demander PlaybackInfo.
    Function("isAirPlayRouteActive") { () -> Bool in
      MpvEngine.isAirPlayRouteActive()
    }

    /// AV1 matériel : A17 Pro, A18, M3 et plus. Ailleurs, dav1d décode en
    /// logiciel — lisible en 1080p, pas en 4K.
    Function("supportsAv1HardwareDecode") { () -> Bool in
      VTIsHardwareDecodeSupported(kCMVideoCodecType_AV1)
    }

    /// La batterie, pour l'heure et la batterie du lecteur quand iOS masque
    /// sa barre d'état (iPhone en paysage). `level` de 0 à 1, -1 inconnu.
    Function("batteryStatus") { () -> [String: Any] in
      let device = UIDevice.current
      if !device.isBatteryMonitoringEnabled { device.isBatteryMonitoringEnabled = true }
      let state = device.batteryState
      return ["level": Double(device.batteryLevel), "charging": state == .charging || state == .full]
    }

    View(MpvPlayerView.self) {
      Events("onPicture", "onPipChanged", "onAirPlayRoute")

      /// La séance de lecture que cette vue joue (`openSession` du moteur Tentacle).
      Prop("session") { (view: MpvPlayerView, session: Int) in
        view.setSession(session)
      }

      // Les sous-titres suivent les commandes posées sur l'image : c'est l'écran qui sait où elles sont.
      Prop("subtitleScale") { (view: MpvPlayerView, scale: Double) in
        view.engine.setSubtitles(scale: scale > 0 ? scale : 1.0)
      }

      Prop("subtitlePosition") { (view: MpvPlayerView, position: Int) in
        view.engine.setSubtitles(position: min(max(position, 0), 150))
      }

      AsyncFunction("startPictureInPicture") { (view: MpvPlayerView) in
        view.engine.startPictureInPicture()
      }

      /// Quitter le lecteur : mpv, image dans l'image, écran verrouillé et
      /// session audio s'éteignent pour de bon. Appelé AVANT de fermer l'écran.
      AsyncFunction("release") { (view: MpvPlayerView) in
        view.release()
      }

      #if DEBUG
      // Bancs de développement : un geste du système rejoué par SON chemin (écran verrouillé), une coupure, un casque retiré.
      AsyncFunction("debugSystem") { (view: MpvPlayerView, step: String) -> String in
        view.engine.debugSystem(step)
      }
      #endif
    }
  }
}
