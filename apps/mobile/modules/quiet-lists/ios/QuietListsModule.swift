import ExpoModulesCore

public class QuietListsModule: Module {
  public func definition() -> ModuleDefinition {
    Name("QuietLists")
    OnCreate { QuietLists.install() }
    Function("state") { QuietLists.state.rawValue }
  }
}
