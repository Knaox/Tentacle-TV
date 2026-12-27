import UIKit

/// QUAND LIRE. Dix fois par seconde tant qu'un doigt est posé ou que le fond bouge encore (l'élan d'une liste), puis plus
/// rien du tout : au repos, aucun réveil. Une image qui manque sous un verre ne le tient pas éveillé : c'est elle qui le
/// réveille en arrivant, une seconde ou une minute après.
final class GlassSense {
  static let shared = GlassSense()

  private let films = NSHashTable<GlassSenseView>.weakObjects()
  private var link: CADisplayLink?
  private var stillFor = 0
  private var waitingFor = 0
  private let touches = NSHashTable<TouchWatch>.weakObjects()
  /// Ce que chaque image manquante dira en arrivant. Le temps d'un sommeil : éveillé, on la voit venir.
  private var arrivals: [NSKeyValueObservation] = []

  /// Une seconde et demie sans changement : on dort.
  private static let restAfter = 15
  /// Un verre qui n'est pas encore à sa place ne la tient pas éveillée plus de trente secondes.
  private static let waitAtMost = 300

  private init() {
    NotificationCenter.default.addObserver(
      forName: UIApplication.didBecomeActiveNotification, object: nil, queue: .main
    ) { [weak self] _ in self?.wake() }
    NotificationCenter.default.addObserver(
      forName: UIApplication.didEnterBackgroundNotification, object: nil, queue: .main
    ) { [weak self] _ in self?.sleep() }
  }

  func add(_ film: GlassSenseView) {
    films.add(film)
    if let window = film.window { watch(window) }
    wake()
  }

  func remove(_ film: GlassSenseView) {
    films.remove(film)
    if films.allObjects.isEmpty { sleep() }
  }

  func wake() {
    stillFor = 0
    waitingFor = 0
    arrivals = []
    guard link == nil, !films.allObjects.isEmpty, UIApplication.shared.applicationState != .background else { return }
    let next = CADisplayLink(target: self, selector: #selector(tick))
    next.preferredFrameRateRange = CAFrameRateRange(minimum: 8, maximum: 12, preferred: 10)
    next.add(to: .main, forMode: .common)
    link = next
  }

  private func sleep(until missing: [UIImageView] = []) {
    link?.invalidate()
    link = nil
    arrivals = missing.map { view in
      view.observe(\.image) { [weak self] view, _ in
        guard view.image != nil else { return }
        // Une fois posée, et jamais au milieu de ce qui la pose.
        DispatchQueue.main.async { self?.wake() }
      }
    }
  }

  @objc private func tick() {
    var moved = false
    var waiting = false
    var missing: [UIImageView] = []
    for film in films.allObjects where film.window != nil && !film.isHidden {
      guard let rule = film.rule else { continue }
      guard let seen = Backdrop.read(under: film, rule) else {
        // Pas encore à sa place : on l'attend.
        waiting = true
        continue
      }
      if film.take(cover: seen.cover, trace: seen.trace) { moved = true }
      missing += seen.missing
    }
    if moved || touches.allObjects.contains(where: { $0.touching }) {
      stillFor = 0
    } else if waiting && waitingFor < Self.waitAtMost {
      waitingFor += 1
    } else {
      stillFor += 1
      if stillFor > Self.restAfter { sleep(until: missing) }
    }
  }

  private func watch(_ window: UIWindow) {
    if window.gestureRecognizers?.contains(where: { $0 is TouchWatch }) == true { return }
    let watch = TouchWatch { [weak self] in self?.wake() }
    window.addGestureRecognizer(watch)
    touches.add(watch)
  }
}

/// Un doigt est-il posé ? Ne reconnaît jamais rien, ne retient ni n'annule aucun geste.
final class TouchWatch: UIGestureRecognizer, UIGestureRecognizerDelegate {
  private(set) var touching = false
  private let onTouch: () -> Void

  init(onTouch: @escaping () -> Void) {
    self.onTouch = onTouch
    super.init(target: nil, action: nil)
    cancelsTouchesInView = false
    delaysTouchesBegan = false
    delaysTouchesEnded = false
    delegate = self
  }

  override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent) {
    touching = true
    onTouch()
  }

  override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent) { state = .failed }
  override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent) { state = .failed }
  override func reset() { touching = false }
  override func canPrevent(_ preventedGestureRecognizer: UIGestureRecognizer) -> Bool { false }
  override func canBePrevented(by preventingGestureRecognizer: UIGestureRecognizer) -> Bool { false }

  func gestureRecognizer(_ one: UIGestureRecognizer, shouldRecognizeSimultaneouslyWith other: UIGestureRecognizer) -> Bool { true }
}
