import UIKit

/// La lecture des pixels d'une image (`TentaclePixelsModule`), sans rien d'Expo.
enum TentaclePixels {
  /// Au-delà, le moteur refuse.
  private static let sides = 1...256

  /// RGBA droits, `side` × `side`, l'image entière étirée ; `nil` si elle ne se lit pas.
  ///
  /// Chaque pixel rendu est la MOYENNE de sa case, comme le fait le moteur (`appearance::picture::reduce`) : le
  /// filtre d'Apple accentue ce qu'il réduit, et une image presque grise y prendrait une couleur qu'elle n'a pas.
  static func read(_ image: UIImage, side: Int) -> Data? {
    // Une image animée donne sa première image.
    guard sides.contains(side),
      let picture = image.cgImage ?? image.images?.first?.cgImage,
      picture.width > 0, picture.height > 0,
      let space = CGColorSpace(name: CGColorSpace.sRGB)
    else { return nil }
    let (width, height) = (picture.width, picture.height)
    var full = [UInt8](repeating: 0, count: width * height * 4)
    let drawn = full.withUnsafeMutableBytes { bytes -> Bool in
      guard
        let context = CGContext(
          data: bytes.baseAddress, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
          space: space,
          bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue | CGBitmapInfo.byteOrder32Big.rawValue)
      else { return false }
      context.draw(picture, in: CGRect(x: 0, y: 0, width: width, height: height))
      return true
    }
    return drawn ? average(full, width: width, height: height, side: side) : nil
  }

  private static func average(_ full: [UInt8], width: Int, height: Int, side: Int) -> Data {
    var out = Data(capacity: side * side * 4)
    full.withUnsafeBufferPointer { pixels in
      for row in 0..<side {
        let ys = span(row, of: height, side: side)
        for column in 0..<side {
          let xs = span(column, of: width, side: side)
          var (red, green, blue, alpha) = (0, 0, 0, 0)
          for y in ys {
            for x in xs {
              let at = (y * width + x) * 4
              red += Int(pixels[at])
              green += Int(pixels[at + 1])
              blue += Int(pixels[at + 2])
              alpha += Int(pixels[at + 3])
            }
          }
          // `CGContext` multiplie les couleurs par leur opacité : la somme des opacités les redresse.
          for channel in [red, green, blue] {
            out.append(alpha > 0 ? UInt8(min(255, channel * 255 / alpha)) : 0)
          }
          out.append(UInt8(alpha / (ys.count * xs.count)))
        }
      }
    }
    return out
  }

  /// Les pixels d'une case : au moins un, même si l'image est plus petite que `side`.
  private static func span(_ index: Int, of full: Int, side: Int) -> Range<Int> {
    let from = index * full / side
    return from..<min(max((index + 1) * full / side, from + 1), full)
  }
}
