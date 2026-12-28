import SwiftUI
import UIKit
import WidgetKit

/// Les mots des widgets, dans la langue du téléphone. L'extension n'a pas accès aux textes de l'app.
enum OctaveWords {
  private static let french = Locale.preferredLanguages.first?.hasPrefix("fr") ?? false
  static let nowName = french ? "À l’écoute" : "Now playing"
  static let nowAbout = french ? "Votre musique : lecture, pause, titre suivant, et de quoi reprendre là où vous en étiez." : "Your music: play, pause, skip, and pick up where you left off."
  static let playlistsName = "Playlists"
  static let playlistsAbout = french ? "Vos playlists, à lancer d’un appui. Les dernières écoutées, ou celles que vous choisissez." : "Start a playlist with one tap. The latest ones, or the ones you choose."
  static let listening = french ? "À l’écoute" : "Now playing"
  static let resume = french ? "Reprendre" : "Resume"
  static let quiet = french ? "Rien en cours" : "Nothing playing"
  static let quietHint = french ? "Lancez une musique dans Octave" : "Start some music in Octave"
  static let noPlaylist = french ? "Aucune playlist" : "No playlist yet"
  static let noPlaylistHint = french ? "Ouvrez Octave : elles viendront ici" : "Open Octave and they will show up here"
  static let play = french ? "Lecture" : "Play"
  static let pause = "Pause"
  static let next = french ? "Titre suivant" : "Next track"
  static func tracks(_ count: Int) -> String {
    french ? "\(count) titre\(count > 1 ? "s" : "")" : "\(count) track\(count == 1 ? "" : "s")"
  }
}

/// Où mène un toucher. L'app les lit dans `src/octave/widget/widgetLink.ts` : ces adresses ne se renomment pas d'un seul côté.
enum OctaveLinks {
  static let octave = URL(string: "tentacle://octave")!
  static let listening = URL(string: "tentacle://listening")!
  static let resume = URL(string: "tentacle://octave-resume")!
  static func play(_ playlist: String) -> URL {
    var parts = URLComponents(string: "tentacle://octave-play")!
    parts.queryItems = [URLQueryItem(name: "playlist", value: playlist)]
    return parts.url ?? octave
  }
}

/// Le dégradé des gestes de l'app.
let octaveAction = LinearGradient(
  colors: [Color(red: 0.486, green: 0.227, blue: 0.929), Color(red: 0.843, green: 0.133, blue: 0.455)],
  startPoint: .topLeading, endPoint: .bottomTrailing
)

/// La page prend le ton de la pochette, comme « À l'écoute » : pâle en clair, profonde en sombre, et l'encre s'y lit toujours.
struct OctaveTone {
  let ground: LinearGradient
  let ink: Color
  let soft: Color

  init(tint: String?, dark: Bool) {
    let base = OctaveTone.rgb(tint) ?? (r: 0.49, g: 0.36, b: 0.83)
    func toward(_ to: Double, _ part: Double) -> Color {
      Color(red: base.r + (to - base.r) * part, green: base.g + (to - base.g) * part, blue: base.b + (to - base.b) * part)
    }
    ground = LinearGradient(colors: dark ? [toward(0.03, 0.62), toward(0.03, 0.86)] : [toward(0.97, 0.7), toward(0.98, 0.88)], startPoint: .top, endPoint: .bottom)
    ink = dark ? .white : Color(red: 0.09, green: 0.07, blue: 0.13)
    soft = dark ? .white.opacity(0.74) : Color(red: 0.09, green: 0.07, blue: 0.13).opacity(0.74)
  }

  private static func rgb(_ hex: String?) -> (r: Double, g: Double, b: Double)? {
    guard let hex, hex.count == 7, let value = UInt32(hex.dropFirst(), radix: 16) else { return nil }
    return (Double((value >> 16) & 0xFF) / 255, Double((value >> 8) & 0xFF) / 255, Double(value & 0xFF) / 255)
  }
}

/// Une pochette du dossier partagé, ou une note de musique.
struct OctaveCover: View {
  let name: String?
  let corner: CGFloat

  var body: some View {
    Color.clear.aspectRatio(1, contentMode: .fit).overlay { picture }.clipShape(RoundedRectangle(cornerRadius: corner, style: .continuous))
  }

  @ViewBuilder private var picture: some View {
    if let url = OctaveWidgetData.image(name), let image = UIImage(contentsOfFile: url.path) {
      OctavePicture(image: image)
    } else {
      ZStack {
        Rectangle().fill(octaveAction.opacity(0.32))
        Image(systemName: "music.note").font(.system(size: 20, weight: .semibold)).foregroundStyle(.white)
      }
    }
  }
}

/// En mode teinté, une image pleine deviendrait un carré uni : on la garde en nuances.
private struct OctavePicture: View {
  let image: UIImage

  var body: some View {
    if #available(iOS 18.0, *) {
      Image(uiImage: image).resizable().widgetAccentedRenderingMode(.desaturated).scaledToFill()
    } else {
      Image(uiImage: image).resizable().scaledToFill()
    }
  }
}

/// Le rond d'un geste. En teinté, le dégradé et le signe prendraient la même couleur : le rond s'efface derrière lui.
struct OctaveRound: View {
  @Environment(\.widgetRenderingMode) private var mode
  let symbol: String
  let size: CGFloat
  var main = true
  var ink: Color = .white

  var body: some View {
    ZStack {
      if mode == .fullColor && main {
        Circle().fill(octaveAction)
      } else {
        Circle().fill(ink.opacity(0.16))
      }
      Image(systemName: symbol).font(.system(size: size * 0.4, weight: .bold)).foregroundStyle(main && mode == .fullColor ? .white : ink)
    }
    .frame(width: size, height: size)
    .widgetAccentable()
  }
}

extension View {
  /// Le fond d'un widget : iOS 17 le veut dit à part (il l'ôte en verre ou sur l'écran de veille) ; avant, il se dessine.
  @ViewBuilder func octaveGround(_ tone: OctaveTone) -> some View {
    if #available(iOS 17.0, *) {
      containerBackground(for: .widget) { tone.ground }
    } else {
      padding(16).frame(maxWidth: .infinity, maxHeight: .infinity).background(tone.ground)
    }
  }
}
