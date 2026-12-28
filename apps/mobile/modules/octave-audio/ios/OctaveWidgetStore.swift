import UIKit
import WidgetKit

/// CE QUE LES WIDGETS MONTRENT, tenu à jour par l'app (`OctaveWidgetData`) : le titre et l'état par le module audio, en natif, app
/// derrière comprise ; les playlists par la page, quand Octave est ouvert. Rien ne s'écrit si rien n'a changé, et rien ne
/// tourne au repos.
final class OctaveWidgetStore {
  static let shared = OctaveWidgetStore()

  private let queue = DispatchQueue(label: "tentacle.octave.widget", qos: .utility)
  private lazy var data = OctaveWidgetData.read()
  private var ears: NSObjectProtocol?
  /// Une liste de playlists plus récente rend la précédente muette, images comprises.
  private var turn = 0
  /// Des jaquettes sont en route : pas encore citées, elles ne sont pas de trop.
  private var fetching = false

  /// Combien de temps après sa fin prévue un titre est encore dit « en cours », et combien une pause garde ses boutons.
  private static let margin: TimeInterval = 5 * 60
  private static let pauseKept: TimeInterval = 10 * 60

  // MARK: - Les gestes du widget

  /// À l'écoute des boutons, dès que le module existe. Un lancement neuf ne tient encore aucun titre.
  func open(_ audio: OctaveAudioEngine) {
    guard ears == nil, OctaveWidgetData.folder != nil else { return }
    ears = NotificationCenter.default.addObserver(forName: OctaveWidgetGesture.notification, object: nil, queue: nil) { note in
      let command = note.userInfo?[OctaveWidgetGesture.command] as? String
      let heard = note.userInfo?[OctaveWidgetGesture.heard] as? () -> Void
      // Dans l'ordre : on ne répond « entendu » que si un titre est là pour obéir.
      guard audio.queue.sync(execute: { audio.current != nil && !audio.handedOver }) else { return }
      heard?()
      audio.queue.async {
        if command == OctaveWidgetGesture.next { audio.sendRemote("next") } else { audio.systemPlayOnQueue(!audio.wantsPlay) }
      }
    }
    audio.queue.async { if audio.current == nil { self.stopped() } }
  }

  // MARK: - Le titre en cours

  /// `remaining` : ce qu'il reste à jouer ; `nil` en pause.
  func show(key: String, meta: TrackMeta?, playing: Bool, hasNext: Bool, remaining: TimeInterval?) {
    guard let meta else { return }
    let until = Date().addingTimeInterval(remaining.map { $0 + Self.margin } ?? Self.pauseKept)
    change(OctaveWidgetData.nowKind) { data in
      let same = data.now?.key == key ? data.now : nil
      data.now = OctaveWidgetData.Now(
        key: key, title: meta.title, artist: meta.artist, playing: playing, hasNext: hasNext, until: until, cover: same?.cover, tint: same?.tint
      )
    }
  }

  /// La pochette du titre, déjà lue pour l'écran verrouillé.
  func cover(_ image: UIImage, of key: String) {
    queue.async {
      guard self.data.now?.key == key, self.data.now?.cover == nil else { return }
      let name = "now-\(Self.short(key)).jpg"
      guard Self.save(image, as: name, side: 420) else { return }
      let tint = Self.average(image)
      self.changeNow(OctaveWidgetData.nowKind) { data in
        data.now?.cover = name
        data.now?.tint = tint
      }
    }
  }

  /// La musique s'est arrêtée, ou l'app s'en va : le titre reste montré, et « Lecture » ouvrira l'app.
  func stopped() {
    change(OctaveWidgetData.nowKind) { $0.now?.playing = false; $0.now?.until = nil }
  }

  /// L'app est en train d'être fermée : écrit tout de suite, le processus meurt juste après.
  func stoppedNow() {
    queue.sync { changeNow(OctaveWidgetData.nowKind) { $0.now?.playing = false; $0.now?.until = nil } }
  }

  func lastKey(_ done: @escaping (String?) -> Void) {
    queue.async { done(self.data.now?.key) }
  }

  // MARK: - Les playlists

  /// Ce que la page donne : l'identité, le nom, le nombre de titres, et où lire les images de la jaquette (une, ou quatre).
  /// Ces adresses servent ici, une fois, et ne sont écrites nulle part.
  func playlists(_ json: String) {
    let raw = (try? JSONSerialization.jsonObject(with: Data(json.utf8))) as? [[String: Any]] ?? []
    queue.async {
      self.turn += 1
      let turn = self.turn
      var waiting: [(id: String, name: String, addresses: [URL])] = []
      let next = raw.compactMap { one -> OctaveWidgetData.Playlist? in
        guard let id = one["id"] as? String, let name = one["name"] as? String else { return nil }
        let addresses = (one["covers"] as? [String] ?? []).compactMap(URL.init(string:))
        let file = "pl-\(Self.short(id))-\(Self.short(one["stamp"] as? String ?? "")).jpg"
        var playlist = OctaveWidgetData.Playlist(id: id, name: name, tracks: (one["tracks"] as? NSNumber)?.intValue ?? 0, cover: nil, tint: nil)
        if let known = self.data.playlists.first(where: { $0.id == id }), known.cover == file, OctaveWidgetData.image(file).map({ FileManager.default.fileExists(atPath: $0.path) }) == true {
          playlist.cover = known.cover
          playlist.tint = known.tint
        } else if !addresses.isEmpty {
          waiting.append((id, file, addresses))
        }
        return playlist
      }
      self.changeNow(OctaveWidgetData.playlistsKind) { $0.playlists = next }
      self.fetch(waiting, turn: turn)
    }
  }

  /// Les jaquettes l'une après l'autre ; le widget se relit une fois, quand elles sont là.
  private func fetch(_ waiting: [(id: String, name: String, addresses: [URL])], turn: Int) {
    guard !waiting.isEmpty else { return prune() }
    fetching = true
    Task.detached(priority: .utility) {
      var made: [String: (String, String?)] = [:]
      for one in waiting {
        var pictures: [UIImage] = []
        for address in one.addresses.prefix(4) {
          if let (data, _) = try? await URLSession.shared.data(from: address), let image = UIImage(data: data) { pictures.append(image) }
        }
        guard let image = Self.grid(pictures), Self.save(image, as: one.name, side: 300) else { continue }
        made[one.id] = (one.name, Self.average(image))
      }
      let covers = made
      self.queue.async {
        guard turn == self.turn else { return }
        self.fetching = false
        self.changeNow(OctaveWidgetData.playlistsKind) { data in
          for index in data.playlists.indices {
            guard let (name, tint) = covers[data.playlists[index].id] else { continue }
            data.playlists[index].cover = name
            data.playlists[index].tint = tint
          }
        }
        self.prune()
      }
    }
  }

  // MARK: - Écrire

  /// Un autre compte, ou plus de compte : rien de lui ne reste.
  func clear() {
    queue.async {
      self.turn += 1
      self.fetching = false
      self.data = OctaveWidgetData()
      if let folder = OctaveWidgetData.folder { try? FileManager.default.removeItem(at: folder) }
      WidgetCenter.shared.reloadAllTimelines()
    }
  }

  private func change(_ kind: String, _ edit: @escaping (inout OctaveWidgetData) -> Void) {
    queue.async { self.changeNow(kind, edit) }
  }

  /// Sur `queue`. Rien de changé : ni écriture, ni réveil du widget.
  private func changeNow(_ kind: String, _ edit: (inout OctaveWidgetData) -> Void) {
    var next = data
    edit(&next)
    guard next != data else { return }
    data = next
    data.write()
    if kind == OctaveWidgetData.nowKind { prune() }
    WidgetCenter.shared.reloadTimelines(ofKind: kind)
  }

  /// Les images que plus rien ne montre s'en vont.
  private func prune() {
    guard let folder = OctaveWidgetData.folder else { return }
    let used = Set([data.now?.cover].compactMap { $0 } + data.playlists.compactMap(\.cover))
    for name in (try? FileManager.default.contentsOfDirectory(atPath: folder.path)) ?? [] where name.hasSuffix(".jpg") && !used.contains(name) {
      if name.hasPrefix("now-") || !fetching { try? FileManager.default.removeItem(at: folder.appendingPathComponent(name)) }
    }
  }
}
