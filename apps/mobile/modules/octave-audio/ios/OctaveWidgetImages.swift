import CryptoKit
import UIKit

/// Les images des widgets : réduites (un widget a 30 Mo pour vivre), et leur couleur moyenne, qui teinte le fond.
extension OctaveWidgetStore {
  static func save(_ image: UIImage, as name: String, side: CGFloat) -> Bool {
    guard let folder = OctaveWidgetData.folder else { return false }
    try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    let small = draw(CGSize(width: side, height: side)) { fill(image, in: CGRect(x: 0, y: 0, width: side, height: side)) }
    guard let data = small.jpegData(compressionQuality: 0.82) else { return false }
    return (try? data.write(to: folder.appendingPathComponent(name), options: .atomic)) != nil
  }

  /// Quatre images : une grille bord à bord, comme dans l'app ; moins : la première.
  static func grid(_ pictures: [UIImage]) -> UIImage? {
    guard pictures.count >= 4 else { return pictures.first }
    let half: CGFloat = 150
    return draw(CGSize(width: 2 * half, height: 2 * half)) {
      for (index, picture) in pictures.prefix(4).enumerated() {
        fill(picture, in: CGRect(x: CGFloat(index % 2) * half, y: CGFloat(index / 2) * half, width: half, height: half))
      }
    }
  }

  static func average(_ image: UIImage) -> String? {
    guard let source = image.cgImage else { return nil }
    var pixel = [UInt8](repeating: 0, count: 4)
    guard let context = CGContext(
      data: &pixel, width: 1, height: 1, bitsPerComponent: 8, bytesPerRow: 4, space: CGColorSpaceCreateDeviceRGB(),
      bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
    ) else { return nil }
    context.interpolationQuality = .medium
    context.draw(source, in: CGRect(x: 0, y: 0, width: 1, height: 1))
    return String(format: "#%02x%02x%02x", pixel[0], pixel[1], pixel[2])
  }

  /// Un nom de fichier court et sûr, tiré d'une clé.
  static func short(_ key: String) -> String {
    SHA256.hash(data: Data(key.utf8)).prefix(6).map { String(format: "%02x", $0) }.joined()
  }

  private static func draw(_ size: CGSize, _ paint: () -> Void) -> UIImage {
    let format = UIGraphicsImageRendererFormat()
    format.scale = 1
    format.opaque = true
    return UIGraphicsImageRenderer(size: size, format: format).image { _ in paint() }
  }

  /// Remplit le carré, ce qui dépasse se coupe.
  private static func fill(_ image: UIImage, in box: CGRect) {
    guard image.size.width > 0, image.size.height > 0 else { return }
    let scale = max(box.width / image.size.width, box.height / image.size.height)
    let size = CGSize(width: image.size.width * scale, height: image.size.height * scale)
    UIGraphicsGetCurrentContext()?.saveGState()
    UIRectClip(box)
    image.draw(in: CGRect(x: box.midX - size.width / 2, y: box.midY - size.height / 2, width: size.width, height: size.height))
    UIGraphicsGetCurrentContext()?.restoreGState()
  }
}
