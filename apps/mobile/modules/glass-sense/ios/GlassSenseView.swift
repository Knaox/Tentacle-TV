import ExpoModulesCore
import UIKit

/// La teinte d'un verre clair. Ses enfants la peignent ; elle ne règle que son opacité, sans un rendu React.
/// Elle épaissit vite (un mot ne se perd jamais) et s'allège lentement, une fois le fond resté clair.
final class GlassSenseView: ExpoView {
  var rule: GlassRule? {
    didSet {
      guard rule != oldValue else { return }
      // Pas encore mesuré : l'épaisseur du doute, celle du noir.
      if !measured { settle(at: doubt) }
      GlassSense.shared.wake()
    }
  }

  private var doubt: CGFloat { rule.map { opacity(of: $0.cover(over: .zero), $0) } ?? 1 }
  private var measured = false
  private var thickness: CGFloat = 1
  private var lighterFor = 0
  private var lighterPeak: CGFloat = 0
  private var lastTrace: Float = -1

  private static let thicken: CFTimeInterval = 0.16
  private static let thin: CFTimeInterval = 0.5
  /// Le fond doit rester clair tant de relevés avant qu'elle s'allège : des affiches qui alternent ne la font pas battre.
  private static let patience = 4

  override func didMoveToWindow() {
    super.didMoveToWindow()
    isUserInteractionEnabled = false
    if window == nil {
      GlassSense.shared.remove(self)
      measured = false
      lastTrace = -1
    } else {
      settle(at: doubt)
      GlassSense.shared.add(self)
    }
  }

  override func layoutSubviews() {
    super.layoutSubviews()
    GlassSense.shared.wake()
  }

  /// `cover` : la teinte que demande l'endroit le plus exigeant ; `trace` : de quoi voir que le fond a bougé. Rend vrai s'il bouge.
  func take(cover: Float, trace: Float) -> Bool {
    guard let rule else { return false }
    let moved = abs(trace - lastTrace) > 0.004
    lastTrace = trace
    let wanted = opacity(of: cover, rule)
    hold()
    if !measured {
      measured = true
      settle(at: wanted)
    } else if wanted > thickness + 0.015 {
      lighterFor = 0
      fade(to: wanted, over: Self.thicken)
    } else if wanted < thickness - 0.04 {
      lighterPeak = lighterFor == 0 ? wanted : max(lighterPeak, wanted)
      lighterFor += 1
      if lighterFor >= Self.patience {
        lighterFor = 0
        fade(to: lighterPeak, over: Self.thin)
      }
    } else {
      lighterFor = 0
    }
    return moved || lighterFor > 0
  }

  /// L'opacité de cette vue est aussi une prop de React Native, qui la remet à 1 quand il lui plaît : la nôtre l'emporte.
  func hold() {
    guard abs(layer.opacity - Float(thickness)) > 0.004 else { return }
    settle(at: thickness)
  }

  private func opacity(of cover: Float, _ rule: GlassRule) -> CGFloat { CGFloat(min(1, cover / rule.solid)) }

  private func settle(at value: CGFloat) {
    thickness = value
    CATransaction.begin()
    CATransaction.setDisableActions(true)
    layer.removeAnimation(forKey: "thickness")
    layer.opacity = Float(value)
    CATransaction.commit()
  }

  private func fade(to value: CGFloat, over duration: CFTimeInterval) {
    let from = layer.presentation()?.opacity ?? layer.opacity
    thickness = value
    let animation = CABasicAnimation(keyPath: "opacity")
    animation.fromValue = from
    animation.toValue = Float(value)
    animation.duration = duration
    animation.timingFunction = CAMediaTimingFunction(name: .easeOut)
    CATransaction.begin()
    CATransaction.setDisableActions(true)
    layer.opacity = Float(value)
    layer.add(animation, forKey: "thickness")
    CATransaction.commit()
  }
}
