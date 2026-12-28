import AppIntents
import SwiftUI
import WidgetKit

/// LES PLAYLISTS d'Octave : les dernières écoutées, ou celles qu'on choisit en modifiant le widget. Un appui ouvre la playlist et
/// la lance. Le choix demande iOS 17 : avant, ce widget n'est pas proposé.
struct OctavePlaylistsEntry: TimelineEntry {
  let date: Date
  let playlists: [OctaveWidgetData.Playlist]

  static let sample = OctavePlaylistsEntry(date: Date(), playlists: [("Route de nuit", "#28456e"), ("Dimanche matin", "#c98a4b"), ("Mer calme", "#3d7f86"), ("Encore une fois", "#8a3785")].map {
    OctaveWidgetData.Playlist(id: $0.0, name: $0.0, tracks: 42, cover: nil, tint: $0.1)
  })
}

private func shownPlaylists(_ chosen: [String]) -> [OctaveWidgetData.Playlist] {
  let all = OctaveWidgetData.read().playlists
  let picked = chosen.compactMap { id in all.first { $0.id == id } }
  // Une playlist choisie puis supprimée laisse sa place aux suivantes.
  return picked + all.filter { one in !picked.contains { $0.id == one.id } }
}

// MARK: - Choisir ses playlists

@available(iOS 17.0, *)
struct OctavePlaylistEntity: AppEntity {
  static var typeDisplayRepresentation: TypeDisplayRepresentation = "Playlist"
  static var defaultQuery = OctavePlaylistQuery()
  let id: String
  let name: String
  var displayRepresentation: DisplayRepresentation { DisplayRepresentation(title: "\(name)") }
}

@available(iOS 17.0, *)
struct OctavePlaylistQuery: EntityQuery {
  func entities(for identifiers: [String]) async throws -> [OctavePlaylistEntity] {
    try await suggestedEntities().filter { identifiers.contains($0.id) }
  }

  func suggestedEntities() async throws -> [OctavePlaylistEntity] {
    OctaveWidgetData.read().playlists.map { OctavePlaylistEntity(id: $0.id, name: $0.name) }
  }
}

@available(iOS 17.0, *)
struct OctavePlaylistsChoice: WidgetConfigurationIntent {
  static var title: LocalizedStringResource = "Playlists"

  @Parameter(title: "Playlists", size: [.systemSmall: 1, .systemMedium: 4])
  var playlists: [OctavePlaylistEntity]?
}

@available(iOS 17.0, *)
struct OctavePlaylistsProvider: AppIntentTimelineProvider {
  func placeholder(in context: Context) -> OctavePlaylistsEntry { OctavePlaylistsEntry.sample }

  func snapshot(for choice: OctavePlaylistsChoice, in context: Context) async -> OctavePlaylistsEntry {
    let entry = entry(choice)
    return entry.playlists.isEmpty && context.isPreview ? OctavePlaylistsEntry.sample : entry
  }

  func timeline(for choice: OctavePlaylistsChoice, in context: Context) async -> Timeline<OctavePlaylistsEntry> {
    Timeline(entries: [entry(choice)], policy: .never)
  }

  private func entry(_ choice: OctavePlaylistsChoice) -> OctavePlaylistsEntry {
    OctavePlaylistsEntry(date: Date(), playlists: shownPlaylists(choice.playlists?.map(\.id) ?? []))
  }
}

@available(iOS 17.0, *)
struct OctavePlaylistsWidget: Widget {
  var body: some WidgetConfiguration {
    AppIntentConfiguration(kind: OctaveWidgetData.playlistsKind, intent: OctavePlaylistsChoice.self, provider: OctavePlaylistsProvider()) {
      OctavePlaylistsView(entry: $0)
    }
    .configurationDisplayName(OctaveWords.playlistsName)
    .description(OctaveWords.playlistsAbout)
    .supportedFamilies([.systemSmall, .systemMedium])
  }
}

// MARK: - Le dessin

struct OctavePlaylistsView: View {
  @Environment(\.widgetFamily) private var family
  @Environment(\.colorScheme) private var scheme
  let entry: OctavePlaylistsEntry

  var body: some View {
    let first = entry.playlists.first
    let tone = OctaveTone(tint: first?.tint, dark: scheme == .dark)
    Group {
      if let first {
        if family == .systemSmall { one(first, tone) } else { several(tone) }
      } else {
        OctaveQuiet(symbol: "music.note.list", title: OctaveWords.noPlaylist, hint: OctaveWords.noPlaylistHint, tone: tone)
      }
    }
    .octaveGround(tone)
    // Au petit format, un seul toucher possible : celui du widget entier.
    .widgetURL(first.map { OctaveLinks.play($0.id) } ?? OctaveLinks.octave)
  }

  private func one(_ playlist: OctaveWidgetData.Playlist, _ tone: OctaveTone) -> some View {
    VStack(alignment: .leading, spacing: 0) {
      HStack(alignment: .top) {
        OctaveCover(name: playlist.cover, corner: 14).frame(width: 66, height: 66)
        Spacer(minLength: 0)
        OctaveRound(symbol: "play.fill", size: 42)
      }
      Spacer(minLength: 8)
      Text(playlist.name).font(.system(size: 15, weight: .bold)).foregroundStyle(tone.ink).lineLimit(2).minimumScaleFactor(0.86)
      Text(OctaveWords.tracks(playlist.tracks)).font(.system(size: 12, weight: .medium)).foregroundStyle(tone.soft).padding(.top, 2)
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    .accessibilityElement(children: .combine)
  }

  private func several(_ tone: OctaveTone) -> some View {
    VStack(alignment: .leading, spacing: 8) {
      Text(OctaveWords.playlistsName).font(.system(size: 13, weight: .semibold)).foregroundStyle(tone.soft)
      HStack(alignment: .top, spacing: 12) {
        ForEach(entry.playlists.prefix(4), id: \.id) { playlist in
          Link(destination: OctaveLinks.play(playlist.id)) {
            VStack(alignment: .leading, spacing: 4) {
              // La jaquette d'abord : toutes de la même taille, c'est le nom qui passe sur une ligne s'il le faut.
              OctaveCover(name: playlist.cover, corner: 13).layoutPriority(1)
              Text(playlist.name).font(.system(size: 11, weight: .semibold)).foregroundStyle(tone.ink).lineLimit(2).multilineTextAlignment(.leading)
            }
          }
          .frame(maxWidth: .infinity)
          .accessibilityLabel("\(OctaveWords.play), \(playlist.name)")
        }
        // Moins de quatre : chacune garde sa taille.
        ForEach(0..<max(0, 4 - entry.playlists.count), id: \.self) { _ in Color.clear.frame(maxWidth: .infinity, maxHeight: 1) }
      }
      // La hauteur va d'abord à la rangée : un nom long a ses deux lignes, le vide passe après.
      .layoutPriority(1)
      Spacer(minLength: 0)
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
  }
}
