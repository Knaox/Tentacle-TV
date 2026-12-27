import UIKit

/// CE QUI EST PEINT SOUS UN VERRE, en tout petit : une case pour douze points. On parcourt les calques peints avant lui, dans
/// l'ordre, sans ceux qui ne touchent pas sa place, et l'on n'en garde que les aplats, les dégradés et les images (réduites
/// une fois, puis gardées). Rien n'est capturé de l'écran, et rien ne sort d'ici qu'un nombre.
enum Backdrop {
  private static let cell: CGFloat = 12
  /// À peine au-dessus et au-dessous : ce qui arrive compte déjà, ce qui n'est que voisin ne l'épaissit pas.
  private static let reach: CGFloat = 6

  struct Seen {
    /// La teinte que demande l'endroit le plus exigeant.
    let cover: Float
    /// La clarté moyenne : elle change dès que quelque chose bouge.
    let trace: Float
    let missing: [UIImageView]
  }

  static func read(under film: UIView, _ rule: GlassRule) -> Seen? {
    guard let window = film.window else { return nil }
    let place = film.convert(film.bounds, to: window).intersection(window.bounds)
    guard place.width > 8, place.height > 8 else { return nil }
    let area = place.insetBy(dx: 0, dy: -reach)
    let columns = max(3, Int((area.width / cell).rounded(.up)))
    let rows = max(3, Int((area.height / cell).rounded(.up)))
    guard
      let context = CGContext(
        data: nil, width: columns, height: rows, bitsPerComponent: 8, bytesPerRow: columns * 4,
        space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
    else { return nil }
    // Ce que rien ne peint est tenu pour noir : dans le doute, l'épaisseur.
    context.setFillColor(red: 0, green: 0, blue: 0, alpha: 1)
    context.fill(CGRect(x: 0, y: 0, width: columns, height: rows))
    context.translateBy(x: 0, y: CGFloat(rows))
    context.scaleBy(x: CGFloat(columns) / area.width, y: -CGFloat(rows) / area.height)
    context.translateBy(x: -area.minX, y: -area.minY)

    var painter = LayerPainter(context: context, area: area)
    painter.paint(below: film.layer, in: window.layer)
    let (cover, trace) = judge(context, columns, rows, rule)
    return Seen(cover: cover, trace: trace, missing: painter.missing)
  }

  /// Trois cases sur trois, partout sous le verre (il floute à peu près cela) : l'endroit qui demande le plus de teinte décide.
  private static func judge(_ context: CGContext, _ columns: Int, _ rows: Int, _ rule: GlassRule) -> (Float, Float) {
    guard let data = context.data else { return (rule.cover(over: .zero), 0) }
    let bytes = data.bindMemory(to: UInt8.self, capacity: columns * rows * 4)
    var light = [SIMD3<Float>](repeating: .zero, count: columns * rows)
    var total: Float = 0
    for index in 0..<(columns * rows) {
      let color = SIMD3(linear[Int(bytes[index * 4])], linear[Int(bytes[index * 4 + 1])], linear[Int(bytes[index * 4 + 2])])
      light[index] = color
      total += color.x + color.y + color.z
    }
    var most = rule.floor
    for y in 1..<(rows - 1) {
      for x in 1..<(columns - 1) {
        var sum = SIMD3<Float>.zero
        for dy in -1...1 { for dx in -1...1 { sum += light[(y + dy) * columns + x + dx] } }
        sum /= 9
        most = max(most, rule.cover(over: SIMD3(GlassRule.encoded(sum.x), GlassRule.encoded(sum.y), GlassRule.encoded(sum.z))))
      }
    }
    return (most, total / Float(columns * rows * 3))
  }

  private static let linear: [Float] = (0...255).map { GlassRule.linear(Float($0) / 255) }
}
