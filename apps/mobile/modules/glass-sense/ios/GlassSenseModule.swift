import ExpoModulesCore

/// Le verre clair qui s'adapte : `GlassSenseView` porte la teinte de la peau et règle seule son épaisseur.
public final class GlassSenseModule: Module {
  public func definition() -> ModuleDefinition {
    Name("GlassSense")

    /// Quelque chose a changé sans qu'un doigt l'ait fait (une page s'ouvre) : relire ce qui est dessous.
    Function("wake") {
      DispatchQueue.main.async { GlassSense.shared.wake() }
    }

    View(GlassSenseView.self) {
      /// La règle de l'épaisseur (`FILM_RULE`).
      Prop("rule") { (view: GlassSenseView, rule: [Double]) in
        view.rule = GlassRule(rule)
      }

      OnViewDidUpdateProps { (view: GlassSenseView) in view.hold() }
    }
  }
}
