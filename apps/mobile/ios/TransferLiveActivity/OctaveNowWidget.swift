import AppIntents
import SwiftUI
import WidgetKit

/// LE MINI-LECTEUR d'Octave : ce qui joue, ou ce qu'on écoutait. Tant que l'app tient le titre (`until`), ses boutons répondent
/// sans l'ouvrir ; sinon « Lecture » l'ouvre et reprend. Aucun bouton qui ne ferait rien.
struct OctaveNowEntry: TimelineEntry {
  let date: Date
  let now: OctaveWidgetData.Now?

  /// L'app est encore là à cette heure.
  var live: Bool { now?.until.map { $0 > date } ?? false }
  var playing: Bool { live && now?.playing == true }
}

struct OctaveNowProvider: TimelineProvider {
  static let sample = OctaveWidgetData.Now(key: "", title: "Neige sur l’eau", artist: "Le Grand Calme", playing: true, hasNext: true, until: .distantFuture, cover: nil, tint: "#3d7f86")

  func placeholder(in context: Context) -> OctaveNowEntry { OctaveNowEntry(date: Date(), now: Self.sample) }

  func getSnapshot(in context: Context, completion: @escaping (OctaveNowEntry) -> Void) {
    let now = OctaveWidgetData.read().now
    completion(OctaveNowEntry(date: Date(), now: now ?? (context.isPreview ? Self.sample : nil)))
  }

  func getTimeline(in context: Context, completion: @escaping (Timeline<OctaveNowEntry>) -> Void) {
    let now = OctaveWidgetData.read().now
    let today = Date()
    var entries = [OctaveNowEntry(date: today, now: now)]
    // Passé cette heure sans nouvelle, l'app n'est plus là : le widget change de bouton tout seul.
    if let until = now?.until, until > today { entries.append(OctaveNowEntry(date: until, now: now)) }
    completion(Timeline(entries: entries, policy: .never))
  }
}

struct OctaveNowWidget: Widget {
  var body: some WidgetConfiguration {
    StaticConfiguration(kind: OctaveWidgetData.nowKind, provider: OctaveNowProvider()) { OctaveNowView(entry: $0) }
      .configurationDisplayName(OctaveWords.nowName)
      .description(OctaveWords.nowAbout)
      .supportedFamilies([.systemSmall, .systemMedium])
  }
}

struct OctaveNowView: View {
  @Environment(\.widgetFamily) private var family
  @Environment(\.colorScheme) private var scheme
  let entry: OctaveNowEntry

  var body: some View {
    let tone = OctaveTone(tint: entry.now?.tint, dark: scheme == .dark)
    Group {
      if let now = entry.now {
        if family == .systemSmall { small(now, tone) } else { medium(now, tone) }
      } else {
        OctaveQuiet(symbol: "music.note", title: OctaveWords.quiet, hint: OctaveWords.quietHint, tone: tone)
      }
    }
    .octaveGround(tone)
    .widgetURL(entry.now == nil ? OctaveLinks.octave : entry.live ? OctaveLinks.listening : OctaveLinks.resume)
  }

  private func small(_ now: OctaveWidgetData.Now, _ tone: OctaveTone) -> some View {
    VStack(alignment: .leading, spacing: 0) {
      HStack(alignment: .top) {
        OctaveCover(name: now.cover, corner: 14).frame(width: 66, height: 66)
        Spacer(minLength: 0)
        OctavePlayButton(entry: entry, size: 42)
      }
      Spacer(minLength: 8)
      OctaveWordsView(now: now, tone: tone, size: 15)
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
  }

  private func medium(_ now: OctaveWidgetData.Now, _ tone: OctaveTone) -> some View {
    HStack(spacing: 16) {
      OctaveCover(name: now.cover, corner: 18)
      VStack(alignment: .leading, spacing: 0) {
        Text(entry.live ? OctaveWords.listening : OctaveWords.resume).font(.system(size: 12, weight: .semibold)).foregroundStyle(tone.soft)
        OctaveWordsView(now: now, tone: tone, size: 17).padding(.top, 3)
        Spacer(minLength: 6)
        HStack(spacing: 10) {
          OctavePlayButton(entry: entry, size: 46)
          OctaveNextButton(entry: entry, ink: tone.ink)
        }
      }
      Spacer(minLength: 0)
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity)
  }
}

private struct OctaveWordsView: View {
  let now: OctaveWidgetData.Now
  let tone: OctaveTone
  let size: CGFloat

  var body: some View {
    VStack(alignment: .leading, spacing: 2) {
      Text(now.title).font(.system(size: size, weight: .bold)).foregroundStyle(tone.ink).lineLimit(2).minimumScaleFactor(0.86)
      if let artist = now.artist, !artist.isEmpty {
        Text(artist).font(.system(size: size - 3, weight: .medium)).foregroundStyle(tone.soft).lineLimit(1)
      }
    }
    .accessibilityElement(children: .combine)
  }
}

/// Lecture ou pause. L'app tient le titre : un bouton ; sinon, au petit format, tout le widget ouvre et reprend, ce rond le montre.
struct OctavePlayButton: View {
  let entry: OctaveNowEntry
  let size: CGFloat

  var body: some View {
    let round = OctaveRound(symbol: entry.playing ? "pause.fill" : "play.fill", size: size)
    if #available(iOS 17.0, *), entry.live {
      Button(intent: OctaveToggleIntent()) { round }.buttonStyle(.plain).accessibilityLabel(entry.playing ? OctaveWords.pause : OctaveWords.play)
    } else {
      Link(destination: entry.live ? OctaveLinks.listening : OctaveLinks.resume) { round }.accessibilityLabel(OctaveWords.play)
    }
  }
}

struct OctaveNextButton: View {
  let entry: OctaveNowEntry
  let ink: Color

  var body: some View {
    if #available(iOS 17.0, *), entry.live, entry.now?.hasNext == true {
      Button(intent: OctaveNextIntent()) { OctaveRound(symbol: "forward.fill", size: 40, main: false, ink: ink) }
        .buttonStyle(.plain).accessibilityLabel(OctaveWords.next)
    }
  }
}

/// Rien à montrer : une phrase, ce qu'il faut faire, et un toucher qui y mène.
struct OctaveQuiet: View {
  let symbol: String
  let title: String
  let hint: String
  let tone: OctaveTone

  var body: some View {
    VStack(alignment: .leading, spacing: 3) {
      Image(systemName: symbol).font(.system(size: 22, weight: .semibold)).foregroundStyle(tone.ink).widgetAccentable()
      Spacer(minLength: 6)
      Text(title).font(.system(size: 15, weight: .bold)).foregroundStyle(tone.ink)
      Text(hint).font(.system(size: 12, weight: .medium)).foregroundStyle(tone.soft).lineLimit(3)
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
  }
}
