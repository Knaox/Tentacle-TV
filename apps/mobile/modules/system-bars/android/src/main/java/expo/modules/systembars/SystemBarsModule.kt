package expo.modules.systembars

import android.graphics.Color
import android.os.Build
import android.view.Window
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition

class SystemBarsModule : Module() {
  override fun definition() = ModuleDefinition {
    Name("SystemBars")

    Function("setNavigationInk") { dark: Boolean ->
      val activity = appContext.currentActivity ?: return@Function
      activity.runOnUiThread { NavigationBar.show(activity.window, dark) }
    }

    Function("setNavigationHidden") { hidden: Boolean ->
      val activity = appContext.currentActivity ?: return@Function
      activity.runOnUiThread { NavigationBar.hide(activity.window, hidden) }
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

  /**
   * `BEHAVIOR_DEFAULT` : la barre cachée, le geste de retour garde son effet du premier coup. Le comportement « passager »
   * de l'immersion en demanderait deux : un pour la montrer, un pour revenir.
   */
  fun hide(window: Window, hidden: Boolean) {
    val bars = WindowCompat.getInsetsController(window, window.decorView)
    if (hidden) bars.hide(WindowInsetsCompat.Type.navigationBars()) else bars.show(WindowInsetsCompat.Type.navigationBars())
    // `StatusBar` de React Native repose le comportement « passager » à chaque fois qu'elle paraît ou s'en va, juste après nous.
    window.decorView.postDelayed({ bars.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_DEFAULT }, AFTER_STATUS_BAR_MS)
  }

  private const val AFTER_STATUS_BAR_MS = 150L
}
