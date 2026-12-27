import Foundation
import ImageIO
import UniformTypeIdentifiers

/// L'INSTANT QUITTÉ d'un film : une case découpée dans une planche de vignettes (`TentaclePixelsModule`), gardée en petit.
///
/// Une planche de cent vignettes pèse 1 à 2 Mo, et 23 Mo une fois décodée : dessinée dans chaque carte, elle remplissait la
/// mémoire de l'app. Elle se lit donc UNE fois, on n'en garde que la case (une quinzaine de Ko), et la planche s'oublie.
/// Le jumeau de `TentacleStill.kt`.
enum TentacleStill {
  /// Autant de cases gardées ; les plus anciennes s'en vont.
  private static let kept = 60

  private static let session: URLSession = {
    let configuration = URLSessionConfiguration.ephemeral
    configuration.timeoutIntervalForRequest = 20
    configuration.urlCache = nil
    return URLSession(configuration: configuration)
  }()

  /// Le dossier des caches du système : il peut le vider, la case se redécoupe.
  private static var folder: URL? {
    FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask).first?
      .appendingPathComponent("tentacle-stills", isDirectory: true)
  }

  /// `name` devient un nom de fichier : rien qui puisse en sortir.
  private static func place(_ name: String) -> URL? {
    let plain = name.unicodeScalars.allSatisfy { CharacterSet.alphanumerics.contains($0) || $0 == "-" || $0 == "_" }
    guard plain, !name.isEmpty, name.count <= 180 else { return nil }
    return folder?.appendingPathComponent(name + ".jpg")
  }

  /// La case déjà découpée ; `nil` : pas encore.
  static func known(_ name: String) -> String? {
    guard let file = place(name), FileManager.default.fileExists(atPath: file.path) else { return nil }
    return file.absoluteString
  }

  /// `cell` : colonnes, rangées, colonne, rangée. `nil` : la planche ne vient pas, ou ne se lit pas.
  static func cut(url: String, name: String, cell: [Int]) async -> String? {
    if let ready = known(name) { return ready }
    guard let source = URL(string: url), let file = place(name), cell.count == 4 else { return nil }
    guard let (sheet, response) = try? await session.data(from: source) else { return nil }
    if let answer = response as? HTTPURLResponse, answer.statusCode != 200 { return nil }
    return autoreleasepool { save(sheet, cell: cell, to: file) } ? file.absoluteString : nil
  }

  private static func save(_ sheet: Data, cell: [Int], to file: URL) -> Bool {
    let (columns, rows, column, row) = (cell[0], cell[1], cell[2], cell[3])
    guard columns > 0, rows > 0, (0..<columns).contains(column), (0..<rows).contains(row),
      let folder,
      // La planche décodée ne reste pas en mémoire : elle s'en va avec cette fonction.
      let reader = CGImageSourceCreateWithData(sheet as CFData, [kCGImageSourceShouldCache: false] as CFDictionary),
      let image = CGImageSourceCreateImageAtIndex(reader, 0, [kCGImageSourceShouldCache: false] as CFDictionary)
    else { return false }
    let (width, height) = (image.width / columns, image.height / rows)
    guard width > 0, height > 0,
      let tile = image.cropping(to: CGRect(x: column * width, y: row * height, width: width, height: height))
    else { return false }
    try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    // À côté, puis à sa place d'un coup : une carte ne lit jamais un fichier à moitié écrit.
    let draft = folder.appendingPathComponent(UUID().uuidString + ".part")
    guard
      let writer = CGImageDestinationCreateWithURL(draft as CFURL, UTType.jpeg.identifier as CFString, 1, nil)
    else { return false }
    CGImageDestinationAddImage(writer, tile, [kCGImageDestinationLossyCompressionQuality: 0.9] as CFDictionary)
    guard CGImageDestinationFinalize(writer) else { return false }
    try? FileManager.default.removeItem(at: file)
    guard (try? FileManager.default.moveItem(at: draft, to: file)) != nil else { return false }
    forgetOldest(in: folder)
    return true
  }

  private static func forgetOldest(in folder: URL) {
    let key = URLResourceKey.contentModificationDateKey
    guard let files = try? FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: [key]),
      files.count > kept
    else { return }
    let age = { (file: URL) in (try? file.resourceValues(forKeys: [key]).contentModificationDate) ?? .distantPast }
    for file in files.sorted(by: { age($0) > age($1) }).dropFirst(kept) { try? FileManager.default.removeItem(at: file) }
  }
}
