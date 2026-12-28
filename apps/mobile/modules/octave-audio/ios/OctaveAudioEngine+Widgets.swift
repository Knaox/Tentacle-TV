import Foundation

/// Ce que le son dit aux widgets (`OctaveWidgetStore`) : le titre, joué ou non, et s'il a un suivant. Appelé à chaque état
/// rapporté ; presque toujours, rien n'a changé et rien ne part.
extension OctaveAudioEngine {
  struct WidgetMark: Equatable {
    let key: String?
    let playing: Bool
    let hasNext: Bool
  }

  /// Un titre répété garde sa marque : l'heure jusqu'à laquelle il est promis se repousse avant de passer.
  private static var promisedUntil = Date.distantPast

  func tellWidgets() {
    let mark = WidgetMark(key: current?.key, playing: wantsPlay && !ended && error == nil, hasNext: next != nil)
    if mark == widgetMark, !mark.playing || Date() < Self.promisedUntil { return }
    // Un geste se voit tout de suite. Un titre qui passe devant n'a pas encore son suivant, donné l'instant d'après : une seule
    // écriture pour les deux.
    if mark.key == nil || (mark.key == widgetMark?.key && mark.playing != widgetMark?.playing) { return sendToWidgets(mark) }
    guard !widgetWaits else { return }
    widgetWaits = true
    queue.asyncAfter(deadline: .now() + 0.8) { [weak self] in
      guard let self else { return }
      self.widgetWaits = false
      self.sendToWidgets(WidgetMark(key: self.current?.key, playing: self.wantsPlay && !self.ended && self.error == nil, hasNext: self.next != nil))
    }
  }

  private func sendToWidgets(_ mark: WidgetMark) {
    widgetMark = mark
    guard let key = mark.key else { return OctaveWidgetStore.shared.stopped() }
    let durationMs = frontDeck.durationMs ?? current?.durationMs ?? 0
    let remaining = max(0, durationMs - positionMs()) / 1000
    Self.promisedUntil = Date().addingTimeInterval(remaining + 60)
    OctaveWidgetStore.shared.show(key: key, meta: current?.meta, playing: mark.playing, hasNext: mark.hasNext, remaining: mark.playing ? remaining : nil)
    tellWidgetsCover()
  }

  func tellWidgetsCover() {
    guard let key = current?.key, let image = currentCover() else { return }
    OctaveWidgetStore.shared.cover(image, of: key)
  }
}
