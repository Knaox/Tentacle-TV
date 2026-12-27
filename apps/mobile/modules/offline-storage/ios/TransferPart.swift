import Foundation

/// Le `.part` d'un transfert, et ce que le pilote range à côté : le jeton de reprise d'iOS (`<part>.resume`,
/// opaque, seul moyen de ne pas repartir de zéro) et le verdict d'une tâche finie sans que le moteur soit là
/// (`<part>.done`). Le nom est RELATIF à la racine : le conteneur d'iOS change de chemin à chaque mise à jour.
struct TransferPart {
  let url: URL
  /// `media/<titre>/<fichier>.part`, porté par la tâche du système.
  let name: String

  private static let rootName = "offline"
  private static var root: URL {
    FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0].appendingPathComponent(rootName, isDirectory: true)
  }

  /// D'après le chemin que donne le moteur (`file://…`).
  init?(_ path: String?) {
    guard let path, let url = path.hasPrefix("file://") ? URL(string: path) : URL(fileURLWithPath: path) else { return nil }
    let root = Self.root.path + "/"
    self.url = url
    name = url.path.hasPrefix(root) ? String(url.path.dropFirst(root.count)) : url.path
  }

  /// D'après le nom porté par une tâche ; ne sort jamais de la racine.
  init?(name: String?) {
    guard let name, !name.isEmpty, !name.hasPrefix("/"), !name.split(separator: "/").contains("..") else { return nil }
    self.name = name
    url = Self.root.appendingPathComponent(name)
  }

  private var resumeURL: URL { URL(fileURLWithPath: url.path + ".resume") }
  private var verdictURL: URL { URL(fileURLWithPath: url.path + ".done") }

  static func accepts(_ status: Int?) -> Bool { status.map { (200..<300).contains($0) } ?? true }

  // MARK: - La fin d'une tâche

  /// Range le fichier reçu et le verdict. Un refus du serveur n'écrit pas de média : son corps est jeté.
  func settle(_ response: HTTPURLResponse?, from location: URL) {
    let status = response?.statusCode ?? 200
    var verdict: [String: Any] = ["kind": "done", "status": status]
    if let retryAfter = response?.value(forHTTPHeaderField: "Retry-After") { verdict["retryAfter"] = retryAfter }
    if Self.accepts(status) {
      do {
        let files = FileManager.default
        try files.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        if files.fileExists(atPath: url.path) { try files.removeItem(at: url) }
        try files.moveItem(at: location, to: url)
      } catch {
        verdict = ["kind": "failed", "cause": Self.isDiskFull(error as NSError) ? "disk-full" : "io", "bytesKnown": 0]
      }
    }
    try? FileManager.default.removeItem(at: resumeURL)
    if let data = try? JSONSerialization.data(withJSONObject: verdict) { try? data.write(to: verdictURL, options: .atomic) }
  }

  /// Le verdict laissé là, consommé. Un média accepté mais disparu entre-temps ne vaut plus rien.
  func takeVerdict() -> [String: Any]? {
    guard let data = try? Data(contentsOf: verdictURL) else { return nil }
    try? FileManager.default.removeItem(at: verdictURL)
    guard let verdict = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] else { return nil }
    let accepted = verdict["kind"] as? String == "done" && Self.accepts(verdict["status"] as? Int)
    return accepted && !FileManager.default.fileExists(atPath: url.path) ? nil : verdict
  }

  // MARK: - La reprise

  func keep(resumeData: Data) {
    try? FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
    try? resumeData.write(to: resumeURL, options: .atomic)
  }

  /// Le jeton ne sert QU'UNE fois : périmé, il ferait échouer la reprise en boucle.
  func takeResumeData() -> Data? {
    guard let data = try? Data(contentsOf: resumeURL), !data.isEmpty else { return nil }
    try? FileManager.default.removeItem(at: resumeURL)
    return data
  }

  /// Plus rien à reprendre : annulé, ou repris de zéro sur ordre du moteur.
  func forget() {
    for left in [url, resumeURL, verdictURL] { try? FileManager.default.removeItem(at: left) }
  }

  static func isDiskFull(_ error: NSError) -> Bool {
    if error.domain == NSCocoaErrorDomain && error.code == NSFileWriteOutOfSpaceError { return true }
    if error.domain == NSPOSIXErrorDomain && error.code == Int(ENOSPC) { return true }
    if error.domain == NSURLErrorDomain && error.code == NSURLErrorCannotWriteToFile { return true }
    return (error.userInfo[NSUnderlyingErrorKey] as? NSError).map(isDiskFull) ?? false
  }
}
