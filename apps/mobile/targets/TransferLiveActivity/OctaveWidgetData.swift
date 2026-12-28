// ⚠️ Recopié OCTET POUR OCTET dans modules/octave-audio/ios/ (l'app l'écrit) et targets/TransferLiveActivity/ (les widgets le
// lisent). Le test `octaveWidgetMirror.test.ts` y veille.
import Foundation

/// Ce que l'app laisse aux widgets d'Octave, dans le groupe qu'elle partage avec eux : de quoi DESSINER et rouvrir, rien d'autre.
/// Jamais un jeton, jamais l'adresse d'un serveur : les pochettes y sont des images, déjà réduites. Vidé à la déconnexion et
/// quand le compte change.
struct OctaveWidgetData: Codable, Equatable {
  /// La musique en cours, ou la dernière écoutée.
  struct Now: Codable, Equatable {
    var key: String
    var title: String
    var artist: String?
    var playing: Bool
    /// Un suivant existe : sinon le widget n'en propose pas.
    var hasNext: Bool
    /// L'app est là et tient ce titre jusqu'à cette heure : ses boutons répondent sans l'ouvrir. Ensuite, ou absent, « Lecture »
    /// ouvre l'app et reprend.
    var until: Date?
    /// Sa pochette, un fichier du dossier.
    var cover: String?
    /// La couleur moyenne de la pochette (`#rrggbb`).
    var tint: String?
  }

  struct Playlist: Codable, Equatable {
    var id: String
    var name: String
    var tracks: Int
    var cover: String?
    var tint: String?
  }

  var now: Now?
  /// Les dernières écoutées d'abord, puis l'ordre du compte.
  var playlists: [Playlist] = []

  static let group = "group.com.tentacle.mobile"
  static let nowKind = "OctaveNow"
  static let playlistsKind = "OctavePlaylists"
  private static let file = "widget.json"

  /// Le dossier partagé ; `nil` sans le droit du groupe (une app signée autrement) : rien ne s'écrit, rien ne tombe.
  static var folder: URL? {
    FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: group)?.appendingPathComponent("octave", isDirectory: true)
  }

  static func read() -> OctaveWidgetData {
    guard let url = folder?.appendingPathComponent(file), let data = try? Data(contentsOf: url) else { return OctaveWidgetData() }
    return (try? JSONDecoder().decode(OctaveWidgetData.self, from: data)) ?? OctaveWidgetData()
  }

  func write() {
    guard let folder = Self.folder, let data = try? JSONEncoder().encode(self) else { return }
    try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    try? data.write(to: folder.appendingPathComponent(Self.file), options: .atomic)
  }

  static func image(_ name: String?) -> URL? {
    name.flatMap { folder?.appendingPathComponent($0) }
  }
}

/// Un geste du widget, dit à l'app dans son propre processus (`AudioPlaybackIntent`) : le module audio l'écoute, et répond
/// `heard` s'il tient un titre. Personne ne répond : l'app vient d'être relancée pour rien, le widget reproposera de l'ouvrir.
enum OctaveWidgetGesture {
  static let notification = Notification.Name("TentacleOctaveWidgetGesture")
  static let command = "command"
  static let heard = "heard"
  static let toggle = "toggle"
  static let next = "next"
}
