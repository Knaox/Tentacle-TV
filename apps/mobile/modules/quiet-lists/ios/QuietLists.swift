import UIKit

/// LES LISTES SE TAISENT. Après CHAQUE changement de l'écran (une image d'animation en est un), et à chaque pas de défilement,
/// toutes les listes montées de l'app parcourent leurs vues une à une, jusqu'aux dernières, pour retirer celles qui sortent de
/// l'écran (`removeClippedSubviews`). Ce parcours se fait même quand la liste n'a rien demandé, et aucune ne le demande sur
/// iPhone (`octave/layout/listClipping.ts` dit pourquoi) : la moitié du fil d'interface pendant un défilement, pour rien.
///
/// Ici, une liste qui n'a rien demandé ne parcourt rien. Une liste qui le demande fait exactement comme avant. React Native est
/// livré déjà compilé : on se glisse à l'entrée du parcours. S'il a changé de nom ou de forme, on ne touche à RIEN et l'app
/// marche comme avant (`missing`, dit au journal en développement par `index.ts`).
enum QuietLists {
  /// L'INTERRUPTEUR. Pour comparer sans reconstruire : lancer l'app avec `TENTACLE_LOUD_LISTS=1`.
  private static let on = ProcessInfo.processInfo.environment["TENTACLE_LOUD_LISTS"] == nil

  enum State: String {
    case quiet, off, missing
  }

  private(set) static var state: State = .off

  static func install() {
    guard on, state == .off else { return }
    state = hook() ? .quiet : .missing
  }

  private typealias Walk = @convention(c) (UIView, Selector) -> Void

  private static func hook() -> Bool {
    let holds = NSSelectorFromString("containerView")
    guard let list = NSClassFromString("RCTScrollViewComponentView"),
      let view = NSClassFromString("RCTViewComponentView"),
      list.isSubclass(of: UIView.self), list.instancesRespond(to: holds),
      // Une méthode sans paramètre et sans réponse ; un oui ou non : rien d'autre ne passe.
      let walk = class_getInstanceMethod(list, NSSelectorFromString("_remountChildren")),
      let form = method_getTypeEncoding(walk), String(cString: form) == "v16@0:8",
      let asks = class_getInstanceVariable(view, "_removeClippedSubviews"),
      let kind = ivar_getTypeEncoding(asks), String(cString: kind) == "B"
    else { return false }

    let original = unsafeBitCast(method_getImplementation(walk), to: Walk.self)
    let name = method_getName(walk)
    let flag = ivar_getOffset(asks)
    let quiet: @convention(block) (UIView) -> Void = { list in
      // La demande est portée par ce que la liste contient directement (`ScrollView.js`). Dans le doute, comme avant.
      let content = (list.perform(holds)?.takeUnretainedValue() as? UIView)?.subviews
      let asked = content?.contains { child in
        child.isKind(of: view) && Unmanaged.passUnretained(child).toOpaque().load(fromByteOffset: flag, as: Bool.self)
      }
      if asked != false { original(list, name) }
    }
    method_setImplementation(walk, imp_implementationWithBlock(quiet))
    return true
  }
}
