package expo.modules.systembars

import android.graphics.Color
import android.os.Build
import android.view.Window
import androidx.core.view.WindowCompat
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition

class SystemBarsModule : Module() {
  override fun definition() = ModuleDefinition {
    Name("SystemBars")

    Function("setNavigationInk") { dark: Boolean ->
      val activity = appContext.currentActivity ?: return@Function
      activity.runOnUiThread { NavigationBar.show(activity.window, dark) }
    }
  }
}

/** La barre de navigation : aucune bande du système derrière elle, et des boutons de la couleur demandée. */
object NavigationBar {
  fun show(window: Window, darkButtons: Boolean) {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) window.isNavigationBarContrastEnforced = false
    // Avant Android 8, les boutons sont toujours blancs : la bande sombre de React Native reste, sinon ils se perdraient.
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
    @Suppress("DEPRECATION")
    window.navigationBarColor = Color.TRANSPARENT
    WindowCompat.getInsetsController(window, window.decorView).isAppearanceLightNavigationBars = darkButtons
  }
}
