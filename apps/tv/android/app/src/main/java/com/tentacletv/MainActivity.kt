package com.tentacletv

import android.content.Context
import android.content.res.Configuration
import android.os.Bundle
import android.view.KeyEvent
import com.facebook.react.ReactActivity
import com.facebook.react.ReactActivityDelegate
import com.facebook.react.defaults.DefaultNewArchitectureEntryPoint.fabricEnabled
import com.facebook.react.defaults.DefaultReactActivityDelegate
import com.tentacletv.opening.OpeningOverlay

class MainActivity : ReactActivity() {

  /** Densité normalisée → fenêtre logique 1920×1080 dp (parité Apple TV, cf.
   *  TvDensity). Doit être posée AVANT toute création des Resources. */
  override fun attachBaseContext(newBase: Context) {
    super.attachBaseContext(newBase)
    val cfg = Configuration()
    cfg.densityDpi = TvDensity.densityDpi(newBase)
    applyOverrideConfiguration(cfg)
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    // L'ouverture part avec la fenêtre, sans attendre le JavaScript (`opening/OpeningOverlay`).
    OpeningOverlay.play(this)
  }

  override fun getMainComponentName(): String = "TentacleTV"

  override fun createReactActivityDelegate(): ReactActivityDelegate =
      DefaultReactActivityDelegate(this, mainComponentName, fabricEnabled)

  /**
   * La touche de RECHERCHE d'une télécommande (KEYCODE_SEARCH) : l'app ouvre sa
   * recherche et écoute (`platform/voiceSource.android.ts`). La touche Assistant
   * de Google TV n'arrive jamais ici, le système la garde.
   */
  override fun onSearchRequested(): Boolean {
    val context = reactActivityDelegate?.currentReactContext ?: return super.onSearchRequested()
    context.emitDeviceEvent("tentacleSearchKey")
    return true
  }

  /** Remap en préservant repeatCount : la détection long-press RN en dépend. */
  private fun remapKey(event: KeyEvent, keyCode: Int): KeyEvent = KeyEvent(
    event.downTime, event.eventTime, event.action, keyCode, event.repeatCount,
    event.metaState, event.deviceId, event.scanCode, event.flags, event.source,
  )

  /**
   * Remap NVIDIA Shield gamepad key codes to standard events so the React
   * Native TVOS focus system can handle them. Les touches media FF/RW ne sont
   * PLUS remappées en D-pad : react-native-tvos les émet telles quelles
   * ("fastForward"/"rewind") → mode scrub direct (useScrubController).
   */
  override fun dispatchKeyEvent(event: KeyEvent): Boolean {
    val remapped = when (event.keyCode) {
      // Shield remote sends BUTTON_A for center/OK press
      KeyEvent.KEYCODE_BUTTON_A -> remapKey(event, KeyEvent.KEYCODE_DPAD_CENTER)
      // Shield gamepad B button → back
      KeyEvent.KEYCODE_BUTTON_B -> remapKey(event, KeyEvent.KEYCODE_BACK)
      else -> null
    }
    return super.dispatchKeyEvent(remapped ?: event)
  }
}
