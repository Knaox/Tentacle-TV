import Foundation

/// Le dossier du moteur : sa base, et la copie des clés du mobile. Hors de la sauvegarde d'iCloud,
/// comme AsyncStorage : un téléphone restauré n'a pas les jetons qui vont avec.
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
