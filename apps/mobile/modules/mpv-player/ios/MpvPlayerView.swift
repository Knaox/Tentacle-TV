// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/ios/MpvPlayerView.swift, révision 4faddc5f du 2026-09-12),
// publié sous Mozilla Public License 2.0. Ce fichier reste couvert par la
// MPL-2.0 (https://mozilla.org/MPL/2.0/) ; adaptation Tentacle TV : la vue ne
// reçoit que le numéro de sa séance, le moteur Tentacle mène mpv.
import AVFoundation
import ExpoModulesCore
import TentacleCoreNative
import UIKit

/// La vue native exposée à React Native : la surface du film, et le lien de mpv
/// avec sa séance de lecture (`MpvPlayerView+Link.swift`). L'app n'en apprend
/// que ce qu'elle pose autour : la forme de l'image, l'image dans l'image, AirPlay.
final class MpvPlayerView: ExpoView {
  let engine = MpvEngine()
  var link: TentaclePlayerLink?
  private var session = 0

  let onPicture = EventDispatcher()
  let onPipChanged = EventDispatcher()
  let onAirPlayRoute = EventDispatcher()

  required init(appContext: AppContext? = nil) {
    super.init(appContext: appContext)
    clipsToBounds = true
    backgroundColor = .black
    engine.delegate = self
    engine.displayLayer.frame = bounds
    engine.displayLayer.contentsScale = contentScaleFactor
    layer.addSublayer(engine.displayLayer)
  }

  /// La séance que ce lecteur joue : il s'y présente, et n'en change plus.
  func setSession(_ number: Int) {
    guard number > 0, session == 0, !engine.isShutDown else { return }
    session = number
    link = TentaclePlayerLink(session: number, engine: "mpv") { [weak self] order in self?.obey(order) }
  }

  override func layoutSubviews() {
    super.layoutSubviews()
    CATransaction.begin()
    CATransaction.setDisableActions(true)
    engine.displayLayer.frame = bounds
    engine.displayLayer.contentsScale = contentScaleFactor
    CATransaction.commit()
    engine.syncSubtitleLayerFrame()
  }

  deinit {
    engine.shutdown()
  }

  /// Hors fenêtre (écran quitté, recouvert, en cours de démontage), l'image
  /// dans l'image automatique n'a plus de sens : elle s'ouvrait au passage sur
  /// une notification, à partir d'une vue que personne ne regardait.
  override func didMoveToWindow() {
    super.didMoveToWindow()
    engine.setOnScreen(window != nil)
  }

  /// Filet de sécurité : React a retiré la vue de l'arbre sans appeler
  /// `release`. Une seconde de grâce couvre un simple reparentage ; au-delà,
  /// le moteur s'éteint — sauf en image dans l'image, qui vit hors de la vue.
  override func didMoveToSuperview() {
    super.didMoveToSuperview()
    guard superview == nil else { return }
    DispatchQueue.main.asyncAfter(deadline: .now() + 1) { [weak self] in
      guard let self, self.superview == nil, !self.engine.isPictureInPictureActive else { return }
      self.release()
    }
  }

  /// Quitter le lecteur : tout s'éteint, de façon déterministe — mpv, image
  /// dans l'image, écran verrouillé, session audio. La vue ne se relance pas.
  func release() {
    link?.close()
    link = nil
    engine.shutdown()
  }
}
