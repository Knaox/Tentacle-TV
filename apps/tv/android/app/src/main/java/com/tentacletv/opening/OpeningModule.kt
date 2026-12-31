package com.tentacletv.opening

import android.os.Handler
import android.os.Looper
import android.view.Choreographer
import com.facebook.react.bridge.Promise
import com.facebook.react.bridge.ReactApplicationContext
import com.facebook.react.bridge.ReactContextBaseJavaModule
import com.facebook.react.bridge.ReactMethod
import com.tentacletv.boot.BootSoundModule

/**
 * `TentacleOpening`, le jumeau Android de `TentacleOpening.m` : le JavaScript dit
 * quand l'ouverture part (`OpeningOverlay`), le natif tient l'heure.
 */
class OpeningModule(reactContext: ReactApplicationContext) : ReactContextBaseJavaModule(reactContext) {
  private val main = Handler(Looper.getMainLooper())

  override fun getName(): String = "TentacleOpening"

  /** Depuis combien de ms elle se joue ; -1 : elle ne se joue pas. */
  @ReactMethod(isBlockingSynchronousMethod = true)
  fun elapsed(): Double = OpeningOverlay.current?.elapsed?.toDouble() ?: -1.0

  @ReactMethod
  fun wear(ground: Double, ink: Double) {
    val (groundColor, inkColor) = ground.toLong().toInt() to ink.toLong().toInt()
    OpeningOverlay.keepColors(reactApplicationContext, groundColor, inkColor)
    main.post { OpeningOverlay.current?.wear(groundColor, inkColor) }
  }

  /**
   * `soundLeadMs` : du début du fichier au « ta » (-1 : en silence). `soundAheadMs` :
   * ce que la sortie demande d'avance. `imagesMs` : sans objet ici, l'Apple TV seule
   * attend les images de la page.
   */
  @ReactMethod
  fun leave(fadeMs: Double, soundLeadMs: Double, soundAheadMs: Double, @Suppress("UNUSED_PARAMETER") imagesMs: Double, promise: Promise) {
    main.post {
      val overlay = OpeningOverlay.current ?: return@post promise.resolve(null)
      val wait = maxOf(OpeningOverlay.POSED_AT - overlay.elapsed, soundAheadMs.toLong(), 0L)
      if (soundLeadMs >= 0) {
        val at = System.nanoTime() / 1e6 + wait
        reactApplicationContext.getNativeModule(BootSoundModule::class.java)?.playAt(at - soundLeadMs)
      }
      // Au début d'une image : la page que React vient de monter est dessinée avant que le fondu ne parte.
      main.postDelayed({ Choreographer.getInstance().postFrameCallback { overlay.leave(fadeMs.toLong()) { promise.resolve(null) } } }, wait)
    }
  }
}
