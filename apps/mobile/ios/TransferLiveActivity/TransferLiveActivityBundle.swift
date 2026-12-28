import SwiftUI
import WidgetKit

/// L'extension de widgets de Tentacle TV : la Live Activity d'un titre gardé hors ligne pendant qu'il se prépare, et les deux
/// widgets d'Octave, le mini-lecteur et les playlists.
@main
struct TransferLiveActivityBundle: WidgetBundle {
  var body: some Widget {
    TransferLiveActivityWidget()
    OctaveNowWidget()
    if #available(iOS 17.0, *) { OctavePlaylistsWidget() }
  }
}
