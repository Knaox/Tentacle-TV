import ExpoModulesCore
import UIKit

/// Une boucle confiée à Core Animation : c'est le système qui la joue, l'app dort. Elle ne se perd ni quand l'app passe
/// derrière (`isRemovedOnCompletion`), ni quand la vue quitte la fenêtre et y revient (`didMoveToWindow`).
/// `rate` : ce que l'œil y voit, en images par seconde ; un écran à 120 Hz n'a rien à y gagner, et il se repose entre deux.
private func endless(_ animation: CAAnimation, at rate: Float) -> CAAnimation {
  animation.repeatCount = .infinity
  animation.isRemovedOnCompletion = false
  if #available(iOS 15.0, *) {
    animation.preferredFrameRateRange = CAFrameRateRange(minimum: rate / 2, maximum: rate, preferred: rate)
  }
  return animation
}

/// Les trois barres du titre en cours.
final class LoopBarsView: ExpoView {
  private static let width: CGFloat = 3
  private static let gap: CGFloat = 2
  /// Chacune attend un peu avant de remonter : elles ne sont jamais ensemble.
  private static let waits: [CFTimeInterval] = [0, 0.18, 0.09]
  private static let climb: CFTimeInterval = 0.42
  private static let low: CGFloat = 0.4
  private static let key = "loop"

  private let bars = waits.map { _ in CALayer() }

  var tint: UIColor = .clear {
    didSet { still { bars.forEach { $0.backgroundColor = tint.cgColor } } }
  }
  var motion: BarsMotion = .still {
    didSet { if motion != oldValue { play() } }
  }

  required init(appContext: AppContext? = nil) {
    super.init(appContext: appContext)
    isUserInteractionEnabled = false
    for bar in bars {
      bar.anchorPoint = CGPoint(x: 0.5, y: 1)
      bar.cornerRadius = Self.width / 2
      bar.transform = CATransform3DMakeScale(1, Self.low, 1)
      layer.addSublayer(bar)
    }
  }

  override func layoutSubviews() {
    super.layoutSubviews()
    still {
      for (rank, bar) in bars.enumerated() {
        bar.bounds = CGRect(x: 0, y: 0, width: Self.width, height: bounds.height)
        bar.position = CGPoint(x: Self.width / 2 + CGFloat(rank) * (Self.width + Self.gap), y: bounds.height)
      }
    }
  }

  override func didMoveToWindow() {
    super.didMoveToWindow()
    if window != nil { play() }
  }

  private func play() {
    for (bar, wait) in zip(bars, Self.waits) {
      let now = bar.presentation()?.value(forKeyPath: "transform.scale.y") as? CGFloat ?? Self.low
      bar.removeAnimation(forKey: Self.key)
      switch motion {
      case .still: break
      case .rest:
        let down = CABasicAnimation(keyPath: "transform.scale.y")
        down.fromValue = now
        down.toValue = Self.low
        down.duration = 0.16
        bar.add(down, forKey: Self.key)
      case .dance:
        let whole = wait + 2 * Self.climb
        let loop = CAKeyframeAnimation(keyPath: "transform.scale.y")
        loop.values = [Self.low, Self.low, 1, Self.low]
        loop.keyTimes = [0, NSNumber(value: wait / whole), NSNumber(value: (wait + Self.climb) / whole), 1]
        loop.timingFunctions = [.init(name: .linear), .init(name: .easeInEaseOut), .init(name: .easeInEaseOut)]
        loop.duration = whole
        bar.add(endless(loop, at: 60), forKey: Self.key)
      }
    }
  }
}

/// Le point d'un transfert en cours : il s'efface aux deux tiers et revient.
final class LoopDotView: ExpoView {
  private static let key = "loop"
  private let dot = CALayer()

  var tint: UIColor = .clear {
    didSet { still { dot.backgroundColor = tint.cgColor } }
  }
  var beating = false {
    didSet { if beating != oldValue { play() } }
  }

  required init(appContext: AppContext? = nil) {
    super.init(appContext: appContext)
    isUserInteractionEnabled = false
    layer.addSublayer(dot)
  }

  override func layoutSubviews() {
    super.layoutSubviews()
    still {
      dot.frame = bounds
      dot.cornerRadius = bounds.height / 2
    }
  }

  override func didMoveToWindow() {
    super.didMoveToWindow()
    if window != nil { play() }
  }

  private func play() {
    dot.removeAnimation(forKey: Self.key)
    guard beating else { return }
    let beat = CABasicAnimation(keyPath: "opacity")
    beat.fromValue = 1
    beat.toValue = 0.3
    beat.duration = 0.8
    beat.autoreverses = true
    beat.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
    dot.add(endless(beat, at: 20), forKey: Self.key)
  }
}

/// Pose une valeur sans l'animation que Core Animation ajoute d'elle-même.
private func still(_ change: () -> Void) {
  CATransaction.begin()
  CATransaction.setDisableActions(true)
  change()
  CATransaction.commit()
}
