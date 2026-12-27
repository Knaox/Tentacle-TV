import ExpoModulesCore

enum BarsMotion: String, Enumerable {
  case dance, rest, still
}

public class CalmLoopsModule: Module {
  private var watching: NSObjectProtocol?

  public func definition() -> ModuleDefinition {
    Name("CalmLoops")

    // Le mode « Économie d'énergie » : l'app s'y calme (`src/core/powerSaver.ts`).
    Events("onPowerSaver")
    Function("isPowerSaving") { ProcessInfo.processInfo.isLowPowerModeEnabled }
    OnStartObserving {
      self.watching = NotificationCenter.default.addObserver(forName: .NSProcessInfoPowerStateDidChange, object: nil, queue: .main) { [weak self] _ in
        self?.sendEvent("onPowerSaver", ["on": ProcessInfo.processInfo.isLowPowerModeEnabled])
      }
    }
    OnStopObserving {
      if let watching = self.watching { NotificationCenter.default.removeObserver(watching) }
      self.watching = nil
    }

    View(LoopBarsView.self) {
      Prop("tint") { (view: LoopBarsView, tint: UIColor) in view.tint = tint }
      Prop("motion") { (view: LoopBarsView, motion: BarsMotion) in view.motion = motion }
    }

    View(LoopDotView.self) {
      Prop("tint") { (view: LoopDotView, tint: UIColor) in view.tint = tint }
      Prop("beating") { (view: LoopDotView, beating: Bool) in view.beating = beating }
    }
  }
}
