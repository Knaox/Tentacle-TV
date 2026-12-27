import CoreGraphics
import Foundation

/// La règle du verre clair, écrite dans `kit/components/measures.ts` (`GLASS_RULE`, `coverOver`) et tenue par son essai : la
/// teinte la plus légère qui garde un mot lisible sur cette couleur-là.
struct GlassRule: Equatable {
  let tint: SIMD3<Float>
  let least: Float
  let floor: Float
  /// Ce que la teinte couvre déjà à elle seule : une part devient une opacité.
  let solid: Float

  init?(_ values: [Double]) {
    guard values.count == 6, values[5] > 0 else { return nil }
    tint = SIMD3(Float(values[0]), Float(values[1]), Float(values[2])) / 255
    least = Float(values[3])
    floor = Float(values[4])
    solid = Float(values[5])
  }

  /// `color` : de 0 à 1 par canal, comme à l'écran.
  func cover(over color: SIMD3<Float>) -> Float {
    if bright(color, floor) >= least { return floor }
    var low = floor
    var high: Float = 1
    for _ in 0..<7 {
      let middle = (low + high) / 2
      if bright(color, middle) >= least { high = middle } else { low = middle }
    }
    return high
  }

  private func bright(_ color: SIMD3<Float>, _ cover: Float) -> Float {
    let mixed = color + (tint - color) * cover
    return 0.2126 * Self.linear(mixed.x) + 0.7152 * Self.linear(mixed.y) + 0.0722 * Self.linear(mixed.z)
  }

  static func linear(_ value: Float) -> Float {
    value <= 0.04045 ? value / 12.92 : pow((value + 0.055) / 1.055, 2.4)
  }

  static func encoded(_ value: Float) -> Float {
    value <= 0.0031308 ? value * 12.92 : 1.055 * pow(value, 1 / 2.4) - 0.055
  }
}
