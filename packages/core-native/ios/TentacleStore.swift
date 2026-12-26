import Foundation

/// La COPIE NATIVE des clés `tentacle_*` de l'app — ce que le moteur lit et écrit sans attendre le
/// JavaScript, et que le JavaScript lit de façon synchrone. Le jumeau de `TentacleStore.kt`.
///
/// AsyncStorage reste la RÉFÉRENCE tant que le mobile garde des règles en TypeScript : lui seul est
/// lu par une version antérieure de l'app. Cette copie n'en décide pas : la règle de réconciliation
/// est en TypeScript (`apps/mobile/src/storage/reconcile.ts`), écrite et éprouvée une fois.
///
/// Le CARNET (`pending`) : toute clé écrite ici et pas encore recopiée dans AsyncStorage, avec la
/// valeur qu'AsyncStorage avait alors. Une app tuée entre les deux ne perd rien ; un AsyncStorage
/// qui ne vaut plus cette valeur a été écrit par quelqu'un d'autre depuis, et l'emporte.
///
/// Les SECRETS n'y sont jamais : ils restent au trousseau (`TentacleSecrets`).
public final class TentacleStore {
  public static let shared = TentacleStore()

  /// La demande ne peut pas être servie : copie jamais remplie, clé pas ouverte au moteur, disque.
  enum Failure: Error { case notFilled, closedKey, disk }

  private struct Content: Codable {
    var format = 1
    var values: [String: String] = [:]
    /// Clé → ce qu'AsyncStorage en avait (`nil` : absente).
    var pending: [String: String?] = [:]
    /// Ce que le moteur peut écrire (`apps/mobile/src/core/engineKeys.ts`).
    var engineKeys: [String] = []
  }

  private let lock = NSLock()
  private let disk = DispatchQueue(label: "tv.tentacle.store.disk", qos: .userInitiated)
  private let file: URL
  private var content = Content()
  /// Faux tant que la copie n'a jamais été remplie (ou qu'elle est illisible) : le moteur n'y lit
  /// pas « absente » une clé que personne n'a encore copiée.
  private var filled = false
  private var revision = 0
  private var flushing = false
  /// Prévenu du NOM de la clé que le moteur vient d'écrire. Le JavaScript relit la valeur ici : un
  /// évènement en retard ne remet jamais une vieille valeur.
  private var onEngineWrite: ((String) -> Void)?

  init(file: URL = TentacleStore.defaultFile()) {
    self.file = file
    guard let data = try? Data(contentsOf: file), let read = try? JSONDecoder().decode(Content.self, from: data) else {
      return
    }
    content = read
    filled = true
  }

  // MARK: le JavaScript

  private struct Snapshot: Encodable {
    let revision: Int
    let filled: Bool
    let values: [String: String]
    let pending: [String: String?]
  }

  private struct Replacement: Decodable {
    let values: [String: String]
    let pending: [String: String?]
  }

  /// Tout ce que la copie contient, et le numéro de cet état, en JSON.
  func snapshot() throws -> String {
    let state = lock.withLock {
      Snapshot(revision: revision, filled: filled, values: content.values, pending: content.pending)
    }
    return String(decoding: try JSONEncoder().encode(state), as: UTF8.self)
  }

  /// Remplace tout, d'un bloc (`{"values":…,"pending":…}`) — seulement si rien n'a bougé depuis
  /// l'état lu. Faux : à refaire.
  func replace(revision seen: Int, _ json: String) throws -> Bool {
    let next = try JSONDecoder().decode(Replacement.self, from: Data(json.utf8))
    let done = lock.withLock { () -> Bool in
      guard seen == revision else { return false }
      content.values = next.values
      content.pending = next.pending
      filled = true
      revision += 1
      return true
    }
    if done { flush() }
    return done
  }

  func get(_ key: String) -> String? {
    lock.withLock { content.values[key] }
  }

  /// L'app écrit (`nil` : efface) ; elle accuse (`acknowledge`) quand AsyncStorage l'a pris.
  func write(_ key: String, _ value: String?) {
    lock.withLock { put(key, value) }
    flush()
  }

  /// AsyncStorage tient `value` pour cette clé : elle quitte le carnet, si elle n'a pas changé depuis.
  func acknowledge(_ key: String, _ value: String?) {
    let settled = lock.withLock { () -> Bool in
      guard content.pending[key] != nil, content.values[key] == value else { return false }
      content.pending.removeValue(forKey: key)
      revision += 1
      return true
    }
    if settled { flush() }
  }

  /// Le contenu de l'app effacé (« Vider le cache ») : la copie repart remplie, et vide.
  func clear() {
    lock.withLock {
      content.values = [:]
      content.pending = [:]
      revision += 1
    }
    flush()
  }

  func setEngineKeys(_ keys: [String]) {
    let changed = lock.withLock { () -> Bool in
      guard content.engineKeys != keys else { return false }
      content.engineKeys = keys
      return true
    }
    if changed && lock.withLock({ filled }) { flush() }
  }

  func listen(_ listener: ((String) -> Void)?) {
    lock.withLock { onEngineWrite = listener }
  }

  // MARK: le moteur

  func engineGet(_ key: String) throws -> String? {
    try lock.withLock {
      guard filled else { throw Failure.notFilled }
      return content.values[key]
    }
  }

  /// Une écriture du moteur : sur le disque AVANT de lui répondre, puis dite au JavaScript.
  func engineWrite(_ key: String, _ value: String?) throws {
    try lock.withLock {
      guard filled else { throw Failure.notFilled }
      guard opens(key) else { throw Failure.closedKey }
      put(key, value)
    }
    try disk.sync { try save() }
    announce(key)
  }

  /// Le moteur peut-il écrire cette clé ? Les secrets suivent la même règle.
  func isOpen(_ key: String) -> Bool {
    lock.withLock { opens(key) }
  }

  /// Une clé ouverte, ou d'une FAMILLE ouverte : « tentacle_trailer_subtitle: » en ouvre une par compte.
  private func opens(_ key: String) -> Bool {
    content.engineKeys.contains { $0 == key || ($0.hasSuffix(":") && key.hasPrefix($0)) }
  }

  func announce(_ key: String) {
    lock.withLock { onEngineWrite }?(key)
  }

  // MARK: le disque

  /// À appeler verrou tenu. La première écriture d'une clé retient ce qu'AsyncStorage en avait.
  private func put(_ key: String, _ value: String?) {
    let before = content.values[key]
    if before == value { return }
    if content.pending[key] == nil { content.pending.updateValue(before, forKey: key) }
    content.values[key] = value
    revision += 1
  }

  /// Un seul enregistrement en attente à la fois : il emporte tout ce qui s'est écrit entre-temps.
  private func flush() {
    let start = lock.withLock { () -> Bool in
      defer { flushing = true }
      return !flushing
    }
    guard start else { return }
    disk.async { try? self.save() }
  }

  /// Remplacement atomique : une app tuée pendant l'écriture garde le fichier d'avant, entier.
  private func save() throws {
    let current = lock.withLock { () -> Content in
      flushing = false
      return content
    }
    do {
      let data = try JSONEncoder().encode(current)
      try data.write(to: file, options: [.atomic, .completeFileProtectionUntilFirstUserAuthentication])
    } catch {
      throw Failure.disk
    }
  }

  private static func defaultFile() -> URL {
    TentacleFolder.url().appendingPathComponent("tentacle-store.json")
  }
}

/// Le dossier du moteur : sa base, et la copie des clés. Hors de la sauvegarde d'iCloud, comme
/// AsyncStorage : un téléphone restauré n'a pas les jetons qui vont avec.
enum TentacleFolder {
  static func url() -> URL {
    #if os(tvOS)
    // tvOS n'a AUCUN stockage local durable : « Caches », que le système peut vider.
    let kind = FileManager.SearchPathDirectory.cachesDirectory
    #else
    let kind = FileManager.SearchPathDirectory.applicationSupportDirectory
    #endif
    let base = FileManager.default.urls(for: kind, in: .userDomainMask)[0]
    var directory = base.appendingPathComponent("tentacle-core", isDirectory: true)
    try? FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    var values = URLResourceValues()
    values.isExcludedFromBackup = true
    try? directory.setResourceValues(values)
    return directory
  }
}
