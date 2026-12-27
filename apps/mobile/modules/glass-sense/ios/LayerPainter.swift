import UIKit

/// Repeint, en minuscule, les calques posés avant un autre.
struct LayerPainter {
  let context: CGContext
  let area: CGRect
  /// Les images de cette place qui ne sont pas encore arrivées.
  private(set) var missing: [UIImageView] = []

  init(context: CGContext, area: CGRect) {
    self.context = context
    self.area = area
  }

  /// Du fond de la fenêtre jusqu'au calque `film`, tout ce qui est peint avant lui.
  mutating func paint(below film: CALayer, in root: CALayer) {
    var chain: [CALayer] = [film]
    while let parent = chain.last?.superlayer, chain.last !== root { chain.append(parent) }
    var toRoot = CGAffineTransform.identity
    var alpha: CGFloat = 1
    for index in stride(from: chain.count - 1, through: 1, by: -1) {
      let layer = chain[index]
      // Le verre qui porte ce film : ce qu'il peint lui-même n'est pas « dessous ».
      if layer.delegate is UIVisualEffectView { return }
      if index < chain.count - 1 {
        toRoot = Self.toParent(layer).concatenating(toRoot)
        alpha *= CGFloat(layer.opacity)
      }
      own(layer, toRoot, alpha)
      for child in Self.ordered(layer) {
        if child === chain[index - 1] { break }
        paint(child, toRoot, alpha)
      }
    }
  }

  private mutating func paint(_ layer: CALayer, _ parent: CGAffineTransform, _ above: CGFloat) {
    let alpha = above * CGFloat(layer.opacity)
    guard !layer.isHidden, alpha > 0.02 else { return }
    // Un autre verre : ce qu'il montre est déjà peint dessous.
    if layer.delegate is UIVisualEffectView { return }
    let toRoot = Self.toParent(layer).concatenating(parent)
    let frame = layer.bounds.applying(toRoot)
    let touches = frame.intersects(area)
    // Une vue sans taille peut tenir des enfants ; les autres tiennent les leurs.
    if !touches && !layer.bounds.isEmpty { return }
    if layer.masksToBounds {
      context.saveGState()
      context.clip(to: frame)
    }
    if touches { own(layer, toRoot, alpha) }
    for child in Self.ordered(layer) { paint(child, toRoot, alpha) }
    if layer.masksToBounds { context.restoreGState() }
  }

  /// Ce que le calque peint lui-même : son fond, son dégradé, son image.
  private mutating func own(_ layer: CALayer, _ toRoot: CGAffineTransform, _ alpha: CGFloat) {
    let frame = layer.bounds.applying(toRoot)
    guard frame.intersects(area) else { return }
    if let color = layer.backgroundColor, color.alpha > 0.01, let shade = color.copy(alpha: color.alpha * alpha) {
      context.setFillColor(shade)
      context.fill(frame)
    }
    if let gradient = layer as? CAGradientLayer {
      fill(gradient, frame, alpha)
    } else if let view = layer.delegate as? UIImageView {
      guard let image = view.image else {
        missing.append(view)
        return
      }
      guard let small = Thumbnail.of(image) else { return }
      draw(small, in: Self.fitted(image.size, frame, view.contentMode), clippedTo: frame, alpha)
    }
  }

  private func draw(_ small: CGImage, in place: CGRect, clippedTo frame: CGRect, _ alpha: CGFloat) {
    context.saveGState()
    context.clip(to: frame)
    context.setAlpha(alpha)
    // Le contexte compte vers le bas, une image vers le haut.
    context.translateBy(x: place.minX, y: place.maxY)
    context.scaleBy(x: 1, y: -1)
    context.interpolationQuality = .low
    context.draw(small, in: CGRect(origin: .zero, size: place.size))
    context.restoreGState()
  }

  private func fill(_ layer: CAGradientLayer, _ frame: CGRect, _ alpha: CGFloat) {
    guard let colors = layer.colors as? [CGColor], colors.count > 1 else { return }
    let stops = layer.locations?.map { CGFloat(truncating: $0) } ?? (0..<colors.count).map { CGFloat($0) / CGFloat(colors.count - 1) }
    guard let gradient = CGGradient(colorsSpace: nil, colors: colors as CFArray, locations: stops) else { return }
    context.saveGState()
    context.clip(to: frame)
    context.setAlpha(alpha)
    let at = { (point: CGPoint) in CGPoint(x: frame.minX + point.x * frame.width, y: frame.minY + point.y * frame.height) }
    context.drawLinearGradient(
      gradient, start: at(layer.startPoint), end: at(layer.endPoint), options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
    context.restoreGState()
  }

  private static func fitted(_ image: CGSize, _ frame: CGRect, _ mode: UIView.ContentMode) -> CGRect {
    guard mode == .scaleAspectFill || mode == .scaleAspectFit, image.width > 0, image.height > 0 else { return frame }
    let wide = frame.width / image.width
    let tall = frame.height / image.height
    let scale = mode == .scaleAspectFill ? max(wide, tall) : min(wide, tall)
    let size = CGSize(width: image.width * scale, height: image.height * scale)
    return CGRect(x: frame.midX - size.width / 2, y: frame.midY - size.height / 2, width: size.width, height: size.height)
  }

  /// Des coordonnées du calque à celles de son parent. Une liste qui défile bouge l'origine de ses `bounds`.
  private static func toParent(_ layer: CALayer) -> CGAffineTransform {
    let bounds = layer.bounds
    let anchor = CGPoint(x: bounds.minX + layer.anchorPoint.x * bounds.width, y: bounds.minY + layer.anchorPoint.y * bounds.height)
    let centered = CGAffineTransform(translationX: -anchor.x, y: -anchor.y)
    let turned = CATransform3DIsIdentity(layer.transform) ? centered : centered.concatenating(CATransform3DGetAffineTransform(layer.transform))
    return turned.concatenating(CGAffineTransform(translationX: layer.position.x, y: layer.position.y))
  }

  private static func ordered(_ layer: CALayer) -> [CALayer] {
    guard let children = layer.sublayers else { return [] }
    guard children.contains(where: { $0.zPosition != 0 }) else { return children }
    return children.enumerated().sorted { ($0.element.zPosition, $0.offset) < ($1.element.zPosition, $1.offset) }.map(\.element)
  }
}

/// Une image réduite à quelques cases, une fois. La vignette vit et part avec son image : rien n'est retenu de plus.
private enum Thumbnail {
  private static var key: UInt8 = 0
  private static let side = 24

  static func of(_ image: UIImage) -> CGImage? {
    if let known = objc_getAssociatedObject(image, &key) as? Box { return known.image }
    guard let made = image.cgImage.flatMap(reduce) else { return nil }
    objc_setAssociatedObject(image, &key, Box(made), .OBJC_ASSOCIATION_RETAIN_NONATOMIC)
    return made
  }

  private final class Box {
    let image: CGImage
    init(_ image: CGImage) { self.image = image }
  }

  private static func reduce(_ image: CGImage) -> CGImage? {
    let scale = CGFloat(side) / CGFloat(max(image.width, image.height, 1))
    let width = max(4, Int(CGFloat(image.width) * scale))
    let height = max(4, Int(CGFloat(image.height) * scale))
    guard
      let context = CGContext(
        data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
        space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
    else { return nil }
    context.interpolationQuality = .medium
    context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
    return context.makeImage()
  }
}
